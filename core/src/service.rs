//! Batched RPC service for the `hio_srv` router.

use core::{
  cell::Cell,
  fmt::Display,
  future::{Future, Ready, ready},
  time::Duration,
};
use std::rc::Rc;

use hio_exec::{select, spawn_local, timeout};
use hio_http_base::vocab::StatusCode;
use hio_srv::{Ctx as SrvCtx, Handler, Response, StreamBody};
use hio_srv_mw::real_ip_of;

use crate::{
  call::{CallLi, DEFAULT_BATCH_LIMIT, RpcCfg},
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
    let reject = |state, detail: &dyn Display| {
      emit_batch_err(&BatchErrRec {
        req_id,
        ip,
        state,
        byte_cnt: body.len(),
        detail: Some(detail),
      });
      frame_response(state)
    };
    if body.is_empty() {
      return reject(State::ArgsInvalid, &"empty body");
    }
    // Bound the raw body before the columnar decoder allocates.
    if body.len() > self.cfg.max_raw_len() {
      return reject(State::BatchLimit, &"raw body too large");
    }
    let call_li = match icode::decode::<CallLi>(body) {
      Ok(batch) => batch,
      Err(err) => return reject(State::ArgsInvalid, &err),
    };
    if let Err(state) = call_li.check(&self.cfg) {
      return reject(state, &"batch check failed");
    }
    let CallLi {
      id_li,
      func_li,
      arg_li,
      extra_li,
    } = call_li;
    let ctx = Rc::new(Ctx::from_srv(srv, extra_li));
    // Resolve each flag once. Default-sized batches need no heap storage.
    let mut stack = [false; DEFAULT_BATCH_LIMIT];
    let mut heap;
    let head_li = if func_li.len() <= stack.len() {
      &mut stack[..func_li.len()]
    } else {
      heap = vec![false; func_li.len()];
      &mut heap[..]
    };
    let mut pending_head_cnt = 0;
    for (head, &func_id) in head_li.iter_mut().zip(&func_li) {
      *head = self.handler.writes_head(func_id);
      pending_head_cnt += usize::from(*head);
    }
    let deferred = pending_head_cnt > 0;
    let (tx, body) = StreamBody::channel(FRAME_CHAN_CAP);
    let shared = Rc::new(BatchShared::new(tx, Rc::clone(&ctx), pending_head_cnt));
    let cfg = self.cfg;
    for (((call_id, func_id), arg), &head) in id_li
      .into_iter()
      .zip(func_li)
      .zip(arg_li)
      .zip(head_li.iter())
    {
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
      let guard = CallGuard {
        tx: frame_tx.clone(),
        timeout_limit: None,
      };
      let call = async move {
        handler
          .call(call_ctx, func_id, call_id, arg, frame_tx)
          .await
      };
      spawn_local(run_call(call, guard, timeout_limit, cfg.cancel_on_close)).detach();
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

/// The same drop path releases the barrier and logs completion, cancellation and panic.
struct CallGuard {
  tx: FrameTx,
  timeout_limit: Option<Duration>,
}

impl Drop for CallGuard {
  fn drop(&mut self) {
    self.tx.leave_head();
    self.tx.emit_terminal(self.timeout_limit);
  }
}

/// Disconnect cancellation covers both the call and sending its timeout frame.
async fn run_call(
  call: impl Future<Output = ()>,
  mut guard: CallGuard,
  timeout_limit: Option<Duration>,
  cancel_on_close: bool,
) {
  let run = async {
    let Some(limit) = timeout_limit else {
      return call.await;
    };
    if timeout(limit, call).await.is_err() {
      guard.timeout_limit = Some(limit);
      guard.tx.leave_head();
      let _ = guard.tx.send_status(State::Timeout).await;
    }
  };
  if cancel_on_close {
    let _ = select(run, guard.tx.closed()).await;
  } else {
    run.await;
  }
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
