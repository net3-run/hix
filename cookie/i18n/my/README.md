[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![လိုင်စင်](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![အင်္ဂလိပ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ရိုးရှင်းပြုပြင်ထားသော တရုတ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) အတွက် စက်ပစ္စည်း ကုက်ကီး မီဒီယာဝဲနှင့် `DeviceId` အထုတ်ယူကိရိယာ။

စက်ပစ္စည်းတစ်ခုသည် ဝင်ရောက်စစ်ဆေးမှုမပြုဘဲပင် တည်ငြိမ်သော ကျပန်းစွာ ဖန်တီးထားသည့် အမှတ်သတ်မှတ်ချက်တစ်ခုကို ရရှိနိုင်သည်။ မီဒီယာဝဲသည် လမ်းကြောင်းခွဲမှုမပြုမီ အမှတ်သတ်မှတ်ချက်ကို ဖြေရှင်းပေးပြီး၊ ထုတ်ပေးသည့်ရက်စွဲသည် ပြန်လည်ထုတ်ပေးမည့် ကာလအတွင်းကျော်လွန်သွားပါက ထပ်မံထုတ်ပေးကာ ရလဒ်ကို request အထူးဂုဏ်သတ်မှတ်ချက်များထဲသို့ ရေးသွင်းပေးသဖြင့် အထုတ်ယူကိရိယာက ဖတ်ရှုနိုင်သည်။

## အဓိကလုပ်ဆောင်ချက်များ

- `i` ကုက်ကီးတစ်ခုတည်းကို အသုံးပြုပြီး၊ ၎င်း၏တန်ဖိုးသည် ဘိုက် 16 အရွယ်အစားရှိသော အမှတ်သတ်မှတ်ချက်တစ်ခုကို unpadded base64url ဖြင့် ကုဒ်ဖွင့်ထားပြီး နောက်တွင် ဘိုက် 3 အရွယ်အစားရှိသော ထုတ်ပေးသည့်ရက်စွဲကို ခွဲခြားညွှန်းကိန်းမရှိဘဲ ဆက်တိုက်ထည့်သွင်းထားသည်။ တန်ဖိုးသည် အမြဲတမ်း အက္ခရာ 26 ခုဖြစ်ပြီး၊ ပြန်လည်ထုတ်ပေးချိန်တွင် အမှတ်သတ်မှတ်ချက်၏ အစပိုင်းသည် မပြောင်းလဲသဖြင့် edge proxy များသည် စက်ပစ္စည်းတစ်ခုကို အတူတူ backend တစ်ခုတည်းသို့ ပြည်တွယ်စေနိုင်သည်။
- ပျောက်ဆုံးနေသော သို့မဟုတ် မှားယွင်းနေသော အမှတ်သတ်မှတ်ချက်ကို ကျပန်းဘိုက်များဖြင့် အစားထိုးပေးသည်။ ပျောက်ဆုံးနေသော သို့မဟုတ် ပျက်စီးနေသော ထုတ်ပေးသည့်ရက်စွဲသည် အမှတ်သတ်မှတ်ချက်ကို ထိန်းသိမ်းထားပြီး ပြန်လည်ထုတ်ပေးမှုကိုသာ စတင်စေသည်။ အဆုံးပိုင်းတွင် ပျက်စီးမှုဖြစ်ပေါ်ပါကလည်း အမှတ်သတ်မှတ်ချက်သည် မပျောက်ဆုံးပေ။
- ကုက်ကီးသည် `HttpOnly`, `Secure`, `Path=/` နှင့် `Partitioned` ဂုဏ်သတ်မှတ်ချက်များဖြင့် ရက် 400 ကာလအတွင်း အသုံးဝင်သည်။ ပြန်လည်ထုတ်ပေးမည့် ကာလအတွင်း response header များကို မရေးသွင်းဘဲ ပြန်လည်အသုံးပြုသည်။
- ဒိုမိန်းမူဝါဒသည် အလိုအလျောက် eTLD+1၊ စစ်ဆေးအတည်ပြုထားသော သတ်မှတ်ဒိုမိန်းနှင့် host-only ပုံစံများကို ပံ့ပိုးပေးသည်။
- `DeviceId` သည် `hio_api_core::Extract` ကို အကောင်အထည်ဖော်ထားပြီး `Ctx::attr` မှတစ်ဆင့် အမှတ်သတ်မှတ်ချက်နှင့် flag များကို ဖတ်ရှုသည်။ မီဒီယာဝဲကို တပ်ဆင်ထားခြင်းမရှိပါက အမှတ်သတ်မှတ်ချက်အသစ်တစ်ခုကို ဖန်တီးပေးပြီး client မှ ပေးထားသော ကုက်ကီးများကို ယုံကြည်မှုမပေးပေ။

## အသုံးပြုပုံ

အောက်ပါဥပမာသည် `examples/cookie.rs` နှင့် ကိုက်ညီသည်။

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// နမူနာ ဖြန့်ဝေသူ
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

ထုတ်လုပ်ထားသော dispatcher သည် `Ext<DeviceId>` မှတစ်ဆင့် တန်ဖိုးကို လုပ်ငန်းဆောင်တာ function သို့ လွှဲပြောင်းပေးသည်။ `Ext` ကို dereference လုပ်လျှင် extractor ကို ရရှိသည်။

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` နှင့် `with_tld_level` တို့ရှိသည်။ `hio_srv::Layer` ကို implement လုပ်ထားသည်။
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` နှင့် `fixed` တို့ရှိသည်။ နာမည် မှန်ကန်မှုမရှိပါက `CookieErr::BadDomain` ကို ပြန်ပေးသည်။
- `CookieErr`: နာမည် သို့မဟုတ် domain မှန်ကန်မှုမရှိခြင်း၊ သို့မဟုတ် အလိုအလျောက် eTLD+1 တွင် label ၂ ခုထက် နည်းပါးခြင်းတို့ကြောင့် ပေါ်ပေါက်သည်။
- `DeviceId`: `bin`, `as_b64`, `is_new` နှင့် `is_renew` တို့ရှိသည်။ `Extract` ကို implement လုပ်ထားသည်။
- `DEVICE_ID_LEN`: မူရင်း identifier ၏ byte အလျား။
