//! Non-published demo of the hix RPC framework.
//!
//! One process serves the page, the browser bundle and the RPC route. Run
//! `build.sh` first: it generates the dispatcher and the JS modules, bundles
//! the page, and only then compiles this file.

use core::{cell::RefCell, convert::Infallible, time::Duration};
use std::{env, fs, io::Error as IoError, time::Instant};

use captcha_verify::{Captcha as VerifyEngine, Salt, Seed, Store};
use getrandom::fill;
use hio::rt::{Runtime, current_net_core};
use hio_srv::{Ctx, NoRoute, Response, Router, Server, Service};
use hio_srv_mw::{Cors, RealIp, TraceLog};
use hix::RpcCfg;
use hix_captcha::CaptchaLayer;
use hix_cookie::CookieI;
use ihash::{HashMap, HashMapExt};
use log::info;
use rusty_alloc_api::RustyAlloc;

#[global_allocator]
static ALLOC: RustyAlloc = RustyAlloc;

pub mod api;

#[path = "gen/mod.rs"]
pub mod r#gen;

/// Page served at `/`, generated bundle served at `/app.js`.
const PAGE: &str = include_str!("../web/index.html");
const APP: &str = include_str!("../web/dist/app.js");
const SEED_CAP: usize = 256;

/// Thread-local bounded seed store for the demo's built-in `CaptchaLayer`.
struct MemStore {
  salt: Salt,
  map: RefCell<HashMap<Seed, Instant>>,
}

impl MemStore {
  fn new(salt: Salt) -> Self {
    Self {
      salt,
      map: RefCell::new(HashMap::new()),
    }
  }
}

impl Store for MemStore {
  type Error = Infallible;

  async fn salt(&self) -> Result<Salt, Self::Error> {
    Ok(self.salt)
  }

  async fn put(&self, seed: Seed, ttl_s: u32) -> Result<(), Self::Error> {
    let now = Instant::now();
    let exp = now + Duration::from_secs(u64::from(ttl_s));
    let mut map = self.map.borrow_mut();
    if map.len() >= SEED_CAP {
      map.retain(|_, deadline| *deadline >= now);
    }
    if map.len() >= SEED_CAP
      && let Some(oldest) = map.iter().min_by_key(|(_, exp)| *exp).map(|(k, _)| *k)
    {
      map.remove(&oldest);
    }
    map.insert(seed, exp);
    Ok(())
  }

  async fn del(&self, seed: Seed) -> Result<bool, Self::Error> {
    let now = Instant::now();
    Ok(
      self
        .map
        .borrow_mut()
        .remove(&seed)
        .is_some_and(|exp| exp >= now),
    )
  }
}

async fn asset(ctx: Ctx<()>) -> Response {
  let (body, mime) = include!("../web/dist/assets.rs");
  Response::ok(body).header("content-type", mime)
}

fn main() -> hio::IoResult<()> {
  log_init::init();
  let port = env::var("PORT").unwrap_or_else(|_| "8080".to_owned());
  let mut salt = [0u8; 32];
  fill(&mut salt).map_err(|_| IoError::other("entropy failure"))?;
  let rt = Runtime::new()?;
  rt.block_on(async move {
    let rpc_cfg = RpcCfg {
      call_timeout: Some(Duration::from_secs(30)),
      slow_threshold: Some(Duration::from_secs(1)),
      ..RpcCfg::default()
    };
    let app = r#gen::mount_with(
      Router::new()
        .get("/ui/:comp/:file", asset)
        .get("/ui/:comp/:dir/:file", asset)
        .get("/icode/:file", asset)
        .get("/", || async {
          Response::ok(PAGE).header("content-type", "text/html; charset=utf-8")
        })
        .get("/app.js", || async {
          Response::ok(APP).header("content-type", "text/javascript; charset=utf-8")
        }),
      rpc_cfg,
    )
    // Built-in `POST /captcha` challenge endpoint + `Ext<Captcha>` verifier, cookies, tracing and CORS.
    .layer(CaptchaLayer::new(VerifyEngine::new(MemStore::new(salt))))
      .layer(CookieI::new())
      .layer(TraceLog::new())
      .layer(RealIp::new().trusted())
      .layer(
        Cors::new()
          .with_credential(true)
          .allow_header("accept-language"),
      );
    let srv = Server::on(current_net_core(), format!("127.0.0.1:{port}").as_str())?;
    let addr = srv.local_addr()?;
    // `test.js` waits for this file instead of polling the port.
    if let Ok(path) = env::var("HIX_DEMO_READY") {
      fs::write(path, addr.port().to_string())?;
    }
    info!("hix demo listening on http://{addr}");
    srv.serve(app).await
  })
}
