//! End-to-end behaviour of the captcha token extractor.

use std::rc::Rc;

use hio_srv::Router;
use hio_test_http::{Resp, request, run_once};
use hix::{CallExtra, CallLi, Ctx, ExtraKind, FrameTx, Result, RpcHandler, RpcService, State};
use hix_captcha::CaptchaToken;
use hix_test::{assert_unary, rpc_req, sole_frame};

const PARSE: u32 = 3;
const REQUIRE: u32 = 5;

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
      PARSE => match ctx.extract::<CaptchaToken>().await {
        Ok(token) => {
          let _ = tx.ok((*token).as_ref().unwrap_or_default()).await;
        }
        Err(err) => {
          let _ = tx.send_state(err.0, err.1).await;
        }
      },
      REQUIRE => match need_captcha(&ctx).await {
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

fn captcha_req(func: u32, captcha_answer: Option<Vec<u8>>) -> Vec<u8> {
  // An opaque extension must not be mistaken for an answer, even when first.
  let mut extra_li = vec![CallExtra {
    kind: u8::MAX,
    data: vec![42],
  }];
  if let Some(data) = captcha_answer {
    extra_li.push(CallExtra::new(ExtraKind::CaptchaAnswer, data));
  }
  let body = icode::encode(&CallLi {
    id_li: vec![1],
    func_li: vec![func],
    arg_li: vec![Vec::new()],
    extra_li,
  });
  request("PUT", "/rpc", "x", &[], &body)
}

fn token_request(func: u32, captcha_answer: Option<Vec<u8>>) -> Resp {
  let app = Router::new().put("/rpc", RpcService::new(Api));
  run_once(app, &captcha_req(func, captcha_answer))
}

#[test]
fn captcha_token_parsing() {
  for answer in [Some(vec![0, 0x80, 0xff, 13, 10]), None] {
    let resp = token_request(PARSE, answer.clone());
    let frame = sole_frame(&resp);
    assert_eq!(frame.call_id, 1);
    assert_eq!(frame.state, State::Ok);
    assert_eq!(
      icode::decode::<Vec<u8>>(frame.payload).expect("bytes"),
      answer.unwrap_or_default()
    );
  }
  let app = Router::new().put("/rpc", RpcService::new(Api));
  let ignored = run_once(app, &rpc_req("x", &[("c", "ignored")], &[REQUIRE]));
  assert_eq!(sole_frame(&ignored).state, State::Captcha);
}

#[test]
fn captcha_require_forwards_status() {
  // `require()?` compiles and runs inside a `Result<_, BizErr>` function.
  let resp = token_request(REQUIRE, Some(vec![0xff]));
  assert_unary(&resp.body, &[(1, "captcha ok")]);
  let resp = token_request(REQUIRE, None);
  assert_eq!(sole_frame(&resp).state, State::Captcha);
}

#[cfg(feature = "verify")]
mod verify_test {
  use core::{cell::RefCell, convert::Infallible, result::Result as CoreResult};
  use std::rc::Rc;

  use captcha_verify::{Captcha as VerifyEngine, Challenge, Config, Salt, Seed, Store, target_li};
  use hio_srv::Router;
  use hio_test_http::{request, run_once};
  use hix::{Ctx, Ext, FrameTx, Result, RpcHandler, RpcService, State};
  use hix_captcha::{CAPTCHA_PATH, Captcha, CaptchaLayer};
  use hix_test::{assert_unary, rpc_req, sole_frame};
  use ihash::{HashSet, HashSetExt};

  use super::captcha_req;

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

    let app = || Router::new().put("/rpc", RpcService::new(GuardApi));

    // 1. POST /captcha returns 200 and a raw icode-encoded Challenge.
    let create_resp = run_once(
      app().layer(layer.clone()),
      &request("POST", CAPTCHA_PATH, "x", &[], &[]),
    );
    assert_eq!(create_resp.status, 200);
    let ch: Challenge = icode::decode(&create_resp.body).expect("challenge");
    assert_eq!(ch.round_li.len(), 2);

    // 2. Calling GuardApi without an answer returns State::Captcha with a fresh Challenge.
    let missing = rpc_req("rpc", &[], &[1]);
    let miss_resp = run_once(app().layer(layer.clone()), &missing);
    let miss_frame = sole_frame(&miss_resp);
    assert_eq!(miss_frame.state, State::Captcha);
    let _: Challenge = icode::decode(miss_frame.payload).expect("fresh challenge");

    // 3. Submitting wrong clicks returns State::Captcha with a fresh Challenge.
    let bad_tok = icode::encode(&(ch.seed, vec![(0u16, 0u16)]));
    let fail_resp = run_once(app().layer(layer.clone()), &captcha_req(1, Some(bad_tok)));
    let fail_frame = sole_frame(&fail_resp);
    assert_eq!(fail_frame.state, State::Captcha);
    let ch2: Challenge = icode::decode(fail_frame.payload).expect("retry challenge");

    // 4. Submitting valid clicks for the fresh challenge passes, and replay is rejected.
    let cfg = Config::default();
    let click_li: Vec<(u16, u16)> = target_li(&cfg, &TEST_SALT, &ch2.seed, cfg.round_cnt)
      .expect("challenge target")
      .into_iter()
      .map(|t| (t.cx, t.cy))
      .collect();
    let ok_tok = icode::encode(&(ch2.seed, click_li));

    let valid = captcha_req(1, Some(ok_tok));
    let ok_resp = run_once(app().layer(layer.clone()), &valid);
    assert_unary(&ok_resp.body, &[(1, "verified")]);

    let replay_resp = run_once(app().layer(layer), &valid);
    assert_eq!(sole_frame(&replay_resp).state, State::Captcha);

    // 5. An unmounted router receives State::Internal even after CaptchaLayer ran on this thread.
    let unmounted = run_once(app(), &missing);
    assert_eq!(sole_frame(&unmounted).state, State::Internal);
  }
}
