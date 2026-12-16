//! Device cookie middleware, its domain policy and the `DeviceId` extractor.
//!
//! # Cookie value
//!
//! The `i` cookie has a fixed layout: a sixteen-byte id in unpadded base64url
//! (22 characters) followed by the issue day as a three-byte count in unpadded
//! base64url (4 characters), with no separator. Renewal is a multi-day
//! decision, so a whole-day field is enough and keeps the value shorter than a
//! timestamp. The id is generated once per device and stays stable; the day
//! only tells the middleware when to refresh `Max-Age`, so no second marker
//! cookie is needed. Reusing the cookie within the renewal interval writes no
//! header.
//! Folding the marker into the value removes one cookie and one header on
//! renewal; the price is that the value changes when the interval expires, so
//! consumers that need a stable key must cut the prefix.
//!
//! # Edge routing
//!
//! The id never changes, but the issue day does, so the stable key is the
//! twenty-two character prefix. An edge proxy can cut it and pin a device to
//! one upstream. In nginx, put both `map` blocks in the `http` context:
//!
//! ```nginx
//! map $cookie_i $device_key {
//!   "~^\"?(?<id>[A-Za-z0-9_-]{22})" $id;
//!   default "";
//! }
//!
//! # A first request carries no cookie; fall back to the peer address so new
//! # devices still spread across upstreams.
//! map $device_key $route_key {
//!   ""      $remote_addr;
//!   default $device_key;
//! }
//!
//! upstream api {
//!   hash $route_key consistent;
//!   server 10.0.0.1:8080;
//!   server 10.0.0.2:8080;
//! }
//!
//! server {
//!   location /rpc {
//!     proxy_set_header Host $host;
//!     proxy_set_header X-Forwarded-Host $host;
//!     proxy_pass http://api;
//!   }
//! }
//! ```
//!
//! Rename the cookie in [`CookieI::with_name`], and `$cookie_i` becomes the
//! corresponding `$cookie_<name>` variable. Consistent hashing keeps the map
//! stable when an upstream is added or removed, but it can still move a small
//! share of keys. Clearing cookies or changing browser profiles resets the id.
//!
//! The default cookie shares a device id across the registrable domain with
//! `SameSite=Lax`. Select [`CookieDomain::HOST_ONLY`] for isolated hosts.

use std::{
  borrow::Cow,
  rc::Rc,
  time::{SystemTime, UNIX_EPOCH},
};

use hio_exec::try_wall_clock_ms;
use hio_http_base::{b64, cookie::MAX_AGE_SEC, grammar::is_token};
use hio_srv::{AttrValue, Ctx as SrvCtx, Layer, RequestHead, Response, Service};
use hix::{Ctx, Extract, Result as CoreResult, State};
use itoa::Buffer;

use crate::{CookieDomain, CookieErr, uid::Resolver};

/// Default device cookie name.
const COOKIE_NAME: &str = "i";
/// Renewal interval in seconds, rounded up to twelve days.
const RENEW_SEC: u32 = 999_999;
/// Seconds in one day, the granularity of the encoded issue day.
const SEC_PER_DAY: u64 = 86_400;
/// Byte length of a device id.
pub const DEVICE_ID_LEN: usize = 16;
/// Length of the unpadded base64url form of [`DEVICE_ID_LEN`] bytes.
const DEVICE_ID_B64_LEN: usize = b64::encoded_len(DEVICE_ID_LEN);
/// Byte length of the issue day field.
const DAY_BYTE_LEN: usize = 3;
/// Largest day the three-byte field can hold.
const DAY_MAX: u32 = 0x00FF_FFFF;
/// Length of the unpadded base64url day field.
const DAY_B64_LEN: usize = b64::encoded_len(DAY_BYTE_LEN);
/// Total length of the encoded cookie value.
const VALUE_B64_LEN: usize = DEVICE_ID_B64_LEN + DAY_B64_LEN;
/// Device id attribute a middleware writes before the router sees the request.
const ATTR_DEVICE_ID: &str = "hio.device.id";
/// Flags for generation and renewal.
const ATTR_DEVICE_FLAG: &str = "hio.device.flag";
/// A fresh cookie needs no response header.
const FLAG_LIVE: u8 = 0;
/// The request carried no usable id.
const FLAG_NEW: u8 = 1;
/// A valid id is due to be reissued.
const FLAG_RENEW: u8 = 2;

/// Device identity resolved for one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceId {
  /// Raw id bytes.
  bin: [u8; DEVICE_ID_LEN],
  /// Stored as an integer in request attributes.
  flag: u8,
}

impl DeviceId {
  /// Raw id bytes.
  #[inline]
  pub const fn bin(&self) -> &[u8; DEVICE_ID_LEN] {
    &self.bin
  }

  /// Id encoded as unpadded base64url.
  #[inline]
  pub fn as_b64(&self) -> String {
    b64::encode(&self.bin)
  }

  /// Whether a valid id must be reissued with a fresh issue time.
  #[inline]
  pub const fn is_renew(&self) -> bool {
    self.flag == FLAG_RENEW
  }

  /// Whether the request carried no usable id and one was generated.
  #[inline]
  pub const fn is_new(&self) -> bool {
    self.flag == FLAG_NEW
  }

  /// Stop at the first well-formed cookie with the configured name.
  fn from_head(head: &RequestHead, name: &str, renew_day: u64, now_day: u64) -> Self {
    head
      .header_all("cookie")
      .flat_map(|line| line.split(';'))
      .filter_map(|item| item.trim().split_once('='))
      .filter(|(key, _)| *key == name)
      .find_map(|(_, value)| Self::parse(value.trim(), renew_day, now_day))
      .unwrap_or_else(Self::generated)
  }

  fn parse(value: &str, renew_day: u64, now_day: u64) -> Option<Self> {
    // RFC 6265 permits a quoted value.
    let value = value
      .strip_prefix('"')
      .and_then(|v| v.strip_suffix('"'))
      .unwrap_or(value);
    let (id, day) = value.split_at_checked(DEVICE_ID_B64_LEN)?;
    let [a, b, c] = b64::decode_exact::<DAY_BYTE_LEN>(day)?;
    let issued = u64::from(u32::from_be_bytes([0, a, b, c]));
    let bin = b64::decode_exact(id)?;
    let flag = if needs_renew(issued, now_day, renew_day) {
      FLAG_RENEW
    } else {
      FLAG_LIVE
    };
    Some(Self { bin, flag })
  }

  /// Generates a fresh id.
  ///
  /// The bytes identify an anonymous device; they are not a secret and do not
  /// authenticate anyone, so the fast non-cryptographic generator is enough.
  fn generated() -> Self {
    Self {
      bin: fastrand::u128(..).to_le_bytes(),
      flag: FLAG_NEW,
    }
  }

  /// Appends the independently encoded id and issue day to the header.
  fn append_value(&self, out: &mut String, now_day: u64) {
    b64::encode_into(&self.bin, out);
    let day = now_day.min(u64::from(DAY_MAX)) as u32;
    b64::encode_into(&day.to_be_bytes()[1..], out);
  }
}

impl Extract for DeviceId {
  async fn from_ctx(ctx: &Ctx) -> CoreResult<Self> {
    // Without the middleware no device cookie was ever issued, so the request
    // gets a fresh identity instead of trusting a client-supplied cookie.
    let bin = match ctx.attr(ATTR_DEVICE_ID) {
      None => return Ok(Self::generated()),
      Some(AttrValue::Bin(bin)) => bin.as_slice().try_into().map_err(|_| State::Internal)?,
      Some(_) => return Err(State::Internal.into()),
    };
    let Some(AttrValue::Uint(flag)) = ctx.attr(ATTR_DEVICE_FLAG) else {
      return Err(State::Internal.into());
    };
    let flag = u8::try_from(*flag).map_err(|_| State::Internal)?;
    Ok(Self { bin, flag })
  }
}

/// Device cookie middleware.
///
/// The middleware resolves the device id once, passes it to the router through
/// request attributes and reissues the cookie when the request carried no
/// usable id or the encoded issue time passed the renewal interval.
#[derive(Debug, Clone)]
pub struct CookieI {
  /// Device cookie name.
  name: Cow<'static, str>,
  /// Domain attribute policy.
  domain: CookieDomain,
  /// Rounded once when configuring the layer.
  renew_day: u64,
  /// Lookup shared by every clone of this layer.
  pub(crate) lookup: Option<Rc<Resolver>>,
}

impl Default for CookieI {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl CookieI {
  /// Builds a shared `i` cookie with `Secure`, `HttpOnly` and `SameSite=Lax`.
  #[inline]
  pub const fn new() -> Self {
    Self {
      name: Cow::Borrowed(COOKIE_NAME),
      domain: CookieDomain::AUTO_TLD,
      renew_day: renew_day_cnt(RENEW_SEC),
      lookup: None,
    }
  }

  /// Replaces the device cookie name.
  ///
  /// # Errors
  ///
  /// Returns [`CookieErr::BadName`] when `name` is not an RFC 7230 token.
  pub fn with_name(mut self, name: impl Into<String>) -> Result<Self, CookieErr> {
    let name = name.into();
    if !is_token(name.as_bytes()) {
      return Err(CookieErr::BadName);
    }
    self.name = Cow::Owned(name);
    Ok(self)
  }

  /// Replaces the domain policy.
  #[inline]
  pub fn with_domain(mut self, domain: CookieDomain) -> Self {
    self.domain = domain;
    self
  }

  /// Replaces the renewal interval.
  ///
  /// The encoded issue day has whole-day granularity, so a sub-day interval
  /// rounds up to one day; zero renews on every request.
  #[inline]
  pub const fn with_renew_sec(mut self, sec: u32) -> Self {
    self.renew_day = renew_day_cnt(sec);
    self
  }

  /// Builds the complete field while the domain can still borrow the request.
  fn header(&self, head: &RequestHead, dev: &DeviceId, now_day: u64) -> String {
    const MAX_AGE: &str = ";Max-Age=";
    const DOMAIN: &str = ";Domain=";
    const ATTR: &str = ";Secure;Path=/;HttpOnly;SameSite=Lax";
    let domain = self.domain.of(head);
    let mut buf = Buffer::new();
    let age = buf.format(MAX_AGE_SEC);
    let mut out = String::with_capacity(
      self.name.len()
        + 1
        + VALUE_B64_LEN
        + MAX_AGE.len()
        + age.len()
        + domain.map_or(0, |name| DOMAIN.len() + name.len())
        + ATTR.len(),
    );
    out.push_str(&self.name);
    out.push('=');
    dev.append_value(&mut out, now_day);
    out.push_str(MAX_AGE);
    out.push_str(age);
    if let Some(name) = domain {
      out.push_str(DOMAIN);
      let start = out.len();
      out.push_str(name);
      out[start..].make_ascii_lowercase();
    }
    out.push_str(ATTR);
    out
  }
}

/// Service produced by [`CookieI`].
pub struct CookieISvc<Inner> {
  /// Wrapped service.
  inner: Inner,
  /// Middleware configuration.
  cfg: CookieI,
}

impl<Inner> Layer<Inner> for CookieI {
  type Service = CookieISvc<Inner>;

  #[inline]
  fn wrap(&self, inner: Inner) -> Self::Service {
    CookieISvc {
      inner,
      cfg: self.clone(),
    }
  }
}

impl<S, Inner: Service<S>> Service<S> for CookieISvc<Inner> {
  async fn call(&self, mut ctx: SrvCtx<S>) -> Response {
    let now_day = now_day();
    let dev = DeviceId::from_head(ctx.head(), &self.cfg.name, self.cfg.renew_day, now_day);
    ctx.set_attr(ATTR_DEVICE_ID, AttrValue::bin(dev.bin()));
    ctx.set_attr(ATTR_DEVICE_FLAG, AttrValue::Uint(u64::from(dev.flag)));
    ctx.set_shared(self.cfg.lookup.clone());
    let header = (dev.flag != FLAG_LIVE).then(|| self.cfg.header(ctx.head(), &dev, now_day));
    let mut resp = self.inner.call(ctx).await;
    if let Some(header) = header {
      resp = resp.set_cookie(header);
    }
    resp
  }
}

/// Allow minor clock skew, but reissue implausibly future-dated cookies.
fn needs_renew(issued: u64, now_day: u64, renew_day: u64) -> bool {
  issued > now_day.saturating_add(renew_day) || now_day.saturating_sub(issued) >= renew_day
}

/// Rounds a renewal interval in seconds up to whole days.
const fn renew_day_cnt(sec: u32) -> u64 {
  (sec as u64).div_ceil(SEC_PER_DAY)
}

/// Current Unix time in whole days, preferring the active runtime's cached wall clock.
fn now_day() -> u64 {
  match try_wall_clock_ms() {
    Ok(ms) => (ms / 1_000) / SEC_PER_DAY,
    Err(_) => SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |elapsed| elapsed.as_secs() / SEC_PER_DAY),
  }
}

#[cfg(test)]
#[path = "../tests/unit/cookie.rs"]
mod tests;
