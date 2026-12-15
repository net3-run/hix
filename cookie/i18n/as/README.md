[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

ডিভাইছ কুকি মিডলৱেৰ আৰু `DeviceId` এক্সট্ৰেক্টৰ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ৰ বাবে।

একটা ডিভাইছে লগইন নকৰাকৈও এটা স্থায়ী যাদৃচ্ছিক পৰিচয় লাভ কৰে। মিডলৱেৰে ৰাউটিং কৰাৰ আগতে পৰিচয়টো নিৰ্ণয় কৰে, জাৰিৰ তাৰিখ নৱীকৰণ অন্তৰাল অতিক্ৰম কৰিলে পুনৰ জাৰি কৰে আৰু ফলাফলটো অনুৰোধ বৈশিষ্ট্যত লিখে যাতে এক্সট্ৰেক্টৰে পঢ়িব পাৰে।

## Core Features

- একটা `i` কুকি ব্যৱহাৰ কৰা হয়, যাৰ মান হৈছে 16-বাইট পৰিচয়কাৰক আৰু 3-বাইট জাৰিৰ তাৰিখৰ অনপেডেড base64url এনকোডিং, কোনো বিভাজক নাই। মানটো সদায় 26টা অক্ষৰৰ হয়; নৱীকৰণৰ সময়ত পৰিচয়কাৰক উপসৰ্গটো অপৰিৱৰ্তিত থাকে, যাৰ ফলত এজ প্ৰক্সিয়ে ডিভাইছটোক একে বেকএণ্ডত পিন কৰিব পাৰে।
- অনুপস্থিত বা অৱৈধ পৰিচয়কাৰক যাদৃচ্ছিক বাইটেৰে প্ৰতিস্থাপন কৰা হয়। অনুপস্থিত বা ক্ষতিগ্ৰস্ত জাৰিৰ তাৰিখে পৰিচয়কাৰকটো সংৰক্ষণ কৰে আৰু কেৱল পুনৰ জাৰি কৰাৰ প্ৰক্ৰিয়া আৰম্ভ কৰে; শেষ অংশত ক্ষতি হ’লেও পৰিচয়টো হেৰাব নোৱাৰে।
- কুকিটোৰ 400 দিনৰ বৈধতা কাল আছে, য’ত `HttpOnly`, `Secure`, `Path=/`, আৰু `Partitioned` বৈশিষ্ট্য আছে। নৱীকৰণ অন্তৰালৰ ভিতৰত ইয়াক উত্তৰ হেডাৰ লিখাৰ প্ৰয়োজন নোহোৱাকৈ পুনঃব্যৱহাৰ কৰা হয়।
- ড’মেইন নীতিয়ে স্বয়ংক্ৰিয় eTLD+1, যাচিত স্থিৰ ড’মেইন, আৰু কেৱল হোষ্ট বিকল্প সমৰ্থন কৰে।
- `DeviceId`-এ `hio_api_core::Extract` কাৰ্যান্বয়ন কৰে, `Ctx::attr`-ৰ জৰিয়তে পৰিচয়কাৰক আৰু ফ্লেগসমূহ পঢ়ে; মিডলৱেৰ মাউণ্ট কৰা নাথাকিলে নতুন পৰিচয় সৃষ্টি কৰা হয় আৰু ক্লায়েণ্টে প্ৰদান কৰা কুকিসমূহ বিশ্বাসযোগ্য নহয়।

## Usage

তলৰ উদাহৰণটো `examples/cookie.rs`-ৰ সৈতে সামঞ্জস্যপূৰ্ণ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispatcher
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

উৎপন্ন ডিছপেচাৰে মূল্যটো `Ext<DeviceId>`-ৰ জৰিয়তে ব্যৱসায়িক ফাংচনলৈ পাঠায়; `Ext`-এ এক্সট্ৰেক্টৰলৈ ডিৰেফাৰেন্স কৰে:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, আৰু `with_tld_level`; `hio_srv::Layer` বাস্তৱায়ন কৰে।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, আৰু `fixed`; নামটো অৱৈধ হ'লে `CookieErr::BadDomain` ঘূৰাই দিয়ে।
- `CookieErr`: নাম বা ড'মেইনটো অৱৈধ হ'লে, অথবা স্বয়ংক্ৰিয় eTLD+1-ত 2টাতকৈ কম লেবেল থাকিলে উত্থাপিত হয়।
- `DeviceId`: `bin`, `as_b64`, `is_new`, আৰু `is_renew`; `Extract` বাস্তৱায়ন কৰে।
- `DEVICE_ID_LEN`: ৰ' আইডেন্টিফায়াৰটোৰ বাইট দৈৰ্ঘ্য।
