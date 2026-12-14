[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![အင်္ဂလိပ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ရိုးရိုးတရုတ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ၏ CAPTCHA ပြန်လည်ကြိုးစားမှု အတည်ပြုအထောက်အထား ဆွဲထုတ်ကိရိယာ။

ခေါ်ဆိုမှုက CAPTCHA အခြေအနေကို ပြန်ပို့ပြီးနောက် ဘရောက်ဇာသည် အတည်ပြုအထောက်အထားကို `c` header ထဲသို့ ထည့်သွင်း၍ ပြန်လည်ကြိုးစားသည်။ ဆွဲထုတ်ကိရိယာသည် ထို header ကို `CaptchaToken` အဖြစ် ဖုဒ်ဒစ်လုပ်ပေးပြီး RPC kernel သည် ဤ business field ကို သိရှိနားလည်ထားရန် မလိုအပ်ပေ။

## အဓိကလက္ခဏာများ

- `c` header ကို padding မပါသော base64url ဖြင့် ဖုဒ်ဒစ်လုပ်ပြီး padding၊ မသင့်လျော်သော အက္ခရာများနှင့် သုညမဟုတ်သော နောက်ဆုံးဘစ်များကို ငြင်းပယ်သည်။
- ထို header မရှိပါက အလွတ်တန်ဖိုး marker ကို ဆွဲထုတ်သည်။ header ရှိသော်လည်း အလွတ်ဖြစ်ခြင်း သို့မဟုတ် မမှန်ကန်ခြင်းတို့တွင် `State::ArgsInvalid` ကို ပြန်ပို့သဖြင့် အခြေအနေနှစ်မျိုးကို ခွဲခြားနိုင်သည်။
- `require` သည် အတည်ပြုအထောက်အထား မရှိပါက `State::Captcha` ကို ပြန်ပို့ပြီး ဤ error state ကို `?` ဖြင့် မည်သည့် business result ထဲသို့မဆို ပြောင်းလဲထည့်သွင်းနိုင်သည်။
- `CAPTCHA_HEADER` သည် header နာမည်ကို ပေးထားသဖြင့် CORS ၏ `allow_header` နှင့် စမ်းသပ်မှုများတွင် အသုံးပြုရန် လွယ်ကူသည်။

## အသုံးပြုနည်း

အောက်ပါဥပမာသည် `examples/captcha.rs` နှင့် ကိုက်ညီသည်။

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ဖြန့်ဝေရေးကိရိယာ နမူနာ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// business function: `?` ဖြင့် အထောက်အထားကို တိုက်ရိုက်ပို့ဆောင်ခြင်း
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

ဖန်တီးထားသော ဖြန့်ဝေရေးကိရိယာသည် `Ext<CaptchaToken>` ဖြင့် အထောက်အထားကို business function ထံ ပေးပို့သည်။

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ကို တပ်ဆင်ရာတွင် `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ဖြင့် ပြန်လည်ကြိုးစားမှု request header ကို ခွင့်ပြုပေးရမည်။

## အင်တာဖေ့စ်များ

- `CaptchaToken`: `from_head`၊ `none`၊ `as_ref`၊ `is_some` နှင့် `require` တို့။ `Extract` ကို အကောင်အထည်ဖော်ထားသည်။
- `CAPTCHA_HEADER`: request header နာမည်။
