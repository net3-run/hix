[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ইংরেজি](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![সরলীকৃত চীনা](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-এর জন্য ডিভাইস কুকি মিডলওয়্যার এবং `DeviceId` এক্সট্র্যাক্টর।

লগইন না করেও একটি ডিভাইস স্থিতিশীল যাদৃচ্ছিক পরিচয় লাভ করে। মিডলওয়্যার রুটিংয়ের আগে পরিচয়টি নির্ধারণ করে, জারি তারিখ নবায়নের সময়সীমা অতিক্রম করলে পুনরায় জারি করে এবং এক্সট্র্যাক্টর পড়ার জন্য ফলাফলটি অনুরোধের বৈশিষ্ট্যে লেখে।

## মূল বৈশিষ্ট্যসমূহ

- একটি একক `i` কুকি ব্যবহৃত হয়, যার মান 16-বাইট পরিচয়কারীর অনপ্যাডেড base64url এনকোডিং এবং 3-বাইট জারি তারিখের সমন্বয়ে গঠিত, কোনো বিচ্ছিন্নক ছাড়া। মানটি সর্বদা 26 অক্ষরের হয়; নবায়নের সময় পরিচয়কারীর প্রিফিক্স অপরিবর্তিত থাকে, যা এজ প্রক্সিগুলোকে একটি ডিভাইসকে একই ব্যাকএন্ডে স্থির রাখতে দেয়।
- অনুপস্থিত বা অসম্মত পরিচয়কারীকে যাদৃচ্ছিক বাইট দ্বারা প্রতিস্থাপন করা হয়। অনুপস্থিত বা ক্ষতিগ্রস্ত জারি তারিখ পরিচয়কারীকে সংরক্ষণ করে এবং কেবল পুনরায় জারি করে; শেষাংশে ক্ষতি পরিচয় হারায় না।
- কুকিটির 400 দিনের বৈধতা রয়েছে, যার সাথে `HttpOnly`, `Secure`, `Path=/` এবং `Partitioned` বৈশিষ্ট্য রয়েছে। নবায়নের সময়সীমার মধ্যে এটি পুনরায় ব্যবহৃত হয়, প্রতিক্রিয়া হেডার লেখা হয় না।
- ডোমেন নীতি স্বয়ংক্রিয় eTLD+1, যাচাইকৃত স্থির ডোমেন এবং host-only সমর্থন করে।
- `DeviceId` `hio_api_core::Extract` বাস্তবায়ন করে, `Ctx::attr` এর মাধ্যমে পরিচয়কারী ও ফ্ল্যাগ পড়ে; মিডলওয়্যার মাউন্ট না থাকলে একটি নতুন পরিচয় তৈরি করা হয় এবং ক্লায়েন্ট-প্রদত্ত কুকি বিশ্বাসযোগ্য নয়।

## ব্যবহার

নিম্নলিখিত উদাহরণটি `examples/cookie.rs`-এর সাথে সম্পর্কিত।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ডেমো ডিসপ্যাচার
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

জেনারেট করা ডিসপ্যাচার `Ext<DeviceId>`-এর মাধ্যমে মানটি ব্যবসায়িক ফাংশনে পাঠায়; `Ext` এক্সট্র্যাক্টরে ডিরেফারেন্স করে:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, এবং `with_tld_level`; `hio_srv::Layer` বাস্তবায়ন করে।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, এবং `fixed`; নাম অবৈধ হলে `CookieErr::BadDomain` ফেরত দেয়।
- `CookieErr`: নাম বা ডোমেইন অবৈধ হলে, অথবা স্বয়ংক্রিয় eTLD+1-এর লেবেল ২-এর কম হলে উত্থাপিত হয়।
- `DeviceId`: `bin`, `as_b64`, `is_new`, এবং `is_renew`; `Extract` বাস্তবায়ন করে।
- `DEVICE_ID_LEN`: মূল আইডেন্টিফায়ারের বাইট দৈর্ঘ্য।
