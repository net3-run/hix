//! Run signed-in and guest RPC calls with a mock device-to-user mapping.

use std::rc::Rc;

use hio_srv::Router;
use hio_test_http::run_once;
use hix::{Ctx, FrameTx, Result, RpcHandler, RpcService, State};
use hix_cookie::{CookieI, DeviceId, Uid};
use hix_test::{rpc_req, sole_frame};

// Fixture only. Validate a separate session credential in a real application.
async fn lookup_uid(device: DeviceId, host: &str) -> Result<u64> {
  Ok(if host == "example.com" && device.bin() == &[7; 16] {
    42
  } else {
    0
  })
}

pub async fn me(Uid(uid): Uid) -> Result<u64> {
  Ok(uid)
}

pub async fn preview(Uid(uid_or_0): Uid) -> Result<u64> {
  Ok(uid_or_0)
}

// A generated dispatcher performs this extraction automatically.
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, func: u32, _: u32, _: Vec<u8>, tx: FrameTx) {
    let result = async {
      match func {
        1 => me(Uid::require(&ctx).await?).await,
        2 => preview(Uid::or_0(&ctx).await?).await,
        _ => Err(State::MissFunc.into()),
      }
    }
    .await;
    let _ = tx.reply(result).await;
  }
}

fn main() {
  let app = || {
    Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::uid(lookup_uid))
  };
  let req = rpc_req(
    "example.com",
    &[("Cookie", "i=BwcHBwcHBwcHBwcHBwcHBw")],
    &[1],
  );
  let resp = run_once(app(), &req);
  let frame = sole_frame(&resp);
  assert_eq!(frame.state, State::Ok);
  assert_eq!(icode::decode::<u64>(frame.payload).expect("uid"), 42);

  let guest = run_once(app(), &rpc_req("example.com", &[], &[2]));
  let frame = sole_frame(&guest);
  assert_eq!(frame.state, State::Ok);
  assert_eq!(icode::decode::<u64>(frame.payload).expect("guest"), 0);
}
