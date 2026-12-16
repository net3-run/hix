//! Batched RPC service for the `hio_srv` router.

use core::{
  cell::Cell,
  future::{Future, Ready, ready},
  time::Duration,
};
use std::rc::Rc;

use hio_exec::{Either, select, spawn_local, timeout};
use hio_http_base::vocab::StatusCode;
use hio_srv::{Ctx as SrvCtx, Handler, Response, StreamBody};
use hio_srv_mw::real_ip_of;

use crate::{
  call::{CallLi, RpcCfg},
  ctx::Ctx,
  frame::Frame,
  log_fmt::{BatchErrRec, FuncMeta, LogArg, emit_batch_err},
  state::State,
  tx::{BatchShared, CallLogMeta, FrameTx},
};

thread_local! {
  /// Monotonic per-core request sequence number for correlating batch calls.
  static REQ_SEQ: Cell<u64> = const { Cell::new(0) };
}

/// Allocates the next per-core request sequence number.
#[inline]
fn next_req_id() -> u64 {
  REQ_SEQ.with(|seq| {
    let next = seq.get().wrapping_add(1);
    seq.set(next);
    next
  })
}

/// Chunks buffered between the call tasks and the connection writer.
const FRAME_CHAN_CAP: usize = 32;

/// Calls whose write-head flags fit one stack bitmask.
const HEAD_MASK_CAP: usize = u64::BITS as usize;

/// One grouped RPC handler.
///
/// A generated dispatcher implements it: `writes_head` answers from the
/// compile-time signature table, and `call` decodes the argument, runs the
/// business function and writes the terminal frames.
pub trait RpcHandler {
  /// Whether a call to `func_id` may append response headers.
  ///
  /// Such a call must set every response field before writing its first frame:
  /// under channel backpressure the head may be released as soon as a frame
  /// cannot be queued, and a field added afterwards misses the wire.
  fn writes_head(&self, func_id: u32) -> bool;

  /// Static source metadata of `func_id` used for structured call logging.
  #[inline]
  fn func_meta(&self, func_id: u32) -> Option<FuncMeta> {
    let _ = func_id;
    None
  }

  /// Runs one call and writes its frames through `tx`.
  fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) -> impl Future<Output = ()>;
}

/// Router endpoint of one grouped RPC service.
///
/// Mount it with [`hio_srv::Router::put`]. Every call of the decoded batch
/// starts through `hio_exec::spawn_local` on the current core; frames are
/// written in completion order.
pub struct RpcService<H> {
  /// Grouped dispatcher.
  handler: Rc<H>,
  /// Batch limits.
  cfg: RpcCfg,
}

impl<H> RpcService<H> {
  /// Wraps one handler.
  #[inline]
  pub fn new(handler: H) -> Self {
    Self {
      handler: Rc::new(handler),
      cfg: RpcCfg::default(),
    }
  }

  /// Replaces the batch limits.
  #[inline]
  pub fn with_cfg(mut self, cfg: RpcCfg) -> Self {
    self.cfg = cfg;
    self
  }

  /// Replaces the maximum call count of one batch.
  #[inline]
  pub fn with_batch_limit(mut self, limit: usize) -> Self {
    self.cfg.batch_limit = limit;
    self
  }

  /// Sets the timeout applied to each unary call.
  #[inline]
  pub fn with_call_timeout(mut self, limit: Option<Duration>) -> Self {
    self.cfg.call_timeout = limit;
    self
  }

  /// Sets the timeout applied to each server-streaming call.
  #[inline]
  pub fn with_stream_timeout(mut self, limit: Option<Duration>) -> Self {
    self.cfg.stream_timeout = limit;
    self
  }

  /// Sets the threshold past which successful calls upgrade to `Warn`.
  #[inline]
  pub fn with_slow_threshold(mut self, threshold: Option<Duration>) -> Self {
    self.cfg.slow_threshold = threshold;
    self
  }

  /// Sets the policy controlling when call arguments are formatted into logs.
  #[inline]
  pub fn with_log_arg(mut self, policy: LogArg) -> Self {
    self.cfg.log_arg = policy;
    self
  }

  /// Sets the maximum byte budget for formatted call arguments and stream items.
  #[inline]
  pub fn with_log_arg_max(mut self, max: usize) -> Self {
    self.cfg.log_arg_max = max;
    self
  }

  /// Controls whether individual stream frames emit log records.
  #[inline]
  pub fn with_log_stream_frame(mut self, enabled: bool) -> Self {
    self.cfg.log_stream_frame = enabled;
    self
  }

  /// Controls whether closing the HTTP stream cancels active sub-call futures.
  #[inline]
  pub fn with_cancel_on_close(mut self, enabled: bool) -> Self {
    self.cfg.cancel_on_close = enabled;
    self
  }
}

impl<H: RpcHandler + 'static> RpcService<H> {
  /// Decodes one batch and starts every call of it.
  fn dispatch<S>(&self, srv: SrvCtx<S>) -> Response {
    let req_id = next_req_id();
    let ip = real_ip_of(&srv);
    let body = srv.body();
    if body.is_empty() {
      emit_batch_err(&BatchErrRec {
        req_id,
        ip,
        state: State::ArgsInvalid,
        byte_cnt: 0,
        detail: Some(&"empty body"),
      });
      return frame_response(State::ArgsInvalid);
    }
    // Reject an oversized body before the columnar decoder allocates.
    if body.len() > self.cfg.max_raw_len() {
      emit_batch_err(&BatchErrRec {
        req_id,
        ip,
        state: State::BatchLimit,
        byte_cnt: body.len(),
        detail: Some(&"raw body too large"),
      });
      return frame_response(State::BatchLimit);
    }
    let call_li = match icode::decode::<CallLi>(body) {
      Ok(call_li) => call_li,
      Err(err) => {
        emit_batch_err(&BatchErrRec {
          req_id,
          ip,
          state: State::ArgsInvalid,
          byte_cnt: body.len(),
          detail: Some(&err),
        });
        return frame_response(State::ArgsInvalid);
      }
    };
    if let Err(state) = call_li.check(&self.cfg) {
      emit_batch_err(&BatchErrRec {
        req_id,
        ip,
        state,
        byte_cnt: body.len(),
        detail: Some(&"batch check failed"),
      });
      return frame_response(state);
    }
    let CallLi {
      id_li,
      func_li,
      arg_li,
      extra_li,
    } = call_li;
    let ctx = Rc::new(Ctx::from_srv(srv, extra_li));
    // Resolve every write-head flag once, so the count and the spawned tasks
    // cannot disagree about a handler that is not a pure function. A small
    // batch keeps the flags in one stack word instead of a heap vector.
    let call_cnt = func_li.len();
    let mut head_mask = 0u64;
    let mut head_li = Vec::new();
    let mut pending_head_cnt = 0usize;
    if call_cnt <= HEAD_MASK_CAP {
      for (idx, &func_id) in func_li.iter().enumerate() {
        if self.handler.writes_head(func_id) {
          head_mask |= 1u64 << idx;
          pending_head_cnt += 1;
        }
      }
    } else {
      head_li.reserve(call_cnt);
      for &func_id in &func_li {
        let head = self.handler.writes_head(func_id);
        head_li.push(head);
        pending_head_cnt += usize::from(head);
      }
    }
    let deferred = pending_head_cnt > 0;
    let (tx, body) = StreamBody::channel(FRAME_CHAN_CAP);
    let shared = Rc::new(BatchShared::new(tx, Rc::clone(&ctx), pending_head_cnt));
    let cfg = self.cfg;
    for (idx, ((call_id, func_id), arg)) in id_li.into_iter().zip(func_li).zip(arg_li).enumerate() {
      let head = if call_cnt <= HEAD_MASK_CAP {
        head_mask & (1u64 << idx) != 0
      } else {
        head_li[idx]
      };
      let meta = self
        .handler
        .func_meta(func_id)
        .unwrap_or_else(|| FuncMeta::fallback(false));
      let timeout_limit = if meta.is_stream {
        cfg.stream_timeout
      } else {
        cfg.call_timeout
      };
      let handler = Rc::clone(&self.handler);
      let call_ctx = Rc::clone(&ctx);
      let frame_tx = FrameTx::new(
        call_id,
        Rc::clone(&shared),
        head,
        CallLogMeta {
          meta,
          func_id,
          req_id,
          ip,
          log_arg: cfg.log_arg,
          log_arg_max: cfg.log_arg_max,
          log_stream_frame: cfg.log_stream_frame,
          slow_threshold: cfg.slow_threshold,
        },
      );
      let log_tx = frame_tx.clone();
      let close_shared = cfg.cancel_on_close.then(|| Rc::clone(&shared));
      // The call owns its sender: when the future returns, panics or is
      // cancelled, dropping the last clone accounts the head barrier.
      spawn_local(async move {
        run_call(
          handler,
          call_ctx,
          CallRunSpec {
            func_id,
            call_id,
            arg,
            frame_tx,
            log_tx,
            timeout_limit,
            close_shared,
          },
        )
        .await;
      })
      .detach();
    }
    let mut resp = if deferred {
      Response::stream_deferred(body)
    } else {
      Response::stream(body)
    };
    if !deferred {
      // A deferred batch applies these fields when the barrier releases.
      if let Some(status) = ctx.status_override() {
        resp = resp.with_status(status);
      }
      for (name, val) in ctx.take_header_li() {
        resp = resp.header(name, val);
      }
    }
    resp
  }
}

/// Inputs bundled for one spawned call task.
struct CallRunSpec {
  func_id: u32,
  call_id: u32,
  arg: Vec<u8>,
  frame_tx: FrameTx,
  log_tx: FrameTx,
  timeout_limit: Option<Duration>,
  close_shared: Option<Rc<BatchShared>>,
}

/// Ensures every call emits exactly one terminal log record even on panic or drop.
struct CallGuard {
  tx: FrameTx,
  timeout_limit: Option<Duration>,
  logged: bool,
}

impl CallGuard {
  #[inline]
  const fn new(tx: FrameTx) -> Self {
    Self {
      tx,
      timeout_limit: None,
      logged: false,
    }
  }

  #[inline]
  fn mark_timeout(&mut self, limit: Duration) {
    self.timeout_limit = Some(limit);
  }

  /// Emits the terminal log record and marks the guard completed.
  fn finish(mut self) {
    self.logged = true;
    self.tx.leave_head();
    self.tx.emit_terminal(self.timeout_limit);
  }
}

impl Drop for CallGuard {
  fn drop(&mut self) {
    if self.logged {
      return;
    }
    self.tx.leave_head();
    self.tx.emit_terminal(self.timeout_limit);
  }
}

/// Executes one RPC call under optional timeout and disconnect cancellation.
async fn run_call<H: RpcHandler>(handler: Rc<H>, ctx: Rc<Ctx>, spec: CallRunSpec) {
  let CallRunSpec {
    func_id,
    call_id,
    arg,
    frame_tx,
    log_tx,
    timeout_limit,
    close_shared,
  } = spec;
  let mut guard = CallGuard::new(log_tx.clone());
  let call_fut = handler.call(ctx, func_id, call_id, arg, frame_tx);
  match (timeout_limit, close_shared) {
    (Some(limit), Some(shared)) => match select(timeout(limit, call_fut), shared.closed()).await {
      Either::Left(Ok(())) => {}
      Either::Left(Err(_)) => {
        guard.mark_timeout(limit);
        log_tx.leave_head();
        let _ = select(log_tx.send_status(State::Timeout), shared.closed()).await;
      }
      Either::Right(()) => {}
    },
    (Some(limit), None) => {
      if timeout(limit, call_fut).await.is_err() {
        guard.mark_timeout(limit);
        log_tx.leave_head();
        let _ = log_tx.send_status(State::Timeout).await;
      }
    }
    (None, Some(shared)) => {
      let _ = select(call_fut, shared.closed()).await;
    }
    (None, None) => {
      call_fut.await;
    }
  }
  guard.finish();
}

impl<S, H: RpcHandler + 'static> Handler<S, ()> for RpcService<H> {
  type Fut = Ready<Response>;
  type Res = Response;

  #[inline]
  fn call(&self, ctx: SrvCtx<S>) -> Self::Fut {
    ready(self.dispatch(ctx))
  }
}

/// Builds a buffered response carrying one protocol-error frame.
fn frame_response(state: State) -> Response {
  Response::from_vec(StatusCode::OK, Frame::new(0, state, Vec::new()).into_vec())
}
