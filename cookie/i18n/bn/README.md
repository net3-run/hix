[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ইংরেজি](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![সরল চীনা](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-এর ডিভাইস কুকি মিডলওয়্যার ও `DeviceId` এক্সট্র্যাক্টর।

লগইন ছাড়াই ডিভাইস একটি স্থিতিশীল র‌্যান্ডম পরিচয় লাভ করতে পারে। মিডলওয়্যার রুটিংয়ের পূর্বে পরিচয়টি বিশ্লেষণ করে; জারির তারিখ নবায়ন-ব্যবধান অতিক্রম করলে পুনরায় ইস্যু করে, এবং ফলাফলটি রিকোয়েস্টের অ্যাট্রিবিউটে লেখে, যাতে এক্সট্র্যাক্টর সেটি পড়তে পারে।

## মূল বৈশিষ্ট্য

- মাত্র একটি `i` কুকি ব্যবহার করা হয়; এর মান হলো ষোলো-বাইট পরিচায়কের প্যাডিংবিহীন base64url এনকোডিং, যার পরে তিন-বাইট জারির তারিখ, কোনো বিভাজক ছাড়াই। মানটি সর্বদা ছাব্বিশটি অক্ষরের; নবায়নের সময় পরিচায়কের প্রিফিক্স অপরিবর্তিত থাকে, যার ভিত্তিতে এজ প্রক্সি একটি ডিভাইসকে একই ব্যাকএন্ডে স্থির করে।
- পরিচায়ক অনুপস্থিত বা অবৈধ হলে র‌্যান্ডম বাইট দিয়ে প্রতিস্থাপন করা হয়। জারির তারিখ অনুপস্থিত বা বিকৃত হলে পরিচায়ক অপরিবর্তিত রাখা হয় এবং কেবল পুনরায় ইস্যুর প্রক্রিয়া চালু হয়; শেষভাগ বিকৃত হলেও পরিচয় হারায় না।
- কুকির মেয়াদ চারশো দিন; এতে `HttpOnly`, `Secure`, `Path=/` ও `Partitioned` রয়েছে। নবায়ন-ব্যবধানের মধ্যে পুনঃব্যবহার করলে রেসপন্স হেডার লেখা হয় না।
- ডোমেইন নীতি স্বয়ংক্রিয় মূল-ডোমেইন, যাচাইকৃত স্থির ডোমেইন ও শুধুমাত্র হোস্ট সমর্থন করে।
- `DeviceId` `hio_api_core::Extract` ইমপ্লিমেন্ট করে এবং `Ctx::attr`-এর মাধ্যমে পরিচায়ক ও ফ্ল্যাগ পড়ে; মিডলওয়্যার মাউন্ট না থাকলে নতুন পরিচয় তৈরি করে এবং ক্লায়েন্ট কুকিকে বিশ্বাস করে না।

## ব্যবহার

নিম্নলিখিত উদাহরণটি `examples/cookie.rs`-এর সঙ্গে সঙ্গতিপূর্ণ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ডিস্ট্রিবিউটরের প্রদর্শনী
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

তৈরি করা ডিস্ট্রিবিউটর `Ext<DeviceId>`-এর মাধ্যমে মানটি বিজনেস ফাংশনে হস্তান্তর করে; `Ext` এক্সট্র্যাক্টরে ডিরেফারেন্স করে:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ইন্টারফেস

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ও `with_tld_level`; `hio_srv::Layer` ইমপ্লিমেন্ট করে।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ও `fixed`; নাম অবৈধ হলে `CookieErr::BadDomain` ফেরত দেয়।
- `CookieErr`: নাম বা ডোমেইন অবৈধ, অথবা স্বয়ংক্রিয় মূল-ডোমেইনের লেবেলের সংখ্যা ২-এর কম।
- `DeviceId`: `bin`, `as_b64`, `is_new` ও `is_renew`; `Extract` ইমপ্লিমেন্ট করে।
- `DEVICE_ID_LEN`: মূল পরিচায়কের বাইট দৈর্ঘ্য।
