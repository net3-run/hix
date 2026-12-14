[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![အင်္ဂလိပ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![တရုတ်အလွန်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ၏ စက်ပစ္စည်း Cookie middleware နှင့် `DeviceId` extractor။

စက်ပစ္စည်းသည် ဝင်ရောက်မှုမပြုထားသော်လည်း တည်ငြိမ်သော ကျပန်းအသိအမှတ်ပြုချက်တစ်ခုကို ရရှိနိုင်သည်။ middleware သည် routing မပြုမီ အသိအမှတ်ပြုချက်ကို ဖြေရှင်းပြီး ထုတ်ပေးသည့်ရက်သည် renewal period ထက်ကျော်လွန်ပါက ပြန်လည်ပို့ဆောင်ကာ ရလဒ်ကို request attribute ထဲသို့ ရေးသွင်းပေးသည်။ ထို့နောက် extractor က ဖတ်ရှုနိုင်စေသည်။

## အဓိကလက္ခဏာများ

- `i` Cookie တစ်ခုတည်းကိုသာ အသုံးပြုပြီး တန်ဖိုးမှာ ဘိုင်တ် ၁၆ ပါသော အသိအမှတ်ပြုချက်ကို padding မပါ base64url ဖြင့် encode လုပ်ထားပြီး ဘိုင်တ် ၃ ပါသော ထုတ်ပေးသည့်ရက်ကို ခွဲခြားမှတ်မရှိဘဲ ဆက်တိုက်စပ်ထားသည်။ တန်ဖိုးသည် အက္ခရာ ၂၆ ခုအဖြစ် တည်ငြိမ်နေပြီး အသိအမှတ်ပြုချက်၏ အရှေ့ပိုင်း prefix သည် renewal ချိန်တွင် မပြောင်းလဲသဖြင့် edge proxy သည် စက်ပစ္စည်းတစ်ခုကို backend တစ်ခုတည်းထဲသို့ တည်ငြိမ်စွာ ချိတ်ဆက်နိုင်သည်။
- အသိအမှတ်ပြုချက် မရှိသို့မဟုတ် မှားယွင်းနေပါက ကျပန်းဘိုင်တ်များဖြင့် အစားထိုးသည်။ ထုတ်ပေးသည့်ရက် မရှိသို့မဟုတ် ပျက်စီးနေပါက အသိအမှတ်ပြုချက်ကို ထိန်းသိမ်းထားပြီး ပြန်လည်ပို့ဆောင်မှုကိုသာ တွန်းအားပေးသည်။ နောက်ဆုံးပိုင်း ပျက်စီးသော်လည်း အသိအမှတ်ပြုချက် မဆုံးရှုံးပေ။
- Cookie သက်တမ်းမှာ ရက် ၄၀၀ ဖြစ်ပြီး `HttpOnly`၊ `Secure`၊ `Path=/` နှင့် `Partitioned` တို့ ပါဝင်သည်။ renewal period အတွင်း ပြန်လည်အသုံးပြုသည့်အခါ response header ကို မရေးသွင်းပေ။
- Domain policy သည် အလိုအလျောက် main domain၊ စစ်ဆေးပြီးသော fixed domain နှင့် host-only တို့ကို ထောက်ပံ့သည်။
- `DeviceId` သည် `hio_api_core::Extract` ကို implement လုပ်ထားပြီး `Ctx::attr` မှတစ်ဆင့် အသိအမှတ်ပြုချက်နှင့် flags များကို ဖတ်ရှုသည်။ middleware မတပ်ဆင်ထားပါက အသိအမှတ်ပြုချက်အသစ်ကို ဖန်တီးသည်၊ client Cookie ကို မယုံကြည်ရ။

## အသုံးပြုနည်း

အောက်ပါဥပမာများသည် `examples/cookie.rs` နှင့် ကိုက်ညီသည်။

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// dispatcher နမူနာ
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

ဖန်တီးထားသော dispatcher သည် `Ext<DeviceId>` ဖြင့် တန်ဖိုးကို business function သို့ ပေးပို့ပြီး `Ext` သည် extractor သို့ dereference ပေးသည်။

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`：`new`၊ `with_name`၊ `with_domain`၊ `with_fixed_domain`၊ `with_renew_sec` နှင့် `with_tld_level` တို့။ `hio_srv::Layer` ကို implement လုပ်ထားသည်။
- `CookieDomain`：`AUTO_TLD`၊ `HOST_ONLY` နှင့် `fixed` တို့၊ အမည် မှားယွင်းပါက `CookieErr::BadDomain` ကို ပြန်ပေးသည်။
- `CookieErr`：အမည် သို့မဟုတ် domain မှားယွင်းခြင်း၊ သို့မဟုတ် အလိုအလျောက် main domain ၏ label အရေအတွက် ၂ ထက်နည်းခြင်း။
- `DeviceId`：`bin`၊ `as_b64`၊ `is_new` နှင့် `is_renew` တို့။ `Extract` ကို implement လုပ်ထားသည်။
- `DEVICE_ID_LEN`：မူလအသိအမှတ်ပြုချက်၏ ဘိုင်တ်အလျား။
