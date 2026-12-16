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
  frame::{encode_parts, encode_parts_into, frame_cap, frame_len},
  log_fmt::{
    ArgBuf, CallLogRec, CallOutcome, FuncMeta, LogArg, StreamFrameRec, emit_call, emit_stream_frame,
  },
  state::State,
};

/// Function pointer formatting one streamed item into [`ArgBuf`].
pub type ItemFmtFn<T> = fn(&mut ArgBuf, &T);

thread_local! {
  /// Scratch encoder reused by every frame written on this core.
  static ENC_BUF: RefCell<icode::Buffer> = RefCell::new(Buffer::new());
}

/// Largest frame that fits in [`LocalBuf`]'s inline storage.
const SMALL_FRAME_CAP: usize = LocalBuf::INLINE_CAP;

/// Encodes one frame into a [`LocalBuf`], allocating only past the inline size.
fn frame_buf(call_id: u32, state: State, payload: &[u8]) -> LocalBuf {
  if frame_len(call_id, payload.len()) <= SMALL_FRAME_CAP {
    let mut buf = [0u8; SMALL_FRAME_CAP];
    let len = encode_parts_into(&mut buf, call_id, state, payload);
    return LocalBuf::copy_from_slice(&buf[..len]);
  }
  let mut out = Vec::with_capacity(frame_cap(payload.len()));
  encode_parts(&mut out, call_id, state, payload);
  LocalBuf::from_vec(out)
}

/// State shared by every call of one batch.
pub(crate) struct BatchShared {
  /// Response stream sender.
  tx: ChunkTx,
  /// Batch context that accumulates late response fields.
  ctx: Rc<Ctx>,
  /// Write-head calls still running.
  pending_head_cnt: Cell<usize>,
  /// Whether the head was already released.
  released: Cell<bool>,
}

impl BatchShared {
  /// Builds the shared state of one batch.
  pub(crate) fn new(tx: ChunkTx, ctx: Rc<Ctx>, pending_head_cnt: usize) -> Self {
    Self {
      tx,
      ctx,
      pending_head_cnt: Cell::new(pending_head_cnt),
      released: Cell::new(false),
    }
  }

  /// Accounts one finished write-head call and releases the head at zero.
  ///
  /// This path is synchronous so it also runs from `Drop`: a panicking or
  /// cancelled call cannot leave the counter above zero and deadlock the head.
  fn account_head(&self) {
    if self.released.get() {
      return;
    }
    let left = self.pending_head_cnt.get().saturating_sub(1);
    self.pending_head_cnt.set(left);
    if left == 0 {
      self.release();
    }
  }

  /// Releases the head barrier when all write-head calls complete.
  fn release(&self) {
    if self.released.replace(true) {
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

  /// Resolves once the HTTP response stream receiver is dropped.
  #[inline]
  pub(crate) fn closed(&self) -> impl Future<Output = ()> + '_ {
    self.tx.closed()
  }
}

/// Static and per-service logging configuration for one spawned call.
pub(crate) struct CallLogMeta {
  /// Function source metadata.
  pub(crate) meta: FuncMeta,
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
  /// Whether the call may append response headers.
  head: bool,
  /// Whether this call already left the head barrier.
  accounted: Cell<bool>,
  /// Whether a terminal frame already closed the call.
  closed: Cell<bool>,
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
  /// Leaves the write-head barrier once.
  fn leave_head(&self) {
    if self.head && !self.accounted.replace(true) {
      self.shared.account_head();
    }
  }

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

impl Drop for CallState {
  fn drop(&mut self) {
    self.leave_head();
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
  pub(crate) fn new(call_id: u32, shared: Rc<BatchShared>, head: bool, log: CallLogMeta) -> Self {
    let track_time = any_level_enabled(log.meta.target);
    let start = track_time.then(Instant::now);
    Self {
      call: Rc::new(CallState {
        call_id,
        head,
        accounted: Cell::new(false),
        closed: Cell::new(false),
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

  /// Whether generated code should format arguments eagerly before dispatch.
  #[inline]
  pub fn wants_arg_eager(&self, target: &str) -> bool {
    self.call.log.log_arg == LogArg::Always && log_enabled!(target: target, Level::Info)
  }

  /// Whether generated code should format a business error detail string.
  #[inline]
  pub fn wants_err_log(&self, target: &str) -> bool {
    log_enabled!(target: target, Level::Warn)
  }

  /// Whether generated code should re-decode and format arguments after the call
  /// (used when `OnErrorOrSlow` skipped eager formatting, or `Info` was off).
  #[inline]
  pub fn wants_arg_late(&self, target: &str, err: bool) -> bool {
    if self.call.log.log_arg == LogArg::Never || self.call.arg_text.borrow().is_some() {
      return false;
    }
    if err {
      return log_enabled!(target: target, Level::Warn);
    }
    self.call.is_slow_now() && log_enabled!(target: target, Level::Warn)
  }

  /// Allocates a bounded buffer sized for argument formatting.
  #[inline]
  pub fn arg_buf(&self) -> ArgBuf {
    ArgBuf::new(self.call.log.log_arg_max)
  }

  /// Allocates a bounded buffer sized for business error formatting.
  #[inline]
  pub fn err_buf(&self) -> ArgBuf {
    ArgBuf::new(self.call.log.log_arg_max)
  }

  /// Stores formatted argument text for the terminal call log.
  #[inline]
  pub fn set_arg_log(&self, text: String) {
    *self.call.arg_text.borrow_mut() = Some(text);
  }

  /// Stores formatted error or decode-failure text for the terminal call log.
  #[inline]
  pub fn set_err_log(&self, text: String) {
    *self.call.err_detail.borrow_mut() = Some(text);
  }

  /// Releases the write-head barrier even if no frame was sent yet.
  #[inline]
  pub(crate) fn leave_head(&self) {
    self.call.leave_head();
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
  /// A frame after a terminal one is ignored: `Ok`, `Err`, `StreamEnd` and
  /// every status end the call, so only `StreamItem` may repeat.
  ///
  /// A write-head call never blocks while the head is still deferred: when the
  /// channel is full it first leaves the barrier, so the connection writer can
  /// drain and the call cannot deadlock against itself.
  ///
  /// # Errors
  ///
  /// Returns [`StreamClosed`] once the connection writer dropped the body.
  pub async fn send_state(&self, state: State, payload: Vec<u8>) -> Result<(), StreamClosed> {
    let Some(guard) = self.begin(state) else {
      return Ok(());
    };
    let payload_len = payload.len();
    let res = self
      .enqueue(frame_buf(self.call.call_id, state, &payload))
      .await;
    guard.commit();
    if res.is_ok() {
      self.call.add_resp_byte(payload_len);
    }
    if state == State::StreamItem {
      let seq = self.next_item_seq();
      self.log_raw_stream_frame(seq, payload_len, res.is_err());
    }
    res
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
    match self.send_encoded(State::Ok, val).await {
      Some((res, _)) => res,
      None => Ok(()),
    }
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

  /// Marks a terminal frame and returns a guard that rolls back on cancel.
  fn begin(&self, state: State) -> Option<BeginGuard<'_>> {
    if self.call.closed.get() {
      return None;
    }
    let terminal = state.is_terminal();
    if terminal {
      self.call.closed.set(true);
      self.call.terminal.set(Some(state));
    }
    Some(BeginGuard::new(&self.call, terminal))
  }

  /// Increments and returns the 1-based stream item sequence number.
  #[inline]
  fn next_item_seq(&self) -> u32 {
    let seq = self.call.item_cnt.get().saturating_add(1);
    self.call.item_cnt.set(seq);
    seq
  }

  /// Encodes and sends one value without an intermediate payload vector.
  ///
  /// Returns `None` if a terminal frame already closed the call.
  async fn send_encoded<T: Encode + ?Sized>(
    &self,
    state: State,
    val: &T,
  ) -> Option<(Result<(), StreamClosed>, usize)> {
    let guard = self.begin(state)?;
    let (buf, raw_len) = ENC_BUF.with_borrow_mut(|enc| {
      let raw = enc.encode(val);
      (frame_buf(self.call.call_id, state, raw), raw.len())
    });
    let res = self.enqueue(buf).await;
    guard.commit();
    if res.is_ok() {
      self.call.add_resp_byte(raw_len);
    }
    Some((res, raw_len))
  }

  /// Logs one frame written via raw `send_state(State::StreamItem, ...)`.
  fn log_raw_stream_frame(&self, seq: u32, byte_cnt: usize, closed: bool) {
    if !self.stream_frame_enabled(closed) {
      return;
    }
    let mut arg = ArgBuf::new(self.call.log.log_arg_max);
    arg.byte_len(byte_cnt);
    let val = arg.finish();
    self.emit_frame_record(seq, byte_cnt, &val, closed);
  }

  /// Logs one frame written via typed [`StreamTx::send`].
  fn log_typed_stream_frame<T>(
    &self,
    seq: u32,
    byte_cnt: usize,
    item: &T,
    fmt_item: Option<ItemFmtFn<T>>,
    closed: bool,
  ) {
    if !self.stream_frame_enabled(closed) {
      return;
    }
    let mut arg = ArgBuf::new(self.call.log.log_arg_max);
    if let Some(fmt_fn) = fmt_item {
      fmt_fn(&mut arg, item);
    } else {
      arg.byte_len(byte_cnt);
    }
    let val = arg.finish();
    self.emit_frame_record(seq, byte_cnt, &val, closed);
  }

  /// Whether per-frame stream logging should run for the current outcome.
  #[inline]
  fn stream_frame_enabled(&self, closed: bool) -> bool {
    if !self.call.log.log_stream_frame {
      return false;
    }
    let level = if closed { Level::Warn } else { Level::Info };
    log_enabled!(target: self.call.log.meta.target, level)
  }

  /// Computes inter-frame timing and emits one stream frame log record.
  fn emit_frame_record(&self, seq: u32, byte_cnt: usize, val: &str, closed: bool) {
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
    emit_stream_frame(&StreamFrameRec {
      meta: self.call.log.meta,
      func_id: self.call.log.func_id,
      req_id: self.call.log.req_id,
      call_id: self.call.call_id,
      ip: self.call.log.ip,
      seq,
      delta,
      elapsed,
      byte_cnt,
      val,
      closed,
    });
  }

  /// Sends one terminal error frame, encoding a business error in place.
  async fn send_err<E: Encode>(&self, err: ApiErr<E>) -> Result<(), StreamClosed> {
    match err {
      ApiErr::Status(state, raw) => self.send_state(state, raw).await,
      ApiErr::Biz(err) => match self.send_encoded(State::Err, &err).await {
        Some((res, _)) => res,
        None => Ok(()),
      },
    }
  }

  /// Enqueues one encoded frame, leaving the head barrier on backpressure.
  async fn enqueue(&self, buf: LocalBuf) -> Result<(), StreamClosed> {
    let shared = &self.call.shared;
    let buf = if self.call.head && !shared.released.get() {
      match shared.tx.try_send(buf) {
        Ok(()) => return Ok(()),
        Err(ChunkSendErr::Closed) => return Err(StreamClosed),
        Err(ChunkSendErr::Full(buf)) => {
          self.call.leave_head();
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
  /// Returns [`StreamClosed`] once the connection writer dropped the body.
  pub async fn send(&self, item: &T) -> Result<(), StreamClosed> {
    let Some((res, raw_len)) = self.tx.send_encoded(State::StreamItem, item).await else {
      return Ok(());
    };
    let seq = self.tx.next_item_seq();
    self
      .tx
      .log_typed_stream_frame(seq, raw_len, item, self.fmt_item, res.is_err());
    res
  }
}

/// Restores terminal call state if a terminal frame send is cancelled before
/// enqueueing.
struct BeginGuard<'a> {
  call: &'a CallState,
  terminal: bool,
  active: bool,
}

impl<'a> BeginGuard<'a> {
  #[inline]
  const fn new(call: &'a CallState, terminal: bool) -> Self {
    Self {
      call,
      terminal,
      active: terminal,
    }
  }

  #[inline]
  fn commit(mut self) {
    self.active = false;
  }
}

impl Drop for BeginGuard<'_> {
  fn drop(&mut self) {
    if self.active && self.terminal {
      self.call.closed.set(false);
      self.call.terminal.set(None);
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
        let shared = Rc::new(BatchShared::new(tx, ctx, 0));
        let frame_tx = FrameTx::new(
          1,
          shared,
          false,
          CallLogMeta {
            meta: FuncMeta::fallback(false),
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
          // `BeginGuard` rolled back `closed`, so `Timeout` is still sent.
          log_tx
            .send_status(State::Timeout)
            .await
            .expect("send timeout");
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
