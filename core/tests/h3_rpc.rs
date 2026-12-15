//! Batch RPC over HTTP/3: completion-order framing, the write-head cookie
//! barrier and the server-streaming reply.
//!
//! The assertions are about `hix` framing over a real QUIC connection,
//! not about the HTTP/3 server itself.

use std::{rc::Rc, sync::Arc, time::Duration};

use hio::{Runtime, rt::current_net_core, spawn_local};
use hio_buf::LocalBuf;
use hio_exec::yield_now;
use hio_h3::{H3ClientConn, H3ConnCfg, RequestHead};
use hio_quic::{ClientCfg, Endpoint, EndpointCfg, ServerCfg, crypto::provider};
use hio_quic_dcid::DcidRoute;
use hio_signal::ShutdownFlag;
use hio_srv::{H3Cfg, MethodFilter, Router, Server, SrvCfg};
use hio_udp::UdpSock;
use hix::{CallLi, Ctx, FrameTx, RpcHandler, RpcService, SetCookie, State, decode_frame_li};
use rustls::{
  ClientConfig, RootCertStore, ServerConfig,
  pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
};

/// Server name carried by the generated certificate.
const SERVER_NAME: &str = "localhost";

/// ALPN protocol of HTTP/3.
const ALPN: &[u8] = hio_h3::ALPN_H3;

/// Builds a self-signed client/server pair with the HTTP/3 ALPN.
#[expect(
  clippy::disallowed_types,
  reason = "rustls QUIC configuration is shared through Arc"
)]
fn tls_pair() -> (Arc<ClientConfig>, Arc<ServerConfig>) {
  let cert_der = CertificateDer::from(hio_fixture::LOCALHOST_CERT_DER);
  let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(hio_fixture::KEY_DER));
  let mut root = RootCertStore::empty();
  root.add(cert_der.clone()).expect("trust anchor");
  let mut client = ClientConfig::builder_with_provider(Arc::new(provider()))
    .with_safe_default_protocol_versions()
    .expect("safe protocol versions")
    .with_root_certificates(root)
    .with_no_client_auth();
  client.alpn_protocols = vec![ALPN.to_vec()];
  let mut server = ServerConfig::builder_with_provider(Arc::new(provider()))
    .with_safe_default_protocol_versions()
    .expect("safe protocol versions")
    .with_no_client_auth()
    .with_single_cert(vec![cert_der], key)
    .expect("server configuration");
  server.alpn_protocols = vec![ALPN.to_vec()];
  (Arc::new(client), Arc::new(server))
}

/// Request head helper for the HTTP/3 client.
fn h3_head(method: &str, path: &str) -> RequestHead {
  RequestHead {
    method: LocalBuf::copy_from_slice(method.as_bytes()),
    scheme: Some(LocalBuf::from_static(b"https")),
    authority: Some(LocalBuf::from_static(SERVER_NAME.as_bytes())),
    path: Some(LocalBuf::copy_from_slice(path.as_bytes())),
    field_li: Vec::new(),
    content_length: None,
  }
}

#[test]
fn rpc_batch_stream_and_cookie_over_h3() {
  let runtime = Runtime::new().expect("runtime");
  runtime.block_on(async {
    let flag = ShutdownFlag::new();
    let server = Server::on(current_net_core(), "127.0.0.1:0")
      .expect("bind")
      .cfg(SrvCfg::new().with_drain_timeout(Duration::from_secs(5)))
      .with_shutdown_flag(flag.clone());
    let addr = server.local_addr().expect("local address");
    let (client_tls, server_tls) = tls_pair();
    let h3 = H3Cfg::new(
      addr,
      ServerCfg {
        cfg: EndpointCfg::default().with_identity(DcidRoute::new(0, 0)),
        tls: server_tls,
      },
    );
    spawn_local(async move {
      server
        .serve_h3(
          Router::new().route("/rpc", MethodFilter::Put, RpcService::new(Api)),
          h3,
        )
        .await
        .expect("h3 server");
    })
    .detach();

    let client = Rc::new(
      Endpoint::client(
        UdpSock::bind(current_net_core(), "127.0.0.1:0").expect("client socket"),
        ClientCfg {
          cfg: EndpointCfg::default(),
          tls: client_tls,
        },
      )
      .expect("client endpoint"),
    );
    spawn_local({
      let client = Rc::clone(&client);
      let flag = flag.clone();
      async move {
        let _ = client.run(&flag).await;
      }
    })
    .detach();
    let conn = client
      .connect(addr, SERVER_NAME)
      .await
      .expect("h3 handshake");
    let h3 = H3ClientConn::connect(conn, H3ConnCfg::default())
      .await
      .expect("h3 client");

    // Three unary calls in one batch, answered in completion order.
    let batch = CallLi {
      id_li: vec![3, 1, 2],
      func_li: vec![1, 1, 1],
      arg_li: vec![Vec::new(), Vec::new(), Vec::new()],
    };
    let resp = h3
      .request(h3_head("PUT", "/rpc"), &icode::encode(&batch))
      .await
      .expect("rpc batch");
    let frame_li = decode_frame_li(&resp.body).expect("batch frames");
    assert_eq!(frame_li.len(), 3);
    assert!(frame_li.iter().all(|frame| frame.state == State::Ok));
    let mut id_li: Vec<u32> = frame_li.iter().map(|frame| frame.call_id).collect();
    id_li.sort_unstable();
    assert_eq!(id_li, vec![1, 2, 3]);

    // A deferred `Set-Cookie` head reaches the client with the response.
    let cookie = CallLi {
      id_li: vec![9],
      func_li: vec![3],
      arg_li: vec![Vec::new()],
    };
    let resp = h3
      .request(h3_head("PUT", "/rpc"), &icode::encode(&cookie))
      .await
      .expect("rpc cookie");
    assert!(
      resp.header_li.iter().any(
        |field| field.name.as_slice() == b"set-cookie" && field.value.starts_with(b"sid=token")
      )
    );

    // One server-streaming call.
    let stream = CallLi {
      id_li: vec![10],
      func_li: vec![2],
      arg_li: vec![Vec::new()],
    };
    let resp = h3
      .request(h3_head("PUT", "/rpc"), &icode::encode(&stream))
      .await
      .expect("rpc stream");
    let frame_li = decode_frame_li(&resp.body).expect("stream frames");
    assert_eq!(frame_li.len(), 4);
    assert_eq!(frame_li[3].state, State::StreamEnd);
  });
}

/// RPC dispatcher used by the wire tests.
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 3
  }

  async fn call(&self, ctx: Rc<Ctx>, func_id: u32, call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match func_id {
      1 => {
        // Different yields make the completion order differ from the request
        // order, which the client must still match by call id.
        for _ in 0..(call_id % 4) {
          yield_now().await;
        }
        let _ = tx.ok(&call_id).await;
      }
      2 => {
        let stream = tx.stream_tx::<u32>();
        for item in 0..3_u32 {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      3 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"cookie").await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}
