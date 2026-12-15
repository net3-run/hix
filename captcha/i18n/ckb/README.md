[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

دەرهێنەری بڕوانامەی دووبارە هەوڵدانەوەی کاپچا بۆ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

پاش ئەوەی بانگێک دۆخی کاپچا دەگەڕێنێتەوە، وێبگەڕەکە بە بڕوانامەی پشتڕاستکردنەوە لە سەردێڕی `c` دووبارە هەوڵ دەداتەوە. دەرهێنەرەکە ئەو سەردێرە دیکۆد دەکات بۆ `CaptchaToken`، بۆیە پێویست نییە ناوکی RPC ئاگای لەم بوارە بازرگانییە هەبێت.

## تایبەتمەندییە سەرەکییەکان

- سەردێڕی `c` وەک base64urlی بێ پادینگ دیکۆد دەکات و پادینگ، کاراکتەرە دەرەکییەکان و بیتە کۆتایییە ناسفرەکان ڕەت دەکاتەوە.
- کاتێک سەردێرەکە بوونی نییە، لە دەرهێناندا نیشانەی هیچ وەردەگیرێت؛ کاتێک سەردێرەکە هەیە بەڵام بەتاڵ یان شێوازی هەڵەی هەیە، `State::ArgsInvalid` دەگەڕێنێتەوە — دەتوانرێت ئەم دوو حاڵەتە لە یەکتر جیا بکرێنەوە.
- کاتێک هیچ بڕوانامەیەک بوونی نییە، `require` دەیگەڕێنێتەوە `State::Captcha`؛ ئەم هەڵەی دۆخە دەتوانرێت بە `?` بگۆڕدرێت بۆ هەر ئەنجامێکی بازرگانی.
- `CAPTCHA_HEADER` ناوی سەردێرەکە دابین دەکات بۆ بەکارهێنان لەگەڵ `allow_header`ی CORS و لە تاقیکردنەوەکانیشدا.

## بەکارهێنان

نموونەکانی خوارەوە هاوتای `examples/captcha.rs`ن.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// دابەشکەری نمایشی
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// فەنکشنی بازرگانی: بڕوانامەکە بە `?` بگوازە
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

دابەشکەری دروستکراو بڕوانامەکە لە ڕێگەی `Ext<CaptchaToken>`ەوە دەگەیەنێتە فەنکشنی بازرگانی:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

کاتێک `hio_srv_mw::Cors` دایک دەکەیت، `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` بەکاربهێنە بۆ ڕێگەدان بە هێدری داواکاری دووبارەکردنەوە.

## API

- `CaptchaToken`: `from_head`، `none`، `as_ref`، `is_some`، و `require`؛ `Extract` جێبەجێ دەکات.
- `CAPTCHA_HEADER`: ناوی هێدری داواکارییەکە.
