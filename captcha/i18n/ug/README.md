[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ئىنگلىزچە](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ئاددىيلاشتۇرۇلغان خەنزۇچە](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) نىڭ كاپتچا قايتا سىنىش ئىسپاتىنى ئايرىپ ئالغۇچىسى.

چاقىرىش كاپتچا ھالىتىنى قايتۇرغاندىن كېيىن، كۆرگەزمە كاپتچا ئىسپاتىنى `c` باشلىقىغا قويۇپ قايتا سىنايدۇ. ئايرىپ ئالغۇچى بۇ باشلىقنى `CaptchaToken` غا ئاچىدۇ، شۇڭا RPC يادروسىنىڭ بۇ سودا مەيدانىنى بىلىشى ھاجەتسىز.

## ئاساسلىق ئالاھىدىلىكلىرى

- `c` باشلىقىنى قوشۇمچە بەلگىسىز base64url بويىچە ئاچىدۇ، قوشۇمچە بەلگىلەرنى، غەلىتە بەلگىلەرنى ۋە نۆل بولمىغان ئاخىرقى بىتلارنى رەت قىلىدۇ.
- بۇ باشلىق يوق بولسا، بوش بەلگە ئايرىپ ئالىدۇ؛ باشلىق مەۋجۇت بولسىمۇ بوش ياكى خاتا بولسا `State::ArgsInvalid` نى قايتۇرىدۇ، بۇ ئىككى ئەھۋالنى پەرقلەندۈرگىلى بولىدۇ.
- `require` ئىسپات يوق بولغاندا `State::Captcha` نى قايتۇرىدۇ، بۇ خاتالىق ھالىتىنى `?` ئارقىلىق ھەر قانداق سودا نەتىجىسىگە ئايلاندۇرغىلى بولىدۇ.
- `CAPTCHA_HEADER` باشلىقنىڭ ئىسمىنى بېرىدۇ، بۇ CORS نىڭ `allow_header` ئىقتىدارى ۋە سىناق ئىشلىتىشىگە قولايلىق.

## ئىشلىتىش

تۆۋەندىكى مىسال `examples/captcha.rs` غا ماس كېلىدۇ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// كۆرسەتمە تارقىتىشچى
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// سودا فۇنكسىيەسى: `?` ئارقىلىق ئىسپاتنى ئۆتكۈزۈش
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

ھاسىل قىلىنغان تارقىتىشچى ئىسپاتنى `Ext<CaptchaToken>` شەكلىدە سودا فۇنكسىيەسىگە تاپشۇرىدۇ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` نى ئورنىتىشقا ئىشلىتىلگەندە، `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ئارقىلىق قايتا سىنىش تەلەپ باشلىقىغا يول قويۇلىدۇ.

## ئارايۈز

- `CaptchaToken`: `from_head`، `none`، `as_ref`، `is_some` ۋە `require`؛ `Extract` نى ئەمەلگە ئاشۇرىدۇ.
- `CAPTCHA_HEADER`: تەلەپ باشلىقىنىڭ ئىسمى.
