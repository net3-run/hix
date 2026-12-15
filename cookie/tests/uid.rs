//! User lookup over the RPC wire.

use std::{cell::Cell, rc::Rc};

use hio_exec::yield_now;
use hio_srv::Router;
use hio_test_http::{Resp, request as http_request, run_once};
use hix::{Ctx, FrameTx, Result, RpcHandler, RpcService, State, decode_frame_li};
use hix_cookie::{CookieI, DeviceId, Uid};
use hix_test::{encode_batch, rpc_req, sole_frame};

const ME: u32 = 1;
const PUBLIC: u32 = 2;
const GUEST: u32 = 3;
const PROFILE: u32 = 4;
const COOKIE: &str = "i=AQIDBAUGBwgJCgsMDQ4PEA";

#[test]
fn uid_borrows_and_converts_to_u64() {
  for id in [0, 42, u64::MAX] {
    let uid = Uid(id);
    let borrowed: &u64 = &uid;
    let owned: u64 = uid.into();
    assert_eq!(*borrowed, id);
    assert_eq!(uid.to_le_bytes(), id.to_le_bytes());
    assert_eq!(owned, id);
  }
}

struct Api;

async fn me(Uid(uid): Uid) -> Result<u64> {
  Ok(uid)
}

impl RpcHandler for Api {
  fn writes_head(&self, _: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, func: u32, _: u32, _: Vec<u8>, tx: FrameTx) {
    if func == PUBLIC {
      let _ = tx.send_status(State::Ok).await;
      return;
    }
    let result = match func {
      GUEST => Uid::or_0(&ctx).await,
      PROFILE => ctx.extract::<Uid>().await.map(|uid| *uid),
      _ => Uid::require(&ctx).await,
    };
    match result {
      Ok(uid) => {
        let _ = tx.reply(me(uid).await).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn request(layer: CookieI, field_li: &[(&str, &str)], func_li: &[u32]) -> Resp {
  let app = Router::new().put("/rpc", RpcService::new(Api)).layer(layer);
  run_once(app, &rpc_req("example.com", field_li, func_li))
}

#[test]
fn lookup_is_lazy_and_shared_only_within_one_batch() {
  let count = Rc::new(Cell::new(0));
  let seen = Rc::clone(&count);
  let layer = CookieI::uid(async move |device: DeviceId, host| {
    assert_eq!(host, "example.com");
    assert_eq!(
      device.bin(),
      &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
    );
    assert!(device.is_renew());
    assert!(!device.is_new());
    seen.set(seen.get() + 1);
    let id = seen.get();
    yield_now().await;
    Ok(id)
  });
  let field = [("Cookie", COOKIE)];
  request(layer.clone(), &field, &[PUBLIC]);
  assert_eq!(count.get(), 0);
  for expected in 1..=2 {
    let resp = request(layer.clone(), &field, &[ME, GUEST, PROFILE]);
    let frame_li = decode_frame_li(&resp.body).expect("frames");
    assert_eq!(frame_li.len(), 3);
    assert_eq!(count.get(), expected);
    for frame in frame_li {
      assert_eq!(frame.state, State::Ok);
      assert_eq!(icode::decode::<u64>(frame.payload).expect("uid"), expected);
    }
  }
  drop(layer);
  assert!(
    Rc::into_inner(count).is_some(),
    "lookup retained after drop"
  );
}

#[test]
fn guest_only_blocks_protected_call() {
  for call_li in [[ME, GUEST, PROFILE, PUBLIC], [GUEST, PROFILE, ME, PUBLIC]] {
    let count = Rc::new(Cell::new(0));
    let seen = Rc::clone(&count);
    let layer = CookieI::uid(async move |device, _| {
      assert!(device.is_new());
      seen.set(seen.get() + 1);
      yield_now().await;
      Ok(0)
    });
    let resp = request(layer, &[], &call_li);
    assert_eq!(resp.status, 200);
    assert_eq!(count.get(), 1);
    let mut frame_li = decode_frame_li(&resp.body).expect("frames");
    frame_li.sort_by_key(|frame| frame.call_id);
    assert_eq!(frame_li.len(), call_li.len());
    for (frame, func) in frame_li.iter().zip(call_li) {
      match func {
        PUBLIC => assert_eq!(frame.state, State::Ok),
        GUEST => {
          assert_eq!(frame.state, State::Ok);
          assert_eq!(icode::decode::<u64>(frame.payload).expect("uid"), 0);
        }
        _ => assert_eq!(frame.state, State::NeedSignin),
      }
    }
  }
}

#[test]
fn guest_binding_never_swallows_lookup_errors() {
  let layer = CookieI::uid(async |_, _| Err(State::NeedSignin.with(&42_u32)));
  let resp = request(layer, &[], &[GUEST]);
  let frame = sole_frame(&resp);
  assert_eq!(frame.state, State::NeedSignin);
  assert_eq!(icode::decode::<u32>(frame.payload).expect("payload"), 42);
  let resp = request(CookieI::new(), &[], &[GUEST]);
  assert_eq!(sole_frame(&resp).state, State::Internal);
}

#[test]
fn lookup_is_scoped_and_forwards_status() {
  let layer = CookieI::uid_head(async |_, host, head| {
    assert_eq!(host, "example.com");
    assert_eq!(head.header("authorization"), Some("test"));
    Err(State::NoPermission.with(&42_u32))
  });
  let other = CookieI::uid(async |_, _| Ok(7));
  let resp = request(layer, &[("Authorization", "test")], &[ME]);
  let frame = sole_frame(&resp);
  assert_eq!(frame.state, State::NoPermission);
  assert_eq!(icode::decode::<u32>(frame.payload).expect("payload"), 42);
  let resp = request(other, &[], &[ME]);
  assert_eq!(
    icode::decode::<u64>(sole_frame(&resp).payload).expect("uid"),
    7
  );
  let resp = request(CookieI::new(), &[], &[ME]);
  assert_eq!(sole_frame(&resp).state, State::Internal);
}

#[test]
fn lookup_uses_full_request_host_for_the_same_device() {
  let layer = CookieI::uid(async |device, host| {
    assert!(!device.is_new());
    yield_now().await;
    Ok(match host {
      "a.example.com" => 10,
      "b.example.com" => 20,
      "127.0.0.1" | "::1" => 30,
      _ => 0,
    })
  })
  .with_fixed_domain("example.com")
  .expect("domain");
  for (host, expected) in [
    ("A.Example.COM.:8443", 10),
    ("b.example.com", 20),
    ("127.0.0.1:8080", 30),
    ("[::1]:8080", 30),
    ("[0:0:0:0:0:0:0:1]", 30),
  ] {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(layer.clone());
    let resp = run_once(
      app,
      &rpc_req(
        host,
        &[
          ("Cookie", COOKIE),
          ("X-Forwarded-Host", "other.example.com"),
        ],
        &[ME],
      ),
    );
    let frame = sole_frame(&resp);
    assert_eq!(frame.state, State::Ok, "{host}");
    assert_eq!(
      icode::decode::<u64>(frame.payload).expect("uid"),
      expected,
      "{host}"
    );
  }
}

#[test]
fn invalid_host_does_not_reach_lookup() {
  for host in [
    "bad..example.com",
    "example.com:0",
    "example.com:65536",
    "[not-an-ip]",
  ] {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::uid(async |_, _| Ok(7)));
    let resp = run_once(app, &rpc_req(host, &[], &[ME]));
    assert_eq!(sole_frame(&resp).state, State::ArgsInvalid, "{host}");
  }
}

#[test]
fn inner_device_layer_never_inherits_an_outer_lookup() {
  let app = Router::new()
    .put("/rpc", RpcService::new(Api))
    .layer(CookieI::new().with_name("inner").expect("cookie name"))
    .layer(CookieI::uid(async |_, _| Ok(7)));
  let resp = run_once(app, &rpc_req("example.com", &[("Cookie", COOKIE)], &[ME]));
  assert_eq!(sole_frame(&resp).state, State::Internal);
}

#[test]
fn absolute_target_drives_lookup_and_cookie_scope() {
  let app = Router::new()
    .put("/rpc", RpcService::new(Api))
    .layer(CookieI::uid(async |_, host| {
      Ok(if host == "app.example.org" { 7 } else { 0 })
    }));
  let req = http_request(
    "PUT",
    "https://App.Example.org:8443/rpc?next=/x",
    "wrong.example.net",
    &[],
    &encode_batch(&[ME]),
  );
  let resp = run_once(app, &req);
  let frame = sole_frame(&resp);
  assert_eq!(frame.state, State::Ok);
  assert!(resp.field_li.iter().any(
    |(key, val)| key.eq_ignore_ascii_case("set-cookie") && val.contains("Domain=example.org;")
  ));
}
