[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ইংৰাজী](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![সৰল চীনা](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ৰ ডিভাইচ Cookie মিডলৱেৰ আৰু `DeviceId` এক্সট্ৰেক্টৰ।

লগইন নকৰাকৈও ডিভাইসে এটা সুস্থিৰ যাদৃচ্ছিক পৰিচয় পাব পাৰে। মিডলৱেৰে ৰুটিংৰ আগতে পৰিচয়টো বিশ্লেষণ কৰে; জাৰি তাৰিখ পুনৰ্নৱীকৰণ অন্তৰাল অতিক্ৰম কৰিলে পুনৰ পঠিয়ায়, আৰু ফলাফলটো অনুৰোধৰ অট্ৰিবিউটত লিখে, যাতে এক্সট্ৰেক্টৰে সেয়া পঢ়িব পাৰে।

## মূল বৈশিষ্ট্যসমূহ

- কেৱল এটা `i` Cookie ব্যৱহাৰ কৰা হয়; ইয়াৰ মান হৈছে ষোল্ল-বাইট পৰিচায়কৰ পেডিংবিহীন base64url-এনকোডিং, তাৰ পিছত তিনি-বাইট জাৰি তাৰিখ, কোনো বিভাজক নাই। মানটো সদায় বিশ-অক্ষৰৰ। পুনৰ্নৱীকৰণৰ সময়ত পৰিচায়কৰ উপসৰ্খ অপৰিৱৰ্তিত থাকে, যাৰ সহায়ত এজ' টুৰে এটা ডিভাইচক একে বেকএণ্ডৰ সৈতে স্থিৰভাৱে সংযুক্ত ৰাখে।
- পৰিচায়ক অনুপস্থিত বা অবৈধ হ'লে তাৰ ঠাইত যাদৃচ্ছিক বাইট ব্যৱহাৰ কৰা হয়। জাৰি তাৰিখ অনুপস্থিত বা ক্ষতিগ্ৰস্ত হ'লে পৰিচায়ক ৰাখি কেৱল পুনৰ পঠিওৱাৰ প্ৰক্ৰিয়া আৰম্ভ কৰা হয়; শেষ অংশ ক্ষতিগ্ৰস্ত হ'লেও পৰিচয় হেৰোৱা নহয়।
- Cookie-ৰ বৈধতা-কাল চাৰশ দিন; `HttpOnly`, `Secure`, `Path=/` আৰু `Partitioned` সৈতে। পুনৰ্নৱীকৰণ অন্তৰালৰ ভিতৰত পুনৰ ব্যৱহাৰ কৰিলে ৰেছপন্স হেডাৰ লিখা নহয়।
- ড'মেইন নীতিয়ে স্বয়ংক্ৰিয় মূল ড'মেইন, যাচাইকৃত স্থিৰ ড'মেইন আৰু কেৱল হ'ষ্ট—এই তিনিওটা সমৰ্থন কৰে।
- `DeviceId`-এ `hio_api_core::Extract` বাস্তৱায়ন কৰে আৰু `Ctx::attr`-ৰ জৰিয়তে পৰিচয় আৰু ফ্লেগ পঢ়ে; মিডলৱেৰ মাউণ্ট নকৰিলে নতুন পৰিচয় সৃষ্টি কৰি ক্লায়েণ্টৰ Cookie-ক অৱিশ্বাসযোগ্য বুলি গণ্য কৰে।

## ব্যৱহাৰ

তলৰ উদাহৰণটো `examples/cookie.rs`-ৰ সৈতে মিলে।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// প্ৰদৰ্শনমূলক বিত্ৰকৰ্তা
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

সৃষ্টি কৰা বিত্ৰকৰ্তাে `Ext<DeviceId>`-ৰ জৰিয়তে মানটো ব্যৱসায়িক ফাংচনলৈ পঠিয়ায়; `Ext`-এ ইয়াক এক্সট্ৰেক্টৰলৈ ডি-ৰেফাৰেন্স কৰে:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ইণ্টাৰফেচ

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` আৰু `with_tld_level`; `hio_srv::Layer` বাস্তৱায়ন কৰে।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` আৰু `fixed`; নাম অবৈধ হ'লে `CookieErr::BadDomain` ঘূৰাই দিয়ে।
- `CookieErr`: নাম বা ড'মেইন অবৈধ, বা স্বয়ংক্ৰিয় মূল ড'মেইনৰ টেগৰ সংখ্যা 2-তকৈ কম।
- `DeviceId`: `bin`, `as_b64`, `is_new` আৰু `is_renew`; `Extract` বাস্তৱায়ন কৰে।
- `DEVICE_ID_LEN`: মূল পৰিচায়কৰ বাইট দৈৰ্ঘ্য।
