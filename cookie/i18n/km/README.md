[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![អង់គ្លេស](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ចិនសាមញ្ញ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

មីដឺលវែរ Cookie ឧបករណ៍ និងឧបករណ៍ដកស្រង់ `DeviceId` នៅក្នុង [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)។

ឧបករណ៍អាចទទួលបានអត្តសញ្ញាណចៃដន្យដែលមានស្ថិរភាព ទោះបីមិនទាន់ login ក៏ដោយ។ មីដឺលវែរវិភាគអត្តសញ្ញាណមុនពេល route បញ្ជូន ហើយបើថ្ងៃចេញផ្សាយលើសរយៈពេល renew នឹងផ្ញើឡើងវិញ ព្រមទាំងកត់លទ្ធផលទៅក្នុងលក្ខណៈសម្បត្តិសំណើ ដើម្បីឱ្យ extractor អានបាន។

## លក្ខណៈសំខាន់

- ប្រើតែ Cookie `i` មួយ ដែលមានតម្លៃជាកូដ base64url គ្មាន padding នៃអត្តសញ្ញាណទំហំ 16 បៃ បន្តដោយថ្ងៃចេញផ្សាយទំហំ 3 បៃ គ្មានសញ្ញាបំបែក។ តម្លៃមានទំហំថេរ 26 តួអក្សរ។ អត្តសញ្ញាណផ្នែកដើមនៅមិនប្តូរនៅពេល renew ដែលធ្វើឱ្យ edge proxy អាចភ្ជាប់ឧបករណ៍មួយទៅ backend ដដែលបាន។
- ប្រសិនបើអត្តសញ្ញាណបាត់ ឬមិនត្រឹមត្រូវ នឹងជំនួសដោយបៃចៃដន្យ។ ប្រសិនបើថ្ងៃចេញផ្សាយបាត់ ឬខូច នឹងរក្សាអត្តសញ្ញាណ តែជំរុញការផ្ញើឡើងវិញប៉ុណ្ណោះ។ ការខូចនៅផ្នែកចុងមិនបណ្តាលឱ្យបាត់បង់អត្តសញ្ញាណទេ។
- Cookie មានសុពលភាព 400 ថ្ងៃ រួមមាន `HttpOnly`、`Secure`、`Path=/` និង `Partitioned`។ ក្នុងរយៈពេល renew ប្រើឡើងវិញដោយមិនសរសេរ response header។
- យុទ្ធសាស្ត្រ domain គាំទ្រ domain មេដោយស្វ័យប្រវត្តិ domain ថេរដែលបានផ្ទៀងផ្ទាត់ និង host តែមួយ។
- `DeviceId` អនុវត្ត `hio_api_core::Extract` អានអត្តសញ្ញាណ និង flag តាមរយៈ `Ctx::attr`។ បើមិនបានភ្ជាប់មីដឺលវែរ នឹងបង្កើតអត្តសញ្ញាណថ្មី មិនទុកចិត្ត Cookie របស់ client ទេ។

## ការប្រើប្រាស់

ឧទាហរណ៍ខាងក្រោមត្រូវនឹង `examples/cookie.rs`។

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// dispatcher សម្រាប់បង្ហាញ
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

Dispatcher ដែលបង្កើតឡើងប្រើ `Ext<DeviceId>` ដើម្បីបញ្ជូនតម្លៃទៅអនុគមន៍អាជីវកម្ម ដោយ `Ext` នឹង dereference ទៅកាន់ extractor៖

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ចំណុចប្រទាក់

- `CookieI`៖ `new`、`with_name`、`with_domain`、`with_fixed_domain`、`with_renew_sec` និង `with_tld_level`；អនុវត្ត `hio_srv::Layer`។
- `CookieDomain`៖ `AUTO_TLD`、`HOST_ONLY` និង `fixed`；បើឈ្មោះមិនត្រឹមត្រូវ ប្រគល់ `CookieErr::BadDomain`។
- `CookieErr`៖ ឈ្មោះ ឬ domain មិនត្រឹមត្រូវ ឬចំនួន label នៃ domain មេដោយស្វ័យប្រវត្តិមានតិចជាង 2។
- `DeviceId`៖ `bin`、`as_b64`、`is_new` និង `is_renew`；អនុវត្ត `Extract`។
- `DEVICE_ID_LEN`៖ កម្រិតបៃនៃអត្តសញ្ញាណដើម។
