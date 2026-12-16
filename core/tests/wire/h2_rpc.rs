//! Batch RPC over HTTP/2 prior knowledge: completion-order framing and the
//! server-streaming reply.
//!
//! The assertions are about `hix` framing, not about the HTTP/2 server
//! itself, so the test drives a plain h2 client.

use std::rc::Rc;

use hio_buf::LocalBuf;
use hio_exec::{Executor, spawn_local};
use hio_mock::MockDriver;
use hio_req::{AlpnPolicy, ClientBuilder};
use hio_srv::{Router, Server};
use hio_test_http::listen;
use hio_trait::DriverCfg;
use hix::{Ctx as RpcCtx, FrameTx, FuncMeta, RpcHandler, RpcService, State as RpcState};
use hix_test::{assert_unary, encode_batch, encode_call};

use super::{assert_stream, send_text_stream};

#[test]
fn rpc_batch_and_stream_over_h2() {
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    let (listener, addr) = listen(&driver);
    let _server = spawn_local(async move { Server::with_listener(listener).serve(app).await });

    let client = Rc::new(
      ClientBuilder::new(Rc::clone(&driver))
        .with_clock(Rc::clone(&driver))
        .with_alpn(AlpnPolicy::H2PriorKnowledge)
        .build()
        .expect("plain h2 client"),
    );
    let base = format!("http://127.0.0.1:{}", addr.port());

    // One batch of two unary calls, answered in completion order.
    let body = client
      .put(format!("{base}/rpc"))
      .body_local(LocalBuf::from_vec(encode_batch(&[1, 1])))
      .send()
      .await
      .expect("rpc batch request")
      .into_buf()
      .await
      .expect("rpc batch body");
    assert_unary(body.as_slice(), &[(1, "one"), (2, "one")]);

    // One server-streaming call.
    let stream = encode_call(9, 2, Vec::new());
    let body = client
      .put(format!("{base}/rpc"))
      .body_local(LocalBuf::from_vec(stream))
      .send()
      .await
      .expect("rpc stream request")
      .into_buf()
      .await
      .expect("rpc stream body");
    assert_stream(body.as_slice(), 9, &["a", "b", "c"]);
  });
}

/// RPC dispatcher used by the wire tests: one unary, one streaming call.
struct Api;

impl RpcHandler for Api {
  fn func_meta(&self, func_id: u32) -> &'static FuncMeta {
    match func_id {
      2 => &FuncMeta {
        is_stream: true,
        ..FuncMeta::DEFAULT
      },
      _ => &FuncMeta::DEFAULT,
    }
  }

  async fn call(&self, _ctx: Rc<RpcCtx>, func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match func_id {
      1 => {
        let _ = tx.ok(&"one").await;
      }
      2 => send_text_stream(tx).await,
      _ => {
        let _ = tx.send_status(RpcState::MissFunc).await;
      }
    }
  }
}
