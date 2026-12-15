[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ئاددىي خىتايچە](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ئۈچۈن كاپتشا قايتا سىناق ئىسپاتنامىسى چىقارغۇچى.

چاقىرىق كاپتشا ئەھۋالى قايتۇرغاندىن كېيىن، براۋزەر `c` تېتۇرىدىكى تەستىقلاش ئىسپاتنامىسى بىلەن قايتا سىناق قىلىدۇ. چىقارغۇچ شۇ تېتۇرنى `CaptchaToken` غا كۆچۈرۈپ چىقىرىدۇ، شۇڭا RPC يادروسى بۇ سودا مەيدانى ھەققىدە ھېچقانداق بىلىمگە ئېھتىياجلىق ئەمەس.

## ئاساسىي ئىقتىدارلار

- `c` تېتۇرنى پۇتسىز base64url شەكلىدە كۆچۈرۈپ چىقىرىدۇ؛ پۇتلۇق، باشقا خىل بەلگىلەر ۋە نۆلدىن باشقا ئاخىرقى بىتلەرنى رەت قىلىدۇ.
- تېتۇر يوق بولغاندا، چىقىرىش بىر «يوق» بەلگىسى قايتۇرىدۇ؛ تېتۇر بار بولسىمۇ، بوش ياكى تۈزۈلۈشى خاتا بولسا، `State::ArgsInvalid` قايتۇرىدۇ — بۇ ئىككى ئەھۋالنى پەرقلەشتۈرگىلى بولىدۇ.
- ئىسپاتنامە يوق بولغاندا `require` كېلىۋاتقان `State::Captcha` نى قايتۇرىدۇ؛ بۇ ئەھۋال خاتالىقى `?` ئارقىلىق ھەر قانداق سودا نەتىجىسىگە ئايلاندۇرغىلى بولىدۇ.
- `CAPTCHA_HEADER` CORS `allow_header` ۋە سىناق ماقساتىدا ئىشلىتىلىدىغان تېتۇر ئىسمىنى تەمىنلەيدۇ.

## ئىشلىتىش

تۆۋەنلىكىدىكى مىساللار `examples/captcha.rs` گە ماس كېلىدۇ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// مىسال دېسپاتچېر
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// سودا فۇنكسىيىسى: `?` ئارقىلىق ئىسپاتنامىنى ئۆتكۈزۈپ بېرىش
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

ھاسىل قىلىنغان دىسپاتچېر ئىسپاتنى `Ext<CaptchaToken>` ئارقىلىق سودا فۇنكسىيەسىگە ئۆتكۈزىدۇ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ئورنىتىلغاندا، قايتا تەلەپ باشچېسىنى رۇخسەت قىلىش ئۈچۈن `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ئىشلىتىڭ.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ۋە `require`; `Extract` نى ئەمەلىيەتلەندۈرىدۇ.
- `CAPTCHA_HEADER`: تەلەپ باشچېسى نامى.
