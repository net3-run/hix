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
  call::{CallLi, RpcCfg},
  ctx::Ctx,
  frame::Frame,
  log_fmt::{BatchErrRec, CALL_TARGET, emit_batch_err},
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

/// Static dispatch and logging metadata for one RPC function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FuncMeta {
  /// Whether to apply the stream timeout instead of the unary timeout.
  pub is_stream: bool,
  /// Whether this call can change the HTTP status or headers.
  ///
  /// Set all fields before sending the first frame. Under backpressure a
  /// blocked sender can release the response head before the call returns.
  pub writes_head: bool,
  /// Qualified function name, or `None` to log the numeric function id.
  pub name: Option<&'static str>,
  /// Log target such as `"hix::todo"`.
  pub target: &'static str,
  /// Package-relative source file path when known.
  pub file: Option<&'static str>,
  /// 1-based source line number when known.
  pub line: Option<u32>,
}

impl FuncMeta {
  /// A unary call without response header changes or source information.
  pub const DEFAULT: Self = Self {
    is_stream: false,
    writes_head: false,
    name: None,
    target: CALL_TARGET,
    file: None,
    line: None,
  };
}

/// One grouped RPC handler.
pub trait RpcHandler {
  /// Returns the dispatch policy and log source for one function.
  ///
  /// Generated handlers derive both flags from the function signature.
  /// Unknown ids use [`FuncMeta::DEFAULT`] and are rejected by [`Self::call`].
  fn func_meta(&self, _func_id: u32) -> &'static FuncMeta {
    &FuncMeta::DEFAULT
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

  /// Applies batch limits, timeouts, cancellation and logging settings.
  #[inline]
  pub fn with_cfg(mut self, cfg: RpcCfg) -> Self {
    self.cfg = cfg;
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
    let (tx, body) = StreamBody::channel(FRAME_CHAN_CAP);
    let shared = Rc::new(BatchShared::new(tx, Rc::clone(&ctx)));
    let cfg = self.cfg;
    // spawn_local queues tasks on this core. Synchronous dispatch registers
    // every header writer before any call can run and release the head.
    for ((call_id, func_id), arg) in id_li.into_iter().zip(func_li).zip(arg_li) {
      let meta = self.handler.func_meta(func_id);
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
    if shared.has_head_writers() {
      Response::stream_deferred(body)
    } else {
      Response::stream(body)
    }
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
