//! Thread-local icode RPC kernel on top of [`hio_srv`].
//!
//! A client sends one `PUT` body holding an icode-encoded [`CallLi`]; the
//! server runs every call concurrently on the accepting core and writes
//! explicit frames back in completion order. Call ids start at 1; call id 0 is
//! reserved for a batch-level protocol error:
//!
//! ```text
//! [uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
//! ```
//!
//! Mark calls that set headers or status with [`FuncMeta::writes_head`].
//! Set all fields before the first frame. The HTTP head waits for each
//! writer to finish or release its hold when the frame queue fills.
//!
//! Middleware mounts with [`hio_srv::Router::layer`] and attaches request
//! attributes that [`Ctx::attr`] exposes. `hio_srv_mw::Ip` is the built-in
//! extractor; device cookies and captcha tokens live in `hix_cookie` and
//! `hix_captcha`, which implement [`Extract`] without touching the kernel.
//!
//! ```no_run
//! use hix::{FrameTx, RpcHandler, RpcService};
//!
//! struct Api;
//!
//! impl RpcHandler for Api {
//!   async fn call(
//!     &self,
//!     _ctx: std::rc::Rc<hix::Ctx>,
//!     _func_id: u32,
//!     _call_id: u32,
//!     _arg: Vec<u8>,
//!     tx: FrameTx,
//!   ) {
//!     let _ = tx.send_status(hix::State::Ok).await;
//!   }
//! }
//!
//! let service = RpcService::new(Api);
//! ```
//!
//! The crate never takes a lock and never names `Arc`: one connection, its
//! batch context and every sub-call stay on one core.

mod call;
mod ctx;
mod error;
mod frame;
mod ip;
mod log_fmt;
mod service;
mod state;
mod tx;

pub use self::{
  call::{
    CallExtra, CallLi, DEFAULT_BATCH_LIMIT, DEFAULT_MAX_ARG_LEN, DEFAULT_MAX_BODY_LEN, ExtraKind,
    RpcCfg,
  },
  ctx::{Ctx, Ext, Extract, SetCookie, SetHeader},
  error::{ApiErr, FrameErr, Result, StatusErr},
  frame::{Frame, FrameReader, FrameRef, decode_frame_li},
  log_fmt::{
    ArgBuf, CALL_TARGET, DEFAULT_LOG_ARG_MAX, FieldScope, LogArg, LogByte, LogStr, REDACTED,
  },
  service::{FuncMeta, RpcHandler, RpcService},
  state::State,
  tx::{FrameTx, ItemFmtFn, StreamTx},
};
