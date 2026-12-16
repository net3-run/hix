//! Device cookie configuration errors.

use hio_http_base::cookie::ERR_NAME;
use thiserror::Error;

/// Invalid cookie configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CookieErr {
  /// The domain is invalid or lacks a registrable part.
  #[error("invalid cookie domain")]
  BadDomain,
  /// A cookie name is not an RFC 9110 token.
  #[error("{}", ERR_NAME)]
  BadName,
}
