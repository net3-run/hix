//! Request authority selection and validation.

use core::net::{Ipv4Addr, Ipv6Addr};
use std::borrow::Cow;

use hio_http_base::grammar::split_port;
use hio_srv::RequestHead;

fn host(authority: &str) -> Option<&str> {
  let (name, _) = split_port(authority).ok()?;
  Some(name.strip_suffix('.').unwrap_or(name))
}

/// The edge proxy must overwrite this field with a single external authority.
pub(crate) fn cookie_host(head: &RequestHead) -> Option<&str> {
  let mut forwarded = head.header_all("x-forwarded-host");
  let authority = match forwarded.next() {
    Some(value) if forwarded.next().is_none() => value,
    Some(_) => return None,
    None => head.authority()?,
  };
  host(authority)
}

/// Never let a forwarding header select the user lookup host.
pub(crate) fn request_host(head: &RequestHead) -> Option<Cow<'_, str>> {
  let name = host(head.authority()?)?;
  if let Some(addr) = name.strip_prefix('[') {
    let ip = addr.strip_suffix(']')?.parse::<Ipv6Addr>().ok()?;
    return Some(Cow::Owned(ip.to_string()));
  }
  if is_domain(name) {
    Some(lowercase(name))
  } else {
    name.parse::<Ipv4Addr>().ok().map(|_| Cow::Borrowed(name))
  }
}

pub(crate) fn lowercase(name: &str) -> Cow<'_, str> {
  if name.bytes().any(|b| b.is_ascii_uppercase()) {
    Cow::Owned(name.to_ascii_lowercase())
  } else {
    Cow::Borrowed(name)
  }
}

/// Reject empty labels, invalid DNS characters and numeric final labels.
pub(crate) fn is_domain(name: &str) -> bool {
  if name.len() > 253 {
    return false;
  }
  let mut last = "";
  for label in name.split('.') {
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
  !last.bytes().all(|b| b.is_ascii_digit())
}
