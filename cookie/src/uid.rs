//! Lazy, per-batch user lookup for the device cookie.

use core::{
  fmt::{Debug, Formatter, Result as FmtResult},
  future::Future,
  ops::Deref,
  pin::Pin,
  result::Result as CoreResult,
};
use std::rc::Rc;

use hio_srv::RequestHead;
use hix::{Ctx, Extract, Result, State, StatusErr};

use crate::{CookieI, DeviceId, Uid, domain::request_host};

impl Deref for Uid {
  type Target = u64;

  #[inline]
  fn deref(&self) -> &u64 {
    &self.0
  }
}

impl From<Uid> for u64 {
  #[inline]
  fn from(uid: Uid) -> Self {
    uid.0
  }
}

type LookupFuture<'a> = Pin<Box<dyn Future<Output = Result<u64>> + 'a>>;

trait Lookup {
  fn call<'a>(&'a self, device: DeviceId, host: &'a str, head: &'a RequestHead)
  -> LookupFuture<'a>;
}

impl<F: AsyncFn(DeviceId, &str, &RequestHead) -> Result<u64>> Lookup for F {
  fn call<'a>(
    &'a self,
    device: DeviceId,
    host: &'a str,
    head: &'a RequestHead,
  ) -> LookupFuture<'a> {
    Box::pin(self(device, host, head))
  }
}

/// Type-erased once when the layer is built, then borrowed from each request.
pub(crate) struct Resolver(Box<dyn Lookup>);

impl Debug for Resolver {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    f.write_str("Resolver")
  }
}

impl CookieI {
  /// Resolves a device to a user only when a call requests `Uid`.
  ///
  /// The second argument is the lowercase request host without its port
  /// or trailing dot. Check it against the domains served by your application.
  /// Return `Ok(0)` for a signed-out device. The device cookie is client
  /// controlled. Use [`Self::uid_head`] to validate a separate credential.
  #[must_use]
  pub fn uid(lookup: impl AsyncFn(DeviceId, &str) -> Result<u64> + 'static) -> Self {
    Self::uid_head(async move |device, host, _| lookup(device, host).await)
  }

  /// Like [`Self::uid`], with the request head for session validation.
  #[must_use]
  pub fn uid_head(
    lookup: impl AsyncFn(DeviceId, &str, &RequestHead) -> Result<u64> + 'static,
  ) -> Self {
    let mut layer = Self::new();
    layer.lookup = Some(Rc::new(Resolver(Box::new(lookup))));
    layer
  }
}

// Cache the raw lookup separately from each call's sign-in requirement.
struct Session(Uid);

impl Extract for Session {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let lookup = ctx.shared::<Resolver>().ok_or(State::Internal)?;
    let host = request_host(ctx.head()).ok_or(State::ArgsInvalid)?;
    let device = ctx.extract::<DeviceId>().await?;
    Ok(Self(Uid(lookup.0.call(*device, &host, ctx.head()).await?)))
  }
}

impl Uid {
  /// Returns the cached user id, including zero for a guest.
  ///
  /// # Errors
  ///
  /// Propagates lookup and request errors, including explicit sign-in errors.
  pub async fn or_0(ctx: &Ctx) -> CoreResult<Self, StatusErr> {
    Ok(ctx.extract::<Session>().await?.0)
  }

  /// Returns the signed-in user id.
  ///
  /// # Errors
  ///
  /// Propagates lookup errors and rejects zero with [`State::NeedSignin`].
  pub async fn require(ctx: &Ctx) -> CoreResult<Self, StatusErr> {
    match Self::or_0(ctx).await? {
      Self(0) => Err(State::NeedSignin.into()),
      uid => Ok(uid),
    }
  }
}

impl Extract for Uid {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    Ok(Self::require(ctx).await?)
  }
}
