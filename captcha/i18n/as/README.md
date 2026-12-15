[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ৰ বাবে কেপচা পুনৰ-প্ৰয়াস প্ৰমাণপত্ৰ নিষ্কাশক।

এটা কলে কেপচাৰ অৱস্থা ঘূৰাই দিয়াৰ পিছত, ব্ৰাউজাৰে `c` হেডাৰত থকা পৰীক্ষামূলক প্ৰমাণপত্ৰৰ সৈতে পুনৰ প্ৰয়াস কৰে। নিষ্কাশকটোৱে সেই হেডাৰটো ডিকোড কৰি এটা `CaptchaToken`-লৈ ৰূপান্তৰ কৰে, যাৰ ফলত RPC কাৰ্নেলে এই ব্যৱসায়িক ক্ষেত্ৰটোৰ বিষয়ে জানিবলগীয়া নহয়।

## মূল বৈশিষ্ট্যসমূহ

- `c` হেডাৰটো পেডিংবিহীন base64url হিচাপে ডিকোড কৰে আৰু পেডিং, অচিনাক্ত অক্ষৰ, তথা শূন্য-নহওয়া অন্তিম বিটসমূহ প্ৰত্যাখ্যান কৰে।
- হেডাৰটো অনুপস্থিত থাকিলে নিষ্কাশনে এটা none মাৰ্কাৰ প্ৰদান কৰে; হেডাৰটো উপস্থিত থাকিও খালী বা বিকৃত হ'লে ই `State::ArgsInvalid` ঘূৰাই দিয়ে — এই দুয়োটা ক্ষেত্ৰ পৃথক কৰিব পাৰি।
- `require`-এ কোনো প্ৰমাণপত্ৰ উপস্থিত নথকাকৈ `State::Captcha` ঘূৰাই দিয়ে; এই অৱস্থা-ত্ৰুটি `?`-ৰ জৰিয়তে যিকোনো ব্যৱসায়িক ফললৈ ৰূপান্তৰ কৰিব পাৰি।
- `CAPTCHA_HEADER`-এ CORS `allow_header` আৰু পৰীক্ষাসমূহত ব্যৱহাৰৰ বাবে হেডাৰৰ নাম প্ৰদান কৰে।

## ব্যৱহাৰ

তলৰ উদাহৰণসমূহ `examples/captcha.rs`-ৰ সৈতে সামঞ্জস্যপূৰ্ণ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// প্ৰদৰ্শনী ডিছপেচাৰ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ব্যৱসায়িক ফাংচন: `?`-ৰ জৰিয়তে প্ৰমাণপত্ৰটো পাৰ কৰি দিয়া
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

উৎপন্ন ডিছপেচাৰটোৱে `Ext<CaptchaToken>`-ৰ জৰিয়তে সনদটো ব্যৱসায়িক ফাংচনলৈ প্ৰেৰণ কৰে:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` মাউণ্ট কৰাৰ সময়ত, পুনৰ প্ৰেৰণৰ অনুৰোধৰ হেডাৰ অনুমোদন কৰিবলৈ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ব্যৱহাৰ কৰক।

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, আৰু `require`; `Extract` বাস্তৱায়িত কৰে।
- `CAPTCHA_HEADER`: অনুৰোধ হেডাৰৰ নাম।
