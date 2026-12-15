[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![လိုင်စင်](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![အင်္ဂလိပ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ရိုးရှင်းတရုတ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) အတွက် captcha ပြန်လည်ကြိုးစားမှုဆိုင်ရာ အတည်ပြုအထောက်အထား ထုတ်ယူပြီး.

Call တစ်ခုက captcha အခြေအနေကို ပြန်ပေးပြီးနောက် browser သည် အတည်ပြုအထောက်အထားကို `c` header ထဲတွင် ထည့်၍ ပြန်လည်ကြိုးစားသည်. Extractor သည် ထို header ကို `CaptchaToken` အဖြစ် decode လုပ်သောကြောင့် RPC kernel သည် ဤလုပ်ငန်းဆိုင်ရာ field ကို သိရှိနေရန် မလိုအပ်ပါ.

## အဓိက အင်္ဂါရပ်များ

- `c` header ကို padding မပါသော base64url အဖြစ် decode လုပ်ပြီး padding၊ မခွင့်ပြုထားသော စာလုံးများနှင့် သုညမဟုတ်သော နောက်ဆုံး bit များကို ငြင်းပယ်သည်.
- Header မပါဝင်သောအခါ ထုတ်ယူမှုသည် တန်ဖိုးမရှိသည့် အညွှန်းကို ထုတ်ပေးသည်; header ပါဝင်သော်လည်း ဗလာဖြစ်နေသော် သို့မဟုတ် ပုံစံမမှန်သော် `State::ArgsInvalid` ကို ပြန်ပေးသည် — ဤအခြေအနေနှစ်မျိုးကို ခွဲခြားနိုင်သည်.
- အထောက်အထား မရှိသောအခါ `require` သည် `State::Captcha` ကို ပြန်ပေးသည်; ဤ status error ကို `?` ဖြင့် မည်သည့် business result သို့မဆို ပြောင်းလဲနိုင်သည်.
- `CAPTCHA_HEADER` သည် CORS `allow_header` နှင့် test များတွင် အသုံးပြုရန်အတွက် header အမည်ကို ပေးသည်.

## အသုံးပြုပုံ

အောက်ပါ ဥပမာများသည် `examples/captcha.rs` နှင့် ကိုက်ညီသည်.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// သရုပ်ပြ dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// လုပ်ငန်းဆိုင်ရာ function: `?` မှတစ်ဆင့် အထောက်အထားကို လွှဲပေးပါ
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

အလိုအလျောက်ထုတ်ပေးသော dispatcher သည် `Ext<CaptchaToken>` မှတစ်ဆင့် အထောက်အထားကို လုပ်ငန်းဆိုင်ရာ function သို့ လွှဲပေးသည်:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ကို မောင့်တင်သည့်အခါ ပြန်လည်တောင်းဆိုမှု header ကို ခွင့်ပြုရန် `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ကို အသုံးပြုပါ။

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` နှင့် `require` တို့ပါရှိပြီး `Extract` ကို အကောင်အထည်ဖော်ထားသည်။
- `CAPTCHA_HEADER`: တောင်းဆိုမှု header ၏ အမည်။
