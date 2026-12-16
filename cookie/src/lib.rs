//! Device cookie middleware and the `DeviceId` and `Uid` extractors for `hix`.

mod cookie;
mod domain;
mod error;
mod host;
mod uid;

pub use self::{
  cookie::{CookieI, DEVICE_ID_LEN, DeviceId},
  domain::CookieDomain,
  error::CookieErr,
};

/// User id returned by the lookup installed with [`CookieI::uid`].
///
/// Bind `Uid(uid): Uid` to receive the numeric id directly in a handler.
/// A `Uid` dereferences to `u64` and converts to it with `u64::from(uid)`.
/// Guests receive [`hix::State::NeedSignin`] unless the binding is named
/// `uid_or_0`, in which case they receive zero. A missing lookup always
/// yields [`hix::State::Internal`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Uid(pub u64);
