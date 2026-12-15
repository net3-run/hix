//! Request host parsing and device cookie scope.

use core::net::{Ipv4Addr, Ipv6Addr};
use std::borrow::Cow;

use hio_http_base::grammar::split_port;
use hio_srv::RequestHead;

use crate::CookieErr;

/// Domain attribute policy of the device cookie.
///
/// A fixed domain is only reachable through [`CookieDomain::fixed`], so the
/// stored name is already valid and lower case when the cookie is emitted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookieDomain(DomainKind);

/// Private shape of [`CookieDomain`].
#[derive(Debug, Clone, PartialEq, Eq)]
enum DomainKind {
  /// Take the last [`crate::CookieI::with_tld_level`] labels of the request `Host`.
  ///
  /// This is a label count, not a public-suffix lookup; raise the level for a
  /// domain such as `example.co.uk`.
  AutoTld,
  /// Always send this domain.
  Fixed(String),
  /// Omit `Domain`, so the cookie binds to the request host only.
  HostOnly,
}

impl CookieDomain {
  /// Take the last [`crate::CookieI::with_tld_level`] labels of the request `Host`.
  pub const AUTO_TLD: Self = Self(DomainKind::AutoTld);

  /// Omit `Domain`, so the cookie binds to the request host only.
  pub const HOST_ONLY: Self = Self(DomainKind::HostOnly);

  /// Builds a validated fixed domain.
  ///
  /// The domain is stored in lower case; host names compare case-insensitively.
  ///
  /// # Errors
  ///
  /// Returns [`CookieErr::BadDomain`] when `domain` is not a valid host name.
  pub fn fixed(domain: impl Into<String>) -> Result<Self, CookieErr> {
    let mut domain = domain.into();
    if is_domain(&domain) {
      domain.make_ascii_lowercase();
      Ok(Self(DomainKind::Fixed(domain)))
    } else {
      Err(CookieErr::BadDomain)
    }
  }

  /// The cookie domain can cover several distinct user lookup hosts.
  pub(crate) fn of<'a>(&'a self, head: &'a RequestHead, level: usize) -> Option<&'a str> {
    match &self.0 {
      DomainKind::HostOnly => None,
      DomainKind::Fixed(domain) => Some(domain),
      DomainKind::AutoTld => {
        let Host::Name(host) = host_of(head)? else {
          return None;
        };
        if is_localhost(host) {
          return None;
        }
        // A validated level is at least two. Stop after the requested suffix.
        let mut dot = host.rmatch_indices('.');
        dot.nth(level - 2)?;
        Some(dot.next().map_or(host, |(at, _)| &host[at + 1..]))
      }
    }
  }
}

impl Default for CookieDomain {
  #[inline]
  fn default() -> Self {
    Self::AUTO_TLD
  }
}

enum Host<'a> {
  Name(&'a str),
  V4(&'a str),
  V6(Ipv6Addr),
}

/// Use only the authority validated by the HTTP server, never proxy hints.
fn host_of(head: &RequestHead) -> Option<Host<'_>> {
  let (host, _) = split_port(head.authority()?).ok()?;
  if let Some(addr) = host.strip_prefix('[') {
    return Some(Host::V6(addr.strip_suffix(']')?.parse().ok()?));
  }
  let host = host.strip_suffix('.').unwrap_or(host);
  if is_domain(host) {
    Some(Host::Name(host))
  } else {
    host.parse::<Ipv4Addr>().ok().map(|_| Host::V4(host))
  }
}

/// Keep all labels, borrowing the common lowercase form.
pub(crate) fn request_host(head: &RequestHead) -> Option<Cow<'_, str>> {
  Some(match host_of(head)? {
    Host::Name(name) if name.bytes().any(|b| b.is_ascii_uppercase()) => {
      Cow::Owned(name.to_ascii_lowercase())
    }
    Host::Name(name) | Host::V4(name) => Cow::Borrowed(name),
    Host::V6(addr) => Cow::Owned(addr.to_string()),
  })
}

/// Whether `text` is a valid RFC host name usable as a cookie domain.
fn is_domain(text: &str) -> bool {
  if text.is_empty() || text.len() > 253 || text.starts_with('.') || text.ends_with('.') {
    return false;
  }
  let mut last = "";
  for label in text.split('.') {
    if label.is_empty()
      || label.len() > 63
      || label.starts_with('-')
      || label.ends_with('-')
      || !label
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
      return false;
    }
    last = label;
  }
  // An all-digit last label is an address, not a top-level domain.
  !last.bytes().all(|b| b.is_ascii_digit())
}

/// Whether `host` is `localhost` or a `.localhost` subdomain.
fn is_localhost(host: &str) -> bool {
  const LOCALHOST: &str = "localhost";
  host.eq_ignore_ascii_case(LOCALHOST)
    || host
      .len()
      .checked_sub(LOCALHOST.len() + 1)
      .and_then(|idx| host.get(idx..))
      .is_some_and(|tail| tail.eq_ignore_ascii_case(".localhost"))
}
