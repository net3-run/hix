//! Batch RPC over HTTP/2 prior knowledge: completion-order framing and the
//! server-streaming reply.
//!
//! The assertions are about `hix` framing, not about the HTTP/2 server
//! itself, so the test drives a plain h2 client.

use core::net::Ipv4Addr;
use std::{net::SocketAddr, rc::Rc};

use hio_buf::LocalBuf;
use hio_exec::{Executor, spawn_local};
use hio_mock::MockDriver;
use hio_net::NetCore;
use hio_req::{AlpnPolicy, ClientBuilder};
use hio_srv::{Router, Server};
use hio_tcp::TcpListener;
use hio_trait::DriverCfg;
use hix::{
  CallLi, Ctx as RpcCtx, FrameTx, RpcHandler, RpcService, State as RpcState, decode_frame_li,
};

/// Loopback address with an ephemeral port.
fn any_addr() -> SocketAddr {
  SocketAddr::from((Ipv4Addr::LOCALHOST, 0))
}

#[test]
fn rpc_batch_and_stream_over_h2() {
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    let core = NetCore::new(Rc::clone(&driver));
    let app = Router::new().put("/rpc", RpcService::new(Api));
    let listener = TcpListener::bind(core.clone(), any_addr()).expect("bind");
    let addr = listener.local_addr().expect("listener address");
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
    let batch = CallLi {
      id_li: vec![1, 2],
      func_li: vec![1, 1],
      arg_li: vec![Vec::new(), Vec::new()],
    };
    let body = client
      .put(format!("{base}/rpc"))
      .body_local(LocalBuf::from_vec(icode::encode(&batch)))
      .send()
      .await
      .expect("rpc batch request")
      .into_buf()
      .await
      .expect("rpc batch body");
    let frame_li = decode_frame_li(body.as_slice()).expect("batch frames");
    assert_eq!(frame_li.len(), 2);
    assert!(frame_li.iter().all(|frame| frame.state == RpcState::Ok));

    // One server-streaming call.
    let stream = CallLi {
      id_li: vec![9],
      func_li: vec![2],
      arg_li: vec![Vec::new()],
    };
    let body = client
      .put(format!("{base}/rpc"))
      .body_local(LocalBuf::from_vec(icode::encode(&stream)))
      .send()
      .await
      .expect("rpc stream request")
      .into_buf()
      .await
      .expect("rpc stream body");
    let frame_li = decode_frame_li(body.as_slice()).expect("stream frames");
    assert_eq!(frame_li.len(), 4);
    assert_eq!(frame_li[0].state, RpcState::StreamItem);
    assert_eq!(frame_li[1].state, RpcState::StreamItem);
    assert_eq!(frame_li[2].state, RpcState::StreamItem);
    assert_eq!(frame_li[3].state, RpcState::StreamEnd);
  });
}

/// RPC dispatcher used by the wire tests: one unary, one streaming call.
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, _ctx: Rc<RpcCtx>, func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match func_id {
      1 => {
        let _ = tx.ok(&"one").await;
      }
      2 => {
        let stream = tx.stream_tx::<String>();
        for item in ["a", "b", "c"] {
          if stream.send(&item.to_owned()).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      _ => {
        let _ = tx.send_status(RpcState::MissFunc).await;
      }
    }
  }
}
