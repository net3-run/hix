[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ئینگلیزی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![چینی سادە](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

وەرگیرەری هەڵبژاردنی دووبارەهەوڵی کۆدی پشکنین بۆ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

دوای ئەوەی بانگکردنەکە دۆخی کۆدی پشکنین دەگەڕێنێتەوە، پەڕەگەڕ هەڵبژاردنی پشتڕاستکردنەوە دەخاتە سەر سەری `c` بۆ دووبارەهەوڵ. وەرگیرەرەکە ئەو سەرە دەکۆدبکاتەوە بۆ `CaptchaToken`، و ناوکی RPC پێویست ناکات ئەم بوارە بازرگانییە بناسێت.

## تایبەتمەندییە سەرەکییەکان

- سەری `c` بە base64url بێ پڕکردنەوە دەکۆدبکاتەوە و پڕکردنەوە، کاراکتەری جیاواز و بیتە کۆتاییە ناسفرەکان ڕەت دەکاتەوە.
- کاتێک ئەم سەرە لەبەردەست نەبێت، وەرگیرەر نیشانەیەکی بەتاڵ دەگەڕێنێتەوە؛ کاتێک سەرەکە هەبێت بەڵام بەتاڵ یان نادروست بێت، `State::ArgsInvalid` دەگەڕێنێتەوە، و هەردوو دۆخەکە دەتوانرێت لێک جیا بکرێنەوە.
- `require` کاتێک هەڵبژاردن لەبەردەست نەبێت `State::Captcha` دەگەڕێنێتەوە؛ ئەم هەڵەیە دەتوانرێت بە `?` بگوازرێتەوە بۆ هەر ئەنجامێکی بازرگانی.
- `CAPTCHA_HEADER` ناوی سەرەکە دەدات، کە بۆ `allow_header`ی CORS و تاقیکردنەوە بەسوودە.

## بەکارهێنان

نموونەکانی خوارەوە هاوتای `examples/captcha.rs`ن.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// دابەشکەری پیشاندان
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// فانکشنی بازرگانی: بە `?` هەڵبژاردنەکە ڕاستەوخۆ بگوازەوە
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

دابەشکەرەکەی دروستکراو هەڵبژاردنەکە بە `Ext<CaptchaToken>` دەداتە فانکشنی بازرگانی:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

کاتێک `hio_srv_mw::Cors` دادەنێیت، `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` بەکاربهێنە بۆ ڕێگەدان بە سەری داواکارییە دووبارەهەوڵدراوەکان.

## ڕووکار

- `CaptchaToken`: `from_head`، `none`، `as_ref`، `is_some` و `require`؛ جێبەجێکردنی `Extract`.
- `CAPTCHA_HEADER`: ناوی سەری داواکاری.
