//! Device cookie scope and public suffix handling.

use hio_srv::RequestHead;
use xtld::tld;

use crate::{
  CookieErr,
  host::{cookie_host, is_domain, lowercase},
};

/// Only the validated constructor can create a fixed cookie domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookieDomain(DomainKind);

#[derive(Debug, Clone, PartialEq, Eq)]
enum DomainKind {
  AutoTld,
  Fixed(String),
  HostOnly,
}

impl CookieDomain {
  /// Share across the registrable domain of a single `X-Forwarded-Host`
  /// or, when absent, the request authority.
  pub const AUTO_TLD: Self = Self(DomainKind::AutoTld);

  /// Omit `Domain` to bind the cookie to the request host.
  pub const HOST_ONLY: Self = Self(DomainKind::HostOnly);

  /// Share across a configured domain and its subdomains.
  ///
  /// # Errors
  ///
  /// Returns [`CookieErr::BadDomain`] for an invalid domain or a public suffix.
  pub fn fixed(domain: impl Into<String>) -> Result<Self, CookieErr> {
    let mut domain = domain.into();
    domain.make_ascii_lowercase();
    registrable(&domain).ok_or(CookieErr::BadDomain)?;
    Ok(Self(DomainKind::Fixed(domain)))
  }

  pub(crate) fn of<'a>(&'a self, head: &'a RequestHead) -> Option<&'a str> {
    match &self.0 {
      DomainKind::HostOnly => None,
      DomainKind::Fixed(domain) => Some(domain),
      DomainKind::AutoTld => registrable(cookie_host(head)?),
    }
  }
}

fn registrable(host: &str) -> Option<&str> {
  if !is_domain(host) {
    return None;
  }
  let name = lowercase(host);
  if name.ends_with(".localhost") {
    return None;
  }
  let domain = tld(&name);
  // xtld returns its input for both a registrable apex and a bare suffix.
  if domain.len() == name.len() && psl::domain(name.as_bytes()).is_none() {
    return None;
  }
  host.get(host.len() - domain.len()..)
}
