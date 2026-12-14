//! Built-in click CAPTCHA `POST /captcha` endpoint and automatic [`Captcha`] extractor.

use core::{
  cell::{Cell, RefCell},
  future::Future,
  pin::Pin,
  result::Result as CoreResult,
};
use std::rc::Rc;

use captcha_verify::{Captcha as VerifyEngine, Error as VerifyErr, Seed, Store};
use hio_http_base::vocab::{Method, StatusCode};
use hio_srv::{AttrValue, Ctx as SrvCtx, Layer, Response, Service};
use hix::{ApiErr, Ctx, Extract, Result, State};
use ihash::{HashMap, HashMapExt};

use crate::captcha::CaptchaToken;

/// Default router path handling click CAPTCHA challenge generation on `POST`.
pub const CAPTCHA_PATH: &str = "/captcha";

/// Request attribute identifying the mounted [`CaptchaLayer`] instance.
const ATTR_CAPTCHA_ID: &str = "hix.captcha.id";

type BoxFut<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;
type ClickAnswer = (Seed, Vec<(u16, u16)>);
type BackendMap = HashMap<u64, Rc<dyn CaptchaBackend>>;

trait CaptchaBackend {
  fn create_raw(&self) -> BoxFut<'_, CoreResult<Vec<u8>, State>>;
  fn verify_raw(&self, raw: Vec<u8>) -> BoxFut<'_, CoreResult<(), State>>;
}

impl<S: Store> CaptchaBackend for VerifyEngine<S> {
  fn create_raw(&self) -> BoxFut<'_, CoreResult<Vec<u8>, State>> {
    Box::pin(async move {
      let ch = self.create().await.map_err(|_| State::Internal)?;
      Ok(icode::encode(&ch))
    })
  }

  fn verify_raw(&self, raw: Vec<u8>) -> BoxFut<'_, CoreResult<(), State>> {
    Box::pin(async move {
      let Ok((seed, click_li)) = icode::decode::<ClickAnswer>(&raw) else {
        return Err(State::Captcha);
      };
      match self.verify(seed, &click_li).await {
        Ok(()) => Ok(()),
        Err(VerifyErr::Store(_)) => Err(State::Internal),
        Err(_) => Err(State::Captcha),
      }
    })
  }
}

thread_local! {
  static NEXT_ID: Cell<u64> = const { Cell::new(1) };
  static REGISTRY: RefCell<BackendMap> = RefCell::new(HashMap::new());
}

/// Verified click CAPTCHA guard extracted from the `c` retry header.
///
/// A malformed `c` header (invalid base64url) fails extraction with [`State::ArgsInvalid`];
/// a missing, undecodable, expired or wrong click answer fails with [`State::Captcha`]
/// carrying a fresh icode-encoded [`captcha_verify::Challenge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Captcha;

impl Extract for Captcha {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let token = CaptchaToken::from_head(ctx.head())?;
    let Some(AttrValue::Uint(id)) = ctx.attr(ATTR_CAPTCHA_ID) else {
      return Err(State::Internal.into());
    };
    let backend = REGISTRY
      .with(|map| map.borrow().get(id).map(Rc::clone))
      .ok_or_else(|| ApiErr::from(State::Internal))?;
    if let Some(raw) = token.0 {
      match backend.verify_raw(raw).await {
        Ok(()) => return Ok(Self),
        Err(State::Captcha) => {}
        Err(state) => return Err(state.into()),
      }
    }
    let raw = backend.create_raw().await.map_err(ApiErr::from)?;
    Err(ApiErr::Status(State::Captcha, raw))
  }
}

/// Router middleware providing `POST /captcha` and backing [`Captcha`] extraction.
pub struct CaptchaLayer<S: Store + 'static> {
  cap: Rc<VerifyEngine<S>>,
  path: &'static str,
}

impl<S: Store + 'static> Clone for CaptchaLayer<S> {
  fn clone(&self) -> Self {
    Self {
      cap: Rc::clone(&self.cap),
      path: self.path,
    }
  }
}

impl<S: Store + 'static> CaptchaLayer<S> {
  /// Creates a middleware backed by `cap` on the default [`CAPTCHA_PATH`] (`/captcha`).
  #[must_use]
  pub fn new(cap: VerifyEngine<S>) -> Self {
    Self {
      cap: Rc::new(cap),
      path: CAPTCHA_PATH,
    }
  }

  /// Overrides the route path handled on `POST` for challenge generation.
  #[must_use]
  pub const fn with_path(mut self, path: &'static str) -> Self {
    self.path = path;
    self
  }
}

/// Service produced by [`CaptchaLayer`].
pub struct CaptchaSvc<Inner> {
  inner: Inner,
  path: &'static str,
  id: u64,
  backend: Rc<dyn CaptchaBackend>,
}

impl<Inner> Drop for CaptchaSvc<Inner> {
  fn drop(&mut self) {
    REGISTRY.with(|map| {
      map.borrow_mut().remove(&self.id);
    });
  }
}

impl<Inner, S: Store + 'static> Layer<Inner> for CaptchaLayer<S> {
  type Service = CaptchaSvc<Inner>;

  fn wrap(&self, inner: Inner) -> Self::Service {
    let cap = Rc::clone(&self.cap);
    let backend: Rc<dyn CaptchaBackend> = cap;
    let id = NEXT_ID.with(|seq| {
      let id = seq.get();
      seq.set(id + 1);
      id
    });
    REGISTRY.with(|map| {
      map.borrow_mut().insert(id, Rc::clone(&backend));
    });
    CaptchaSvc {
      inner,
      path: self.path,
      id,
      backend,
    }
  }
}

impl<St, Inner: Service<St>> Service<St> for CaptchaSvc<Inner> {
  async fn call(&self, mut ctx: SrvCtx<St>) -> Response {
    if ctx.method() == Method::Post && ctx.path() == self.path {
      return match self.backend.create_raw().await {
        Ok(raw) => Response::from_vec(StatusCode::OK, raw)
          .header("content-type", "application/octet-stream")
          .header("cache-control", "no-store"),
        Err(_) => Response::new(StatusCode::INTERNAL_SERVER_ERROR),
      };
    }
    ctx.set_attr(ATTR_CAPTCHA_ID, AttrValue::Uint(self.id));
    self.inner.call(ctx).await
  }
}
