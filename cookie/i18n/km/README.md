[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

មេដ្យវ៉ែរគូគីឧបករណ៍ និងឧបករណ៍យក `DeviceId` សម្រាប់ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)។

ឧបករណ៍មួយទទួលបានសញ្ញាណចៃដន្យដែលមានស្ថិរភាព ទោះបីជាមិនបានចូលគណនីក៏ដោយ។ មេដ្យវ៉ែរដោះស្រាយសញ្ញាណមុនពេលបញ្ជូនទៅផ្លូវក្នុង បញ្ចេញវិញនៅពេលកាលបរិច្ឆេទបញ្ចេញលើសពីរយៈពេលធ្វើបច្ចុប្បន្នភាព ហើយសរសេរលទ្ធផលទៅក្នុងលក្ខណៈសម្បត្តិសំណើ ដើម្បីឱ្យឧបករណ៍យកអាចអានបាន។

## លក្ខណៈសម្បត្តិសំខាន់ៗ

- ប្រើគូគី `i` តែមួយ ដែលមានតម្លៃជាការអ៊ិនកូដ base64url ដោយមិនបំពេញ បន្ថែមពីសញ្ញាណទំហំ 16 បៃ បន្តដោយកាលបរិច្ឆេទបញ្ចេញទំហំ 3 បៃ ដោយគ្មានសញ្ញាបំបែក។ តម្លៃនេះជានិច្ចមាន 26 អក្សរ; បុព្វបទសញ្ញាណនៅតែមិនប្តូរនៅពេលធ្វើបច្ចុប្បន្នភាព អនុញ្ញាតឱ្យព្រួញប្តូរភាពនៅចុងបញ្ចប់ភ្ជាប់ឧបករណ៍ទៅកាន់ប្រព័ន្ធសេវាកម្មខាងក្រោយដដែល។
- សញ្ញាណដែលបាត់ ឬមិនត្រឹមត្រូវនឹងត្រូវបានជំនួសដោយបៃចៃដន្យ។ កាលបរិច្ឆេទបញ្ចេញដែលបាត់ ឬខូចនឹងរក្សាសញ្ញាណ ហើយគ្រាន់តែបង្កឱ្យបញ្ចេញវិញ; ការខូចនៅចុងក្រោយមិនធ្វើឱ្យបាត់សញ្ញាណទេ។
- គូគីនេះមានរយៈពេលសុពលភាព 400 ថ្ងៃ ជាមួយ `HttpOnly`, `Secure`, `Path=/` និង `Partitioned`។ ក្នុងរយៈពេលធ្វើបច្ចុប្បន្នភាព វាត្រូវបានប្រើឡើងវិញដោយមិនសរសេរក្បាលឆ្លើយតបទេ។
- គោលនយោបាយដែនគាំទ្រ eTLD+1 ដោយស្វ័យប្រវត្តិ ដែនថេរដែលបានផ្ទៀងផ្ទាត់ និងមានតែម៉ាស៊ីន។
- `DeviceId` អនុវត្ត `hio_api_core::Extract` ដោយអានសញ្ញាណ និងសញ្ញាសម្គាល់តាមរយៈ `Ctx::attr`; នៅពេលមេដ្យវ៉ែរមិនត្រូវបានដំឡើង សញ្ញាណថ្មីនឹងត្រូវបានបង្កើតឡើង ហើយគូគីដែលអតិថិជនផ្តល់មិនត្រូវបានទុកចិត្តទេ។

## ការប្រើប្រាស់

ឧទាហរណ៍ខាងក្រោមត្រូវនឹង `examples/cookie.rs`។

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ឧទាហរណ៍សម្រាប់បង្ហាញនូវការប្តូរភាព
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

ឌីស្ប៉ាចឺដែលបានបង្កើតឡើង ដឹកជញ្ជូនតម្លៃទៅកាន់អនុគមន៍អាជីវកម្មតាមរយៈ `Ext<DeviceId>`; `Ext` ធ្វើ dereference ទៅកាន់ extractor៖

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, និង `with_tld_level`; អនុវត្ត `hio_srv::Layer`។
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, និង `fixed`; ត្រឡប់ `CookieErr::BadDomain` នៅពេលឈ្មោះមិនត្រឹមត្រូវ។
- `CookieErr`: កើតឡើងនៅពេលឈ្មោះ ឬដែនមិនត្រឹមត្រូវ ឬ eTLD+1 ដោយស្វ័យប្រវត្តិមានស្លាកតិចជាង 2។
- `DeviceId`: `bin`, `as_b64`, `is_new`, និង `is_renew`; អនុវត្ត `Extract`។
- `DEVICE_ID_LEN`: ប្រវែងបៃត្រៃនៃអត្តសញ្ញាណដើម។
