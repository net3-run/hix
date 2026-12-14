[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ഇംഗ്ലീഷ്](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ലളിത ചൈനീസ്](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ്വിലെ ഉപകരണ Cookie മിഡിൽവെയറും `DeviceId` എക്സ്ട്രാക്ടറും.

ലോഗിൻ ചെയ്തിട്ടില്ലെങ്കിലും ഉപകരണത്തിന് സ്ഥിരതയുള്ള ഒരു യാദൃച്ഛിക തിരിച്ചറിയൽ ലഭിക്കും. മിഡിൽവെയർ റൂട്ടിങ്ങിന് മുമ്പ് തിരിച്ചറിയൽ വിശകലനം ചെയ്യുകയും, പുതുക്കൽ ഇടവേള കടന്നുപോയാൽ പുനർനിർമിക്കുകയും, ഫലം എക്സ്ട്രാക്ടർ വായിക്കാൻ അഭ്യർഥനാ ആട്രിബ്യൂട്ടുകളിൽ എഴുതുകയും ചെയ്യുന്നു.

## പ്രധാന സവിശേഷതകൾ

- പതിനാറ് ബൈറ്റ് തിരിച്ചറിയലിന്റെ പാലിംഗില്ലാത്ത base64url എൻകോഡിംഗ് മാത്രം ഉപയോഗിക്കുന്ന ഒരൊറ്റ `i` Cookie മാത്രമേ ഉപയോഗിക്കൂ; അതിനു പിന്നാലെ മൂന്ന് ബൈറ്റ് പുറപ്പെടുവിച്ച തീയതി, വേർതിരിച്ചൽ അക്ഷരങ്ങളൊന്നുമില്ല. മൂല്യം സ്ഥിരമായി ഇരുപത്താറ് അക്ഷരങ്ങളായിരിക്കും; പുതുക്കലിന്റെ സമയത്ത് തിരിച്ചറിയൽ പ്രീഫിക്സ് മാറ്റമില്ലാതെ നിലനിൽക്കുന്നതിനാൽ എഡ്ജ് പ്രോക്സിക്ക് ഒരു ഉപകരണത്തെ അതേ ബാക്കൻഡിലേക്ക് സ്ഥിരമായി നിർണയിക്കാം.
- തിരിച്ചറിയൽ ഇല്ലാത്തതോ നിയമവിരുദ്ധമായതോ ആണെങ്കിൽ യാദൃച്ഛിക ബൈറ്റുകൾ ഉപയോഗിച്ച് പകരംവയ്ക്കും. പുറപ്പെടുവിച്ച തീയതി ഇല്ലാത്തതോ കേടുപെട്ടതോ ആണെങ്കിൽ തിരിച്ചറിയൽ നിലനിർത്തി പുനർനിർമാണം മാത്രം പ്രേരിപ്പിക്കും; അവസാനഭാഗത്തെ കേട് കാരണം തിരിച്ചറിയൽ നഷ്ടപ്പെടില്ല.
- Cookie-യുടെ സാധുതാകാലം നാല് നൂറ് ദിവസമാണ്; `HttpOnly`, `Secure`, `Path=/`, `Partitioned` എന്നിവ ഉൾപ്പെടുന്നു. പുതുക്കൽ ഇടവേളയ്ക്കുള്ളിൽ പുനഃപ്രയോജനപ്പെടുത്തുമ്പോൾ പ്രതികരണ ഹെഡറുകളിൽ എഴുതില്ല.
- ഡൊമെയ്ൻ നയം സ്വയമേവ മുഖ്യ ഡൊമെയ്ൻ, പരിശോധിച്ച സ്ഥിര ഡൊമെയ്ൻ, ഹോസ്റ്റ് മാത്രം എന്നിവ പിന്തുണയ്ക്കുന്നു.
- `DeviceId` `hio_api_core::Extract` നടപ്പിലാക്കുന്നു; `Ctx::attr` വഴി തിരിച്ചറിയലും ഫ്ലാഗുകളും വായിക്കും. മിഡിൽവെയർ മൗണ്ട് ചെയ്തിട്ടില്ലെങ്കിൽ ക്ലയന്റ് Cookie-യെ വിശ്വസിക്കാതെ പുതിയ തിരിച്ചറിയൽ സൃഷ്ടിക്കും.

## ഉപയോഗം

താഴെയുള്ള ഉദാഹരണം `examples/cookie.rs`-നോട് അനുരൂപമാണ്.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ഡിസ്ട്രിബ്യൂട്ടർ പ്രദർശനം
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

സൃഷ്ടിക്കുന്ന ഡിസ്ട്രിബ്യൂട്ടർ `Ext<DeviceId>` ഉപയോഗിച്ച് മൂല്യം ബിസിനസ് ഫങ്ഷനുകൾക്ക് നൽകുന്നു; `Ext` എക്സ്ട്രാക്ടറിലേക്ക് ഡീറഫറൻസ് ചെയ്യും:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ഇന്റർഫേസുകൾ

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, `with_tld_level`; `hio_srv::Layer` നടപ്പിലാക്കുന്നു.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, `fixed`; പേര് നിയമവിരുദ്ധമാണെങ്കിൽ `CookieErr::BadDomain` തിരികെ നൽകും.
- `CookieErr`: പേരോ ഡൊമെയ്നോ നിയമവിരുദ്ധമാണ്, അല്ലെങ്കിൽ സ്വയമേവ മുഖ്യ ഡൊമെയ്നിന്റെ ടാഗുകളുടെ എണ്ണം 2-ൽ കുറവാണ്.
- `DeviceId`: `bin`, `as_b64`, `is_new`, `is_renew`; `Extract` നടപ്പിലാക്കുന്നു.
- `DEVICE_ID_LEN`: യഥാർഥ തിരിച്ചറിയലിന്റെ ബൈറ്റ് നീളം.
