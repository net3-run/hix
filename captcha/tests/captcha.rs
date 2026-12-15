//! End-to-end behaviour of the captcha token extractor.

use std::rc::Rc;

use hio_srv::Router;
use hio_test_http::run_once;
use hix::{Ctx, FrameTx, Result, RpcHandler, RpcService, State};
use hix_captcha::CaptchaToken;
use hix_test::{rpc_req, sole_frame};

/// Business error of the captcha-required call.
#[derive(Debug, icode::Encode)]
enum BizErr {
  /// The captcha was rejected.
  Locked,
}

/// Business function forwarding both extractor and token failures with `?`.
async fn need_captcha(ctx: &Ctx) -> Result<(), BizErr> {
  let token = ctx.extract::<CaptchaToken>().await?;
  if token.require()?.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(())
}

/// Test dispatcher: one function id per value under test.
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match func_id {
      3 => match ctx.extract::<CaptchaToken>().await {
        Ok(token) => {
          let _ = tx
            .ok(&token.0.as_deref().unwrap_or_default().to_vec())
            .await;
        }
        Err(err) => {
          let _ = tx.send_state(err.0, err.1).await;
        }
      },
      5 => match need_captcha(&ctx).await {
        Ok(()) => {
          let _ = tx.ok(&"captcha ok").await;
        }
        Err(err) => {
          let _ = tx.reply::<(), BizErr>(Err(err)).await;
        }
      },
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

#[test]
fn captcha_token_parsing() {
  // Canonical unpadded base64url of `hello`.
  let resp = run_once(
    Router::new().put("/rpc", RpcService::new(Api)),
    &rpc_req("x", &[("c", "aGVsbG8")], &[3]),
  );
  assert_eq!(resp.status, 200);
  let frame = sole_frame(&resp);
  assert_eq!(frame.state, State::Ok);
  assert_eq!(
    icode::decode::<Vec<u8>>(frame.payload).expect("bytes"),
    b"hello"
  );

  // Padding, foreign characters and an empty value are rejected.
  for bad in ["aGVsbG8=", "!!!!", "a", ""] {
    let resp = run_once(
      Router::new().put("/rpc", RpcService::new(Api)),
      &rpc_req("x", &[("c", bad)], &[3]),
    );
    assert_eq!(sole_frame(&resp).state, State::ArgsInvalid, "value {bad}");
  }

  // The absent case still extracts, as an empty token.
  let resp = run_once(
    Router::new().put("/rpc", RpcService::new(Api)),
    &rpc_req("x", &[], &[3]),
  );
  let frame = sole_frame(&resp);
  assert_eq!(frame.state, State::Ok);
  assert!(
    icode::decode::<Vec<u8>>(frame.payload)
      .expect("bytes")
      .is_empty()
  );
}

#[test]
fn captcha_require_forwards_status() {
  // `require()?` compiles and runs inside a `Result<_, BizErr>` function.
  let resp = run_once(
    Router::new().put("/rpc", RpcService::new(Api)),
    &rpc_req("x", &[("c", "aGVsbG8")], &[5]),
  );
  assert_eq!(sole_frame(&resp).state, State::Ok);

  let resp = run_once(
    Router::new().put("/rpc", RpcService::new(Api)),
    &rpc_req("x", &[], &[5]),
  );
  assert_eq!(sole_frame(&resp).state, State::Captcha);
}

#[cfg(feature = "verify")]
mod verify_test {
  use core::{cell::RefCell, convert::Infallible, result::Result as CoreResult};
  use std::rc::Rc;

  use captcha_verify::{Captcha as VerifyEngine, Challenge, Config, Salt, Seed, Store, target_li};
  use hio_http_base::b64;
  use hio_srv::Router;
  use hio_test_http::{request, run_once};
  use hix::{Ctx, Ext, FrameTx, Result, RpcHandler, RpcService, State};
  use hix_captcha::{CAPTCHA_PATH, Captcha, CaptchaLayer};
  use hix_test::{rpc_req, sole_frame};
  use ihash::{HashSet, HashSetExt};

  const TEST_SALT: Salt = [0x42u8; 32];

  #[derive(Clone)]
  struct MemStore(Rc<RefCell<HashSet<Seed>>>);

  impl Store for MemStore {
    type Error = Infallible;

    async fn salt(&self) -> CoreResult<Salt, Self::Error> {
      Ok(TEST_SALT)
    }

    async fn put(&self, seed: Seed, _ttl_s: u32) -> CoreResult<(), Self::Error> {
      self.0.borrow_mut().insert(seed);
      Ok(())
    }

    async fn del(&self, seed: Seed) -> CoreResult<bool, Self::Error> {
      Ok(self.0.borrow_mut().remove(&seed))
    }
  }

  struct GuardApi;

  async fn guarded(_cap: Ext<Captcha>) -> Result<&'static str> {
    Ok("verified")
  }

  impl RpcHandler for GuardApi {
    fn writes_head(&self, _func_id: u32) -> bool {
      false
    }

    async fn call(&self, ctx: Rc<Ctx>, func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
      if func_id != 1 {
        let _ = tx.send_status(State::MissFunc).await;
        return;
      }
      match ctx.extract::<Captcha>().await {
        Ok(cap) => {
          let _ = tx.reply(guarded(Ext(cap)).await).await;
        }
        Err(err) => {
          let _ = tx.send_state(err.0, err.1).await;
        }
      }
    }
  }

  #[test]
  fn builtin_captcha_layer_serves_post_and_verifies_click() {
    let store = MemStore(Rc::new(RefCell::new(HashSet::new())));
    let layer = CaptchaLayer::new(VerifyEngine::new(store));

    // 1. POST /captcha returns 200 and a raw icode-encoded Challenge.
    let app = Router::new()
      .put("/rpc", RpcService::new(GuardApi))
      .layer(layer.clone());
    let create_resp = run_once(app, &request("POST", CAPTCHA_PATH, "x", &[], &[]));
    assert_eq!(create_resp.status, 200);
    let ch: Challenge = icode::decode(&create_resp.body).expect("challenge");
    assert_eq!(ch.round_li.len(), 2);

    // 2. Calling GuardApi without header `c` returns State::Captcha with a fresh Challenge.
    let app = Router::new()
      .put("/rpc", RpcService::new(GuardApi))
      .layer(layer.clone());
    let miss_resp = run_once(app, &rpc_req("rpc", &[], &[1]));
    let miss_frame = sole_frame(&miss_resp);
    assert_eq!(miss_frame.state, State::Captcha);
    let _: Challenge = icode::decode(miss_frame.payload).expect("fresh challenge");

    // 3. Submitting wrong clicks returns State::Captcha with a fresh Challenge.
    let bad_tok = b64::encode(&icode::encode(&(ch.seed, vec![(0u16, 0u16)])));
    let app = Router::new()
      .put("/rpc", RpcService::new(GuardApi))
      .layer(layer.clone());
    let fail_resp = run_once(app, &rpc_req("rpc", &[("c", &bad_tok)], &[1]));
    let fail_frame = sole_frame(&fail_resp);
    assert_eq!(fail_frame.state, State::Captcha);
    let ch2: Challenge = icode::decode(fail_frame.payload).expect("retry challenge");

    // 4. Submitting valid clicks for the fresh challenge passes, and replay is rejected.
    let cfg = Config::default();
    let click_li: Vec<(u16, u16)> = target_li(&cfg, &TEST_SALT, &ch2.seed, cfg.round_cnt)
      .unwrap()
      .into_iter()
      .map(|t| (t.cx, t.cy))
      .collect();
    let ok_tok = b64::encode(&icode::encode(&(ch2.seed, click_li)));

    let app = Router::new()
      .put("/rpc", RpcService::new(GuardApi))
      .layer(layer.clone());
    let ok_resp = run_once(app, &rpc_req("rpc", &[("c", &ok_tok)], &[1]));
    let ok_frame = sole_frame(&ok_resp);
    assert_eq!(ok_frame.state, State::Ok);
    assert_eq!(
      icode::decode::<String>(ok_frame.payload).expect("ok"),
      "verified"
    );

    let app = Router::new()
      .put("/rpc", RpcService::new(GuardApi))
      .layer(layer);
    let replay_resp = run_once(app, &rpc_req("rpc", &[("c", &ok_tok)], &[1]));
    assert_eq!(sole_frame(&replay_resp).state, State::Captcha);

    // 5. An unmounted router receives State::Internal even after CaptchaLayer ran on this thread.
    let unmounted = run_once(
      Router::new().put("/rpc", RpcService::new(GuardApi)),
      &rpc_req("rpc", &[], &[1]),
    );
    assert_eq!(sole_frame(&unmounted).state, State::Internal);
  }
}
