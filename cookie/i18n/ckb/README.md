[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

میدلوەیری کوکیی ئامێر و هەڵوەستەری `DeviceId` بۆ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

ئامێرێک تەنانەت بەبێ چوونەژوورەوەش ناسنامەیەکی هەڕەمەکیی جێگیر بەدەست دەهێنێت. میدلوەیرەکە پێش ڕێکخستنی ڕێڕەو ناسنامەکە دیاری دەکات، کاتێک بەرواری دەرکردن لە ماوەی نوێکردنەوە تێدەپەڕێت دووبارە دەیەنێتەوە و ئەنجامەکە دەنووسێتە ناو تایبەتمەندییەکانی داواکارییەکە بۆ ئەوەی هەڵوەستەرەکە بیخوێنێتەوە.

## تایبەتمەندییە سەرەکییەکان

- تەنها یەک کوکی `i` بەکاردێت، کە بەهایەکەی بریتییە لە کۆدکردنی base64urlـی بێ‌پاداشتی ناسنامەیەکی 16-بایتی، پاشان بەرواری دەرکردنی 3-بایتی، بێ هیچ جیاکەرەوەیەک. بەهاکە هەمیشە 26 کاراکتەرە؛ پێشگرەی ناسنامە لە کاتی نوێکردنەوەدا ناگۆڕدرێت، کە ڕێگە بە پرۆکسییە کەناراوەکان دەدات ئامێرێک بە هەمان بێکئێند پەیوەست بکەن.
- ناسنامەیەکی ون یان نادروست بە بایتی هەڕەمەکی جێگرتنەوە دەکرێتەوە. بەرواری دەرکردنی ون یان خراپکراو ناسنامەکە دەپارێزێت و تەنها دەستپێشخەری نوێکردنەوە دەکات؛ خراپبوون لە کۆتایی بەهاکە ناسنامەکە لەدەست نادات.
- کوکییەکە ماوەی دروستبوونی 400 ڕۆژە و تایبەتمەندییەکانی `HttpOnly`، `Secure`، `Path=/` و `Partitioned`ـی هەیە. لە ماوەی نوێکردنەوەدا، بەبێ نووسینی سەردێڕی وەڵام دووبارە بەکاردێت.
- سیاسەتی دامەین پشتگیری لە eTLD+1ـی خۆکار، دامەینێکی جێگیری پشتڕاستکراو و تەنها میواندار دەکات.
- `DeviceId` تایبەتمەندیی `hio_api_core::Extract` جێبەجێ دەکات و ناسنامە و ئاڵامەکان لە ڕێگەی `Ctx::attr`ـەوە دەخوێنێتەوە؛ کاتێک میدلوەیرەکە دانەنراوە، ناسنامەیەکی نوێ دروست دەکرێت و کوکییە دابینکراوەکانی کڕیار متمانەپێکراو نین.

## بەکارهێنان

نموونەی خوارەوە هاوتای `examples/cookie.rs`ـە.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ڕێکخەری نمایشی
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

دیسپاتچەری دروستکراو بەهۆی `Ext<DeviceId>`ـەوە بەهاکە دەگوازێتەوە بۆ فەنکشنی کاروبارەکە؛ `Ext` بە دیرێفەرەنسکردن دەگاتە ئێکستراکتەرەکە:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, و `with_tld_level`؛ `hio_srv::Layer` جێبەجێ دەکات.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, و `fixed`؛ کاتێک ناوەکە نادروست بێت، `CookieErr::BadDomain` دەگەڕێنێتەوە.
- `CookieErr`: کاتێک ناوەکە یان دۆمەینەکە نادروست بێت، یان eTLD+1ی خۆکار کەمتر لە 2 لێیبڵ هەبێت، هەڵدەگیرسێت.
- `DeviceId`: `bin`, `as_b64`, `is_new`, و `is_renew`؛ `Extract` جێبەجێ دەکات.
- `DEVICE_ID_LEN`: درێژیی بایتی ناسێنەری خاوەکە.
