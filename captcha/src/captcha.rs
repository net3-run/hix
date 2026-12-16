//! Binary CAPTCHA answer attached to a single RPC call.

use core::result::Result as CoreResult;
use std::rc::Rc;

use hix::{CallExtra, Ctx, ExtraKind, Extract, Result, State, StatusErr};

/// Raw, unverified answer bytes from the RPC body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptchaToken(Option<Rc<CallExtra>>);

impl CaptchaToken {
  /// Borrows the answer, if present.
  #[inline]
  pub fn as_ref(&self) -> Option<&[u8]> {
    self.0.as_ref().map(|extra| extra.data.as_slice())
  }

  /// Requires an answer without verifying its contents.
  ///
  /// # Errors
  ///
  /// Returns [`State::Captcha`] when no answer was submitted.
  pub fn require(&self) -> CoreResult<&[u8], StatusErr> {
    self.as_ref().ok_or_else(|| State::Captcha.into())
  }
}

impl Extract for CaptchaToken {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    Ok(Self(ctx.extra(ExtraKind::CaptchaAnswer).cloned()))
  }
}
