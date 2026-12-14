[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ইংরেজি](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![সরলীকৃত চীনা](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-এর ক্যাপচা পুনরায় চেষ্টার প্রমাণপত্র নিষ্কাশক।

কল করে ক্যাপচা-এর অবস্থা ফেরত পাওয়ার পর, ব্রাউজার প্রমাণপত্রটি `c` হেডারে রেখে পুনরায় চেষ্টা করে। নিষ্কাশক এই হেডারটি ডিকোড করে `CaptchaToken`-এ রূপান্তর করে; RPC কর্নেলকে এই ব্যবসা-নির্দিষ্ট ফিল্ডটি চেনার দরকার নেই।

## মূল বৈশিষ্ট্য

- `c` হেডারটি প্যাডিংবিহীন base64url অনুসারে ডিকোড করে; প্যাডিং, অসঙ্গত অক্ষর ও অশূন্য শেষ বিট প্রত্যাখ্যান করে।
- হেডারটি অনুপস্থিত হলে শূন্য টোকেন নিষ্কাশ করে; হেডারটি থাকলেও শূন্য বা অবৈধ হলে `State::ArgsInvalid` ফেরত দেয়—এই দুই পরিস্থিতি আলাদা করা যায়।
- প্রমাণপত্র না থাকলে `require` `State::Captcha` ফেরত দেয়; এই ত্রুটি-অবস্থাটি `?` ব্যবহার করে যেকোনো ব্যবসা-ফলাফলে রূপান্তর করা যায়।
- `CAPTCHA_HEADER` হেডারের নাম প্রদান করে, যা CORS-এর `allow_header` এবং পরীক্ষার ক্ষেত্রে সুবিধাজনক।

## ব্যবহার

নিম্নলিখিত উদাহরণটি `examples/captcha.rs`-এর সঙ্গে সামঞ্জস্যপূর্ণ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// পরীক্ষামূলক ডিস্ট্রিবিউটর
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ব্যবসা-ফাংশন: `?` ব্যবহার করে প্রমাণপত্র পাস করুন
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

তৈরি হওয়া ডিস্ট্রিবিউটর `Ext<CaptchaToken>` ব্যবহার করে প্রমাণপত্রটি ব্যবসা-ফাংশনকে দেয়:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` মাউন্ট করার সময় `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ব্যবহার করে পুনরায় চেষ্টার অনুরোধের হেডারটি অনুমোদন করুন।

## ইন্টারফেস

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` এবং `require`; `Extract` বাস্তবায়ন করে।
- `CAPTCHA_HEADER`: অনুরোধ-হেডারের নাম।
