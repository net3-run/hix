//! Frame senders and the write-head barrier.

use core::{
  cell::{Cell, RefCell},
  fmt::Display,
  future::Future,
  net::IpAddr,
  time::Duration,
};
use std::{rc::Rc, time::Instant};

use hio_buf::LocalBuf;
use hio_srv::{ChunkSendErr, ChunkTx, StreamClosed};
use icode::{Buffer, Encode};
use log::{Level, log_enabled};

use crate::{
  ctx::Ctx,
  error::{ApiErr, Result as ApiResult},
  frame::frame_buf,
  log_fmt::{
    ArgBuf, CallLogRec, CallOutcome, LogArg, StreamFrameRec, call_level, emit_call,
    emit_stream_frame,
  },
  service::FuncMeta,
  state::State,
};

/// Function pointer formatting one streamed item into [`ArgBuf`].
pub type ItemFmtFn<T> = fn(&mut ArgBuf, &T);

thread_local! {
  /// Scratch encoder reused by every frame written on this core.
  static ENC_BUF: RefCell<icode::Buffer> = RefCell::new(Buffer::new());
}

/// State shared by every call of one batch.
pub(crate) struct BatchShared {
  /// Response stream sender.
  tx: ChunkTx,
  /// Batch context that accumulates late response fields.
  ctx: Rc<Ctx>,
  /// Write-head calls still running.
  pending_head_cnt: Cell<usize>,
}

impl BatchShared {
  /// Builds the shared state of one batch.
  pub(crate) fn new(tx: ChunkTx, ctx: Rc<Ctx>) -> Self {
    Self {
      tx,
      ctx,
      pending_head_cnt: Cell::new(0),
    }
  }

  /// Whether the response must wait for header writers.
  pub(crate) fn has_head_writers(&self) -> bool {
    self.pending_head_cnt.get() != 0
  }

  /// Accounts one finished write-head call and releases the head at zero.
  ///
  /// This path is synchronous so it also runs from `Drop`: a panicking or
  /// cancelled call cannot leave the counter above zero and deadlock the head.
  fn account_head(&self) {
    let left = self.pending_head_cnt.get() - 1;
    self.pending_head_cnt.set(left);
    if left != 0 {
      return;
    }
    for (name, val) in self.ctx.take_header_li() {
      self.tx.header(name, val);
    }
    if let Some(status) = self.ctx.status_override() {
      self.tx.set_status(status);
    }
    let _ = self.tx.release_head();
  }
}

/// Static and per-service logging configuration for one spawned call.
pub(crate) struct CallLogMeta {
  /// Function source metadata.
  pub(crate) meta: &'static FuncMeta,
  /// Wire function id.
  pub(crate) func_id: u32,
  /// Per-core batch sequence number.
  pub(crate) req_id: u64,
  /// Resolved client IP address.
  pub(crate) ip: IpAddr,
  /// Argument formatting policy.
  pub(crate) log_arg: LogArg,
  /// Argument / item formatting byte limit.
  pub(crate) log_arg_max: usize,
  /// Whether individual stream frames emit log records.
  pub(crate) log_stream_frame: bool,
  /// Slow-call warning threshold.
  pub(crate) slow_threshold: Option<Duration>,
}

/// State of the call that owns one sender.
struct CallState {
  /// Call id written into every frame.
  call_id: u32,
  /// Set only while this call owes one release to the write-head barrier.
  head_pending: Cell<bool>,
  /// Batch state shared with the sibling calls.
  shared: Rc<BatchShared>,
  /// Logging configuration and function metadata.
  log: CallLogMeta,
  /// Call start instant (`None` when timing is not needed).
  start: Option<Instant>,
  /// Timestamp of the previous stream frame (or `start`).
  last_frame: Cell<Option<Instant>>,
  /// Terminal frame state written by this call.
  terminal: Cell<Option<State>>,
  /// Number of `StreamItem` frames produced by this call.
  item_cnt: Cell<u32>,
  /// Total encoded payload bytes successfully queued.
  resp_byte_cnt: Cell<u64>,
  /// Formatted argument text, populated at most once.
  arg_text: RefCell<Option<String>>,
  /// Formatted error or decode-failure detail.
  err_detail: RefCell<Option<String>>,
}

impl CallState {
  /// Accumulates queued payload bytes.
  #[inline]
  fn add_resp_byte(&self, len: usize) {
    self
      .resp_byte_cnt
      .set(self.resp_byte_cnt.get().saturating_add(len as u64));
  }

  /// Elapsed duration since call start.
  #[inline]
  fn elapsed(&self) -> Duration {
    self.start.map_or(Duration::ZERO, |start| start.elapsed())
  }

  /// Whether elapsed time already passed `slow_threshold`.
  #[inline]
  fn is_slow_now(&self) -> bool {
    match (self.log.slow_threshold, self.start) {
      (Some(limit), Some(start)) => start.elapsed() >= limit,
      _ => false,
    }
  }
}

/// Sender of the response frames of one call.
#[derive(Clone)]
pub struct FrameTx {
  /// Call state shared by every clone of this sender.
  call: Rc<CallState>,
}

impl FrameTx {
  /// Builds the sender of one call.
  pub(crate) fn new(call_id: u32, shared: Rc<BatchShared>, log: CallLogMeta) -> Self {
    if log.meta.writes_head {
      shared.pending_head_cnt.update(|n| n + 1);
    }
    let track_time = any_level_enabled(log.meta.target);
    let start = track_time.then(Instant::now);
    Self {
      call: Rc::new(CallState {
        call_id,
        head_pending: Cell::new(log.meta.writes_head),
        shared,
        log,
        start,
        last_frame: Cell::new(start),
        terminal: Cell::new(None),
        item_cnt: Cell::new(0),
        resp_byte_cnt: Cell::new(0),
        arg_text: RefCell::new(None),
        err_detail: RefCell::new(None),
      }),
    }
  }

  /// Formats arguments before the call when eager logging is enabled.
  pub fn log_arg(&self, write: impl FnOnce(&mut ArgBuf)) {
    let log = &self.call.log;
    if log.log_arg == LogArg::Always && log_enabled!(target: log.meta.target, Level::Info) {
      self.call.arg_text.replace(Some(self.format_log(write)));
    }
  }

  /// After sending the terminal frame, format arguments only for a slow or
  /// failed call that skipped eager formatting.
  pub fn log_arg_late(&self, write: impl FnOnce(&mut ArgBuf)) {
    let log = &self.call.log;
    if log.log_arg == LogArg::Never || self.call.arg_text.borrow().is_some() {
      return;
    }
    let Some(state) = self.call.terminal.get() else {
      return;
    };
    let level = call_level(state, self.call.is_slow_now());
    if level != Level::Info && log_enabled!(target: log.meta.target, level) {
      self.call.arg_text.replace(Some(self.format_log(write)));
    }
  }

  /// Formats the error detail at the level of the outgoing status.
  pub fn log_err(&self, state: State, write: impl FnOnce(&mut ArgBuf)) {
    if log_enabled!(target: self.call.log.meta.target, call_level(state, false)) {
      self.call.err_detail.replace(Some(self.format_log(write)));
    }
  }

  fn format_log(&self, write: impl FnOnce(&mut ArgBuf)) -> String {
    let mut buf = ArgBuf::new(self.call.log.log_arg_max);
    write(&mut buf);
    buf.finish()
  }

  /// Resolves once the HTTP response stream receiver is dropped.
  #[inline]
  pub(crate) fn closed(&self) -> impl Future<Output = ()> + '_ {
    self.call.shared.tx.closed()
  }

  /// Releases the write-head barrier even if no frame was sent yet.
  #[inline]
  pub(crate) fn leave_head(&self) {
    if self.call.head_pending.replace(false) {
      self.call.shared.account_head();
    }
  }

  /// Emits the terminal call log using recorded telemetry or an explicit override.
  pub(crate) fn emit_terminal(&self, timeout_limit: Option<Duration>) {
    let elapsed = self.call.elapsed();
    let slow = self
      .call
      .log
      .slow_threshold
      .is_some_and(|limit| elapsed >= limit);
    let err_detail = self.call.err_detail.borrow();
    let outcome = if let Some(limit) = timeout_limit {
      CallOutcome::Timeout(limit)
    } else if let Some(state) = self.call.terminal.get() {
      CallOutcome::State {
        state,
        detail: err_detail.as_ref().map(|s| s as &dyn Display),
      }
    } else {
      CallOutcome::Aborted
    };
    let arg_text = self.call.arg_text.borrow();
    emit_call(&CallLogRec {
      meta: self.call.log.meta,
      func_id: self.call.log.func_id,
      req_id: self.call.log.req_id,
      call_id: self.call.call_id,
      ip: self.call.log.ip,
      elapsed,
      arg_text: arg_text.as_deref(),
      outcome,
      byte_cnt: self.call.resp_byte_cnt.get(),
      item_cnt: self.call.item_cnt.get(),
      slow,
    });
  }

  /// Sends one frame.
  ///
  /// Terminal frames are idempotent. A subsequent stream item reports
  /// [`StreamClosed`] so a detached producer can stop.
  ///
  /// A write-head call never blocks while the head is still deferred: when the
  /// channel is full it first leaves the barrier, so the connection writer can
  /// drain and the call cannot deadlock against itself.
  ///
  /// # Errors
  ///
  /// Returns [`StreamClosed`] once the connection writer dropped the body.
  pub async fn send_state(&self, state: State, payload: Vec<u8>) -> Result<(), StreamClosed> {
    self
      .send_frame(
        state,
        move |id| (frame_buf(id, state, &payload), payload.len()),
        ArgBuf::byte_len,
      )
      .await
  }

  /// Sends one status frame without a payload.
  ///
  /// # Errors
  ///
  /// Returns [`StreamClosed`] once the connection writer dropped the body.
  pub async fn send_status(&self, state: State) -> Result<(), StreamClosed> {
    self.send_state(state, Vec::new()).await
  }

  /// Sends one `Ok` frame.
  ///
  /// # Errors
  ///
  /// Returns [`StreamClosed`] once the connection writer dropped the body.
  pub async fn ok<T: Encode + ?Sized>(&self, val: &T) -> Result<(), StreamClosed> {
    self.send_encoded(State::Ok, val, None).await
  }

  /// Sends the terminal frame of a unary call.
  ///
  /// # Errors
  ///
  /// Returns [`StreamClosed`] once the connection writer dropped the body.
  pub async fn reply<T: Encode, E: Encode>(
    &self,
    result: ApiResult<T, E>,
  ) -> Result<(), StreamClosed> {
    match result {
      Ok(val) => self.ok(&val).await,
      Err(err) => self.send_err(err).await,
    }
  }

  /// Sends the terminal frame of a server-streaming call.
  ///
  /// A normal return becomes [`State::StreamEnd`]; an error becomes its
  /// status or [`State::Err`] frame.
  ///
  /// # Errors
  ///
  /// Returns [`StreamClosed`] once the connection writer dropped the body.
  pub async fn reply_stream<E: Encode>(
    &self,
    result: ApiResult<(), E>,
  ) -> Result<(), StreamClosed> {
    match result {
      Ok(()) => self.send_status(State::StreamEnd).await,
      Err(err) => self.send_err(err).await,
    }
  }

  /// Creates the typed streaming sender of this call.
  #[inline]
  pub fn stream_tx<T>(&self) -> StreamTx<T> {
    StreamTx {
      tx: self.clone(),
      fmt_item: None,
    }
  }

  /// Creates the typed streaming sender with a generated item formatter.
  #[inline]
  pub fn stream_tx_fmt<T>(&self, fmt_item: ItemFmtFn<T>) -> StreamTx<T> {
    StreamTx {
      tx: self.clone(),
      fmt_item: Some(fmt_item),
    }
  }

  /// The encoder scratch buffer is released before the first await.
  async fn send_encoded<T: Encode + ?Sized>(
    &self,
    state: State,
    val: &T,
    fmt_item: Option<ItemFmtFn<T>>,
  ) -> Result<(), StreamClosed> {
    self
      .send_frame(
        state,
        |id| {
          ENC_BUF.with_borrow_mut(|enc| {
            let raw = enc.encode(val);
            (frame_buf(id, state, raw), raw.len())
          })
        },
        |buf, len| match fmt_item {
          Some(fmt) => fmt(buf, val),
          None => buf.byte_len(len),
        },
      )
      .await
  }

  /// Reserve a terminal slot before enqueueing. Cancellation restores it so
  /// the timeout path can still send the final frame.
  async fn send_frame(
    &self,
    state: State,
    build: impl FnOnce(u32) -> (LocalBuf, usize),
    fmt: impl FnOnce(&mut ArgBuf, usize),
  ) -> Result<(), StreamClosed> {
    if self.call.terminal.get().is_some() {
      return if state == State::StreamItem {
        Err(StreamClosed)
      } else {
        Ok(())
      };
    }
    let guard = BeginGuard(state.is_terminal().then(|| {
      self.call.terminal.set(Some(state));
      self.call.as_ref()
    }));
    let (buf, len) = build(self.call.call_id);
    let res = self.enqueue(buf).await;
    guard.commit();
    if res.is_ok() {
      self.call.add_resp_byte(len);
    }
    if state == State::StreamItem {
      self.record_item(len, res.is_err(), fmt);
    }
    res
  }

  /// Count items even when formatting individual stream frames is disabled.
  fn record_item(&self, byte_cnt: usize, closed: bool, fmt: impl FnOnce(&mut ArgBuf, usize)) {
    let seq = self.call.item_cnt.get().saturating_add(1);
    self.call.item_cnt.set(seq);
    let level = if closed { Level::Warn } else { Level::Info };
    let log = &self.call.log;
    if !log.log_stream_frame || !log_enabled!(target: log.meta.target, level) {
      return;
    }
    let val = self.format_log(|buf| fmt(buf, byte_cnt));
    let now = Instant::now();
    let elapsed = self
      .call
      .start
      .map_or(Duration::ZERO, |start| now.saturating_duration_since(start));
    let delta = self
      .call
      .last_frame
      .get()
      .map_or(Duration::ZERO, |prev| now.saturating_duration_since(prev));
    self.call.last_frame.set(Some(now));
    emit_stream_frame(
      level,
      &StreamFrameRec {
        meta: self.call.log.meta,
        func_id: self.call.log.func_id,
        req_id: self.call.log.req_id,
        call_id: self.call.call_id,
        ip: self.call.log.ip,
        seq,
        delta,
        elapsed,
        byte_cnt,
        val: &val,
        closed,
      },
    );
  }

  /// Sends one terminal error frame, encoding a business error in place.
  async fn send_err<E: Encode>(&self, err: ApiErr<E>) -> Result<(), StreamClosed> {
    match err {
      ApiErr::Status(state, raw) => self.send_state(state, raw).await,
      ApiErr::Biz(err) => self.send_encoded(State::Err, &err, None).await,
    }
  }

  /// Enqueues one encoded frame, leaving the head barrier on backpressure.
  async fn enqueue(&self, buf: LocalBuf) -> Result<(), StreamClosed> {
    let shared = &self.call.shared;
    let buf = if self.call.head_pending.get() {
      match shared.tx.try_send(buf) {
        Ok(()) => return Ok(()),
        Err(ChunkSendErr::Closed) => return Err(StreamClosed),
        Err(ChunkSendErr::Full(buf)) => {
          self.leave_head();
          buf
        }
      }
    } else {
      buf
    };
    shared.tx.send(buf).await.map_err(|_| StreamClosed)
  }
}

/// Typed sender of server-streaming items.
///
/// Each [`StreamTx::send`] writes one [`State::StreamItem`] frame for the same
/// call id. A failed send means the client is gone, so the producer should
/// stop at once.
pub struct StreamTx<T> {
  /// Frame sender of the call.
  tx: FrameTx,
  /// Optional generated formatter of `T`.
  fmt_item: Option<ItemFmtFn<T>>,
}

impl<T> Clone for StreamTx<T> {
  fn clone(&self) -> Self {
    Self {
      tx: self.tx.clone(),
      fmt_item: self.fmt_item,
    }
  }
}

impl<T: Encode> StreamTx<T> {
  /// Sends one item.
  ///
  /// # Errors
  ///
  /// Returns [`StreamClosed`] after a terminal frame or a disconnect.
  pub async fn send(&self, item: &T) -> Result<(), StreamClosed> {
    self
      .tx
      .send_encoded(State::StreamItem, item, self.fmt_item)
      .await
  }
}

/// Restores terminal call state if a terminal frame send is cancelled before
/// enqueueing.
struct BeginGuard<'a>(Option<&'a CallState>);

impl BeginGuard<'_> {
  #[inline]
  fn commit(mut self) {
    self.0 = None;
  }
}

impl Drop for BeginGuard<'_> {
  fn drop(&mut self) {
    if let Some(call) = self.0 {
      call.terminal.set(None);
    }
  }
}

/// Whether any log level used by RPC telemetry is enabled on `target`.
#[inline]
fn any_level_enabled(target: &str) -> bool {
  log_enabled!(target: target, Level::Error)
    || log_enabled!(target: target, Level::Warn)
    || log_enabled!(target: target, Level::Info)
}

#[cfg(test)]
mod tests {
  use core::{net::Ipv4Addr, pin::pin};

  use hio_exec::{Either, Executor, select, spawn_local, yield_now};
  use hio_mock::MockDriver;
  use hio_signal::ShutdownFlag;
  use hio_srv::{Response, Router, Server, SrvCfg, StreamBody};
  use hio_test_http::{connect, listen, request};
  use hio_trait::DriverCfg;

  use super::*;
  use crate::{frame::decode_frame_li, log_fmt::LogArg};

  #[test]
  fn cancelled_terminal_send_rolls_back_for_timeout_frame() {
    let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
    let exec = Executor::with_driver_clock(Rc::clone(&driver));
    exec.block_on(async move {
      let (listener, addr) = listen(&driver);
      let flag = ShutdownFlag::new();
      let app = Router::new().put("/t", |srv| async move {
        let ctx = Rc::new(Ctx::from_srv(srv, Vec::new()));
        let (tx, body) = StreamBody::channel(1);
        // Fill the 1-slot channel before returning `body` so `ok` parks under backpressure.
        tx.send(frame_buf(1, State::StreamItem, b"x"))
          .await
          .expect("fill");
        let shared = Rc::new(BatchShared::new(tx, ctx));
        let frame_tx = FrameTx::new(
          1,
          shared,
          CallLogMeta {
            meta: &FuncMeta::DEFAULT,
            func_id: 1,
            req_id: 1,
            ip: IpAddr::V4(Ipv4Addr::LOCALHOST),
            log_arg: LogArg::Never,
            log_arg_max: 64,
            log_stream_frame: false,
            slow_threshold: None,
          },
        );
        let log_tx = frame_tx.clone();
        let producer = frame_tx.stream_tx::<u32>();
        {
          let mut send_ok = pin!(frame_tx.ok(&42u32));
          let mut tick = pin!(yield_now());
          // Poll `send_ok` once so it parks in `enqueue`, then drop it before commit.
          match select(&mut send_ok, &mut tick).await {
            Either::Left(_) => panic!("channel should have been full"),
            Either::Right(()) => {}
          }
        }
        spawn_local(async move {
          yield_now().await;
          // `BeginGuard` rolled back `terminal`, so `Timeout` is still sent.
          log_tx
            .send_status(State::Timeout)
            .await
            .expect("send timeout");
          assert!(producer.send(&7).await.is_err());
        })
        .detach();
        Response::stream(body)
      });
      let srv = Server::with_listener(listener)
        .cfg(SrvCfg::new().with_drain_timeout(Duration::from_millis(50)))
        .with_shutdown_flag(flag.clone());
      let task = spawn_local(async move { srv.serve(app).await });
      let mut client = connect(&driver, addr).await;
      client.send(&request("PUT", "/t", "x", &[], &[])).await;
      let resp = client.recv_response().await;
      flag.set();
      drop(client);
      let _ = task.await;
      let frame_li = decode_frame_li(&resp.body).expect("frames");
      assert_eq!(frame_li.len(), 2);
      assert_eq!(frame_li[0].state, State::StreamItem);
      assert_eq!(frame_li[1].call_id, 1);
      assert_eq!(frame_li[1].state, State::Timeout);
    });
  }
}
