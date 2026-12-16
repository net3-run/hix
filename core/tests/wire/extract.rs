//! Client IP extraction through the generic request attributes.

use std::rc::Rc;

use hio_srv::Router;
use hio_srv_mw::{Ip, RealIp};
use hio_test_http::run_once;
use hix::{Ctx, FrameTx, RpcHandler, RpcService};
use hix_test::{assert_unary, rpc_req};

/// Test dispatcher: reports the extracted client IP.
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<Ip>().await {
      Ok(ip) => {
        let _ = tx.ok(&ip.0.to_string()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

#[test]
fn ip_extractor_reads_the_real_ip_attribute() {
  let proxy = [("X-Real-IP", "203.0.113.7")];
  // Without a trusted header the connected peer wins.
  for (field_li, expected) in [(proxy.as_slice(), "203.0.113.7"), (&[], "127.0.0.1")] {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(RealIp::new().trusted());
    let resp = run_once(app, &rpc_req("example.com", field_li, &[1]));
    assert_eq!(resp.status, 200);
    assert_unary(&resp.body, &[(1, expected)]);
  }
}
