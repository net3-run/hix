[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![អង់គ្លេស](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ភាសាចិនសាមញ្ញ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

ឧបករណ៍ដកវិញ្ញាបនបត្រសម្រាប់សាកល្បងកូដបញ្ជាក់ឡើងវិញរបស់ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)។

បន្ទាប់ពីការហៅប្រតិបត្តិការបានត្រឡប់ស្ថានភាពកូដបញ្ជាក់ កម្មវិធីរុករកនឹងដាក់វិញ្ញាបនបត្រកូដបញ្ជាក់ចូលក្នុងហេដឺរ `c` រួមទាំងសាកល្បងឡើងវិញ។ ឧបករណ៍ដកស្រង់នឹងបកស្រាយហេដឺរនេះជា `CaptchaToken` ដោយខ្លួនឯង ដូច្នេះខ្លួនឯងស្នូល RPC មិនចាំបាច់យល់ពីវាលពាណិជ្ជកម្មនេះទេ។

## លក្ខណៈសំខាន់ៗ

- បកស្រាយហេដឺរ `c` តាមរយៈ base64url គ្មានការបំពេញ ហើយបដិសេធពីការបំពេញ អក្សរខុស ឬប៊ីតចុងក្រោយដែលមិនមែនសូន្យ។
- បើហេដឺរនេះខ្វះ វានឹងដកស្រង់ជាស្លាកទទេ; បើហេដឺរមានតែទទេ ឬមិនត្រឹមត្រូវ វានឹងបង្ហាញ `State::ArgsInvalid` ដែលអាចបែងចែកពីស្ថានភាពទាំងពីរនេះបាន។
- បើគ្មានវិញ្ញាបនបត្រ `require` នឹងបង្ហាញ `State::Captcha` ដែលកំហុសស្ថានភាពនេះអាចបម្លែងទៅជាលទ្ធផលពាណិជ្ជកម្មណាមួយដោយប្រើ `?`។
- `CAPTCHA_HEADER` ផ្តល់ឈ្មោះហេដឺរ ដើម្បីងាយស្រួលប្រើជាមួយ `allow_header` របស់ CORS និងសម្រាប់ការធ្វើតេស្ត។

## ការប្រើប្រាស់

ឧទាហរណ៍ខាងក្រោមត្រូវនឹង `examples/captcha.rs`។

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ឧទាហរណ៍នៃឌីស្ត្រីប៊ូទ័រ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// អនុគមន៍ពាណិជ្ជកម្ម៖ ប្រើ `?` ដើម្បីបញ្ជូនវិញ្ញាបនបត្រទៅមុខ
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

ឌីស្ត្រីប៊ូទ័រដែលត្រូវបានបង្កើតឡើងនឹងប្រគល់វិញ្ញាបនបត្រទៅអនុគមន៍ពាណិជ្ជកម្មតាមរយៈ `Ext<CaptchaToken>`៖

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

នៅពេលភ្ជាប់ `hio_srv_mw::Cors` សូមប្រើ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ដើម្បីអនុញ្ញាតឱ្យហេដឺរសុំសាកល្បងឡើងវិញ។

## ចំណុចប្រទាក់

- `CaptchaToken`៖ `from_head`、`none`、`as_ref`、`is_some` និង `require`; អនុវត្ត `Extract`។
- `CAPTCHA_HEADER`៖ ឈ្មោះហេដឺរសុំ។
