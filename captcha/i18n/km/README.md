[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

ឧបករណ៍ស្រង់ព័ត៌មានសម្គាល់ការសាកល្បងឡើងវិញរបស់ captcha សម្រាប់ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)។

នៅពេលការហៅមួយប្រគល់ស្ថានភាព captcha ត្រឡប់មកវិញ កម្មវិធីរុករកនឹងសាកល្បងឡើងវិញដោយប្រើព័ត៌មានសម្គាល់ការបញ្ជាក់នៅក្នុងមេក្បាល `c`។ ឧបករណ៍ស្រង់នេះបកស្រាយមេក្បាលនោះទៅជា `CaptchaToken` ដូច្នេះស្នូល RPC មិនចាំបាច់យល់ដឹងអំពីវិស័យអាជីវកម្មនេះទេ។

## លក្ខណៈពិសេសស្នូល

- បកស្រាយមេក្បាល `c` ជា base64url ដែលមិនមានប៉ាដ ដោយបដិសេធប៉ាដ តួអក្សរខាងក្រៅ  និងប៊ីតបន្តិចបន្តួចនៅចុងបញ្ចប់ដែលមិនមែនជាសូន្យ។
- នៅពេលមេក្បាលខ្វះ ការស្រង់នឹងផ្តល់សញ្ញាសម្គាល់ none; នៅពេលមេក្បាលមានវត្តមានប៉ុន្តែទទេ ឬមានទម្រង់មិនត្រឹមត្រូវ វានឹងប្រគល់ `State::ArgsInvalid` — ករណីទាំងពីរនេះអាចបែងចែកពីគ្នាបាន។
- `require` នឹងប្រគល់ `State::Captcha` នៅពេលគ្មានព័ត៌មានសម្គាល់
- `CAPTCHA_HEADER` ផ្តល់ឈ្មោះ header សម្រាប់ប្រើជាមួយ CORS `allow_header` ហើយក្នុងការសាកល្បង។

## ការប្រើប្រាស់

ឧទាហរណ៍ខាងក្រោមត្រូវគ្នាជាមួយ `examples/captcha.rs`។

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ឌីសពាឺឆរឧទាហរណ៍
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// មុខងារអាជីវកម្ម: បញ្ជូនសក្ខិកម្មតាមរយៈ `?`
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

ឌីសពាឺឆរដែលបង្កើតឡើងផ្តល់សក្ខិកម្មទៅកាន់មុខងារអាជីវកម្មតាមរយៈ `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

នៅពេលដំឡើង `hio_srv_mw::Cors` សូមប្រើ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ដើម្បីអនុញ្ញាតឱ្យមានហេដឡិចស៍សម្រាប់ការស្នើសុំសាកល្បងឡើងវិញ។

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` និង `require`; អនុវត្ត `Extract`។
- `CAPTCHA_HEADER`: ឈ្មោះហេដឡិចស៍នៃការស្នើសុំ។
