[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ইংৰাজী](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![সৰলীকৃত চীনা](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ৰ কেপচা পুনৰ প্ৰয়াসৰ প্ৰমাণপত্ৰ নিষ্কাশক।

কলে কেপচাৰ অৱস্থা ঘূৰাই দিয়াৰ পিছত, ব্ৰাউজাৰে প্ৰমাণপত্ৰটো `c` হেডাৰত ৰাখি পুনৰ প্ৰয়াস কৰে। নিষ্কাশকে সেই হেডাৰটো ডিক'ড কৰি `CaptchaToken`-লৈ ৰূপান্তৰ কৰে; RPC কাৰ্নেলে এই ব্যৱসায়িক ফিল্ডটো চিনি পোৱাৰ প্ৰয়োজন নাই।

## মূল বৈশিষ্ট্যসমূহ

- `c` হেডাৰটো পেডিংবিহীন base64url অনুসৰি ডিক'ড কৰে; পেডিং, অস্বাভাৱিক অক্ষৰ আৰু শূন্য নহোৱা অন্তিম বিটসমূহ প্ৰত্যাখ্যান কৰে।
- এই হেডাৰটো অনুপস্থিত থাকিলে খালী টোকেন নিষ্কাশ কৰে; হেডাৰটো থাকিলেও যদি খালী বা অবৈধ হয়, তেন্তে `State::ArgsInvalid` ঘূৰাই দিয়ে—এই দুয়োটা ক্ষেত্ৰ পৃথক কৰিব পাৰি।
- প্ৰমাণপত্ৰ নথকা অৱস্থাত `require`-এ `State::Captcha` ঘূৰাই দিয়ে; এই অৱস্থাৰ ত্ৰুটি `?` ব্যৱহাৰ কৰি যিকোনো ব্যৱসায়িক ফলাফললৈ ৰূপান্তৰ কৰিব পাৰি।
- `CAPTCHA_HEADER`-এ হেডাৰৰ নাম প্ৰদান কৰে, যিয়ে CORS-ৰ `allow_header` আৰু পৰীক্ষাৰ বাবে সুবিধাজনক।

## ব্যৱহাৰ

তলৰ উদাহৰণটো `examples/captcha.rs`-ৰ সৈতে মিলে।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// প্ৰদৰ্শনমূলক ডিষ্ট্ৰিবিউটৰ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ব্যৱসায়িক ফাংচন: `?` ব্যৱহাৰ কৰি প্ৰমাণপত্ৰ প্ৰত্যক্ষভাৱে পাৰ কৰে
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

উৎপন্ন ডিষ্ট্ৰিবিউটৰে `Ext<CaptchaToken>`-ৰ জৰিয়তে প্ৰমাণপত্ৰটো ব্যৱসায়িক ফাংচনলৈ প্ৰেৰণ কৰে:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` মাউণ্ট কৰাৰ সময়ত `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ব্যৱহাৰ কৰি পুনৰ প্ৰয়াসৰ অনুৰোধৰ হেডাৰটো অনুমোদন কৰক।

## ইণ্টাৰফেচ

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` আৰু `require`; `Extract` বাস্তৱায়ন কৰে।
- `CAPTCHA_HEADER`: অনুৰোধ হেডাৰৰ নাম।
