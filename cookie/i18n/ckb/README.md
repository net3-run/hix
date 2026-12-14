[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ئینگلیزی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![چینی سادەکراو](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

میدڵوێری کوکیی ئامێر و دەرهێنەری `DeviceId`ـی [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)ـە.

ئامێر دەتوانێت بەبێ چوونەژوورەوە ناسنامەیەکی هەڕەمەکی و جێگیر بەدەست بهێنێت. میدڵوێرەکە پێش ڕەوانکردن بۆ ڕێڕەوە ناسنامەکە شیکاری دەکات، کاتێک ڕۆژی دەرکردن لە ماوەی نوێکردنەوە تێدەپەڕێت دووبارە دەنێرێتەوە، و ئەنجامەکە دەنووسێتە تایبەتمەندییەکانی داواکارییەکە بۆ ئەوەی دەرهێنەرەکە بیخوێنێتەوە.

## تایبەتمەندییە سەرەکییەکان

- تەنها یەک کوکیی `i` بەکاردەهێنرێت؛ بەهاکە کۆدکراوی base64urlـی بێ پڕکردنەوەیە بۆ ناسنامەیەکی شانزە بایتی، کە سێ بایتی ڕۆژی دەرکردن لێی دێتەوە، جیاکەرەوەیەک نییە. بەهاکە هەمیشە بیست و شەش کاراکتەرە، پێشەکیی ناسنامە لە کاتی نوێکردنەوەدا هەمان دەمێنێتەوە، پرۆکسییە کەنارەییەکان بەپێی ئەمە ئامێرێک بە هەمان لایەنی دواوە پەیوەست دەکەن.
- کاتێک ناسنامە نەبوو یان نادروست بوو، بە بایتی هەڕەمەکی جێگیر دەکرێت. کاتێک ڕۆژی دەرکردن نەبوو یان زیانی پێگەیشتبوو، ناسنامەکە دەمێنرێتەوە و تەنها دووبارەناردنەوە هەڵدەگیرسێت؛ زیانپێگەیشتنی کۆتایی ناسنامە لەدەست نادات.
- ماوەی کاریگەریی کوکییەکە چوار سەد ڕۆژە، لەگەڵ `HttpOnly`، `Secure`، `Path=/` و `Partitioned`. لە ماوەی نوێکردنەوەدا دووبارە بەکارهێنان سەرەڕەوی وەڵام نووسینەوە ناوێت.
- سیاسەتی ناوی دامەین پشتگیری لە ناوی دامەینی سەرەکیی خۆکار، ناوی دامەینی جێگیری پشتڕاستکراو و تەنها میوان دەکات.
- `DeviceId` جێبەجێکەری `hio_api_core::Extract`ـە، لە ڕێگەی `Ctx::attr`ـەوە ناسنامە و ئاماژەکان دەخوێنێتەوە؛ کاتێک میدڵوێرەکە نەبەستراوە، ناسنامەیەکی نوێ دروست دەکات و بە کوکیی لایەنی کڕیار متمانە ناکات.

## بەکارهێنان

نموونەی خوارەوە هاوتای `examples/cookie.rs`ـە.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// دابەشکەری پیشاندان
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

دابەشکەرە دروستکراوەکە بە `Ext<DeviceId>` بەهاکە دەداتە فانکشنی کار؛ `Ext` خۆی دەکەوێتە دەرهێنەرەکە:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ڕووکارەکان

- `CookieI`: `new`، `with_name`، `with_domain`، `with_fixed_domain`، `with_renew_sec` و `with_tld_level`؛ جێبەجێکەری `hio_srv::Layer`ـە.
- `CookieDomain`: `AUTO_TLD`، `HOST_ONLY` و `fixed`؛ کاتێک ناو نادروست بێت، `CookieErr::BadDomain` دەگەڕێنێتەوە.
- `CookieErr`: ناو یان ناوی دامەین نادروستە، یان ژمارەی تگەکانی ناوی دامەینی سەرەکیی خۆکار کەمترە لە 2.
- `DeviceId`: `bin`، `as_b64`، `is_new` و `is_renew`؛ جێبەجێکەری `Extract`ـە.
- `DEVICE_ID_LEN`: درێژیی بایتی ناسنامەی ڕەسەن.
