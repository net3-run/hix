[![crates.io](https://img.shields.io/crates/v/hix_captcha.svg)](https://crates.io/crates/hix_captcha) [![docs.rs](https://img.shields.io/docsrs/hix_captcha)](https://docs.rs/crate/hix_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hix/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hix/blob/main/captcha/i18n/zh/README.md)

# hix_captcha

The captcha answer is placed together with the original call in the binary request body of [hix](https://crates.io/crates/hix). Click verification requires mounting `CaptchaLayer`, which provides `POST /captcha` to issue challenges and `Ext<Captcha>` for answer validation.

## Integration

```rust
use hix::{Ext, Result};
use hix_captcha::Captcha;

pub async fn clear(_captcha: Ext<Captcha>) -> Result<()> {
  Ok(())
}
```

The frontend submits the answer bytes via `submit(answer)`. At runtime, an `ExtraKind::CaptchaAnswer` extension is automatically written to `extra_li` with a fixed ID of `1`. The same request may carry extensions of other types.

- For regular requests, the extension list is empty by default. When verification is required, the client retries only the original single call. No cross-origin request headers need to be added for the captcha.
- If the challenge is unanswered, the answer cannot be decoded, the answer is incorrect, or it has expired, `Ext<Captcha>` returns `State::Captcha` and a new challenge. A correct answer can be used only once.
- If a type is duplicated, the type is zero, the captcha answer is empty, or multiple calls share the same answer, the server returns `State::ArgsInvalid`.
- Use `Ext<CaptchaToken>` when you need to perform verification yourself. Use `as_ref()` to obtain optional bytes, or use `require()?` to return `State::Captcha` when missing. Obtaining the bytes does not mean verification has passed.

For full integration, see [demo](../../demo/README.md); for a custom extractor example, see [captcha.rs](../../examples/captcha.rs).
