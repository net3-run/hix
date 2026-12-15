[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![ലൈസൻസ്](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ഇംഗ്ലീഷ്](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ചുരുക്കിച്ചൈനീസ്](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-യ്ക്കായുള്ള ഉപകരണ കുക്കി മിഡിൽവെയറും `DeviceId` എക്സ്ട്രാക്ടറും.

ലോഗിൻ ചെയ്യാതെയും ഒരു ഉപകരണത്തിന് സ്ഥിരതയുള്ള യാദൃച്ഛിക തിരിച്ചറിയൽ ലഭിക്കുന്നു. മിഡിൽവെയർ റൂട്ടിങ്ങിന് മുമ്പ് തിരിച്ചറിയൽ നിർണ്ണയിക്കുകയും, പുറപ്പെടുവിച്ച തീയതി പുതുക്കൽ ഇടവേള കവിയുമ്പോൾ അത് പുനർപുറപ്പെടുവിക്കുകയും, എക്സ്ട്രാക്ടർ വായിക്കാൻ ഫലം റിക്വസ്റ്റ് ആട്രിബ്യൂട്ടുകളിൽ എഴുതുകയും ചെയ്യുന്നു.

## പ്രധാന സവിശേഷതകൾ

- ഒരൊറ്റ `i` കുക്കിയാണ് ഉപയോഗിക്കുന്നത്; അതിന്റെ മൂല്യം 16-ബൈറ്റ് തിരിച്ചറിയലിന്റെ പാഡ് ചെയ്യാത്ത base64url എൻകോഡിങ്ങിന് ശേഷം 3-ബൈറ്റ് പുറപ്പെടുവിച്ച തീയതി എന്നിവയാണ്, ഇടയിൽ വേർതിരിവൊന്നുമില്ല. മൂല്യം എല്ലായ്പ്പോഴും 26 അക്ഷരങ്ങളാണ്; പുതുക്കലിന്റെപ്പോഴും തിരിച്ചറിയലിന്റെ പ്രീഫിക്സ് മാറ്റമില്ലാതെ നിലനിൽക്കുന്നതിനാൽ എഡ്ജ് പ്രോക്സികൾക്ക് ഒരു ഉപകരണത്തെ അതേ ബാക്കൻഡുമായി പിൻ ചെയ്യാൻ സാധിക്കും.
- കാണാത്തതോ അസാധുവായതോ ആയ തിരിച്ചറിയൽ യാദൃച്ഛിക ബൈറ്റുകളാൽ പകരംവെക്കുന്നു. കാണാത്തതോ കേടായതോ ആയ പുറപ്പെടുവിച്ച തീയതി തിരിച്ചറിയൽ സംരക്ഷിക്കുകയും പുനർപുറപ്പെടുവിക്കൽ മാത്രം പ്രേരിപ്പിക്കുകയും ചെയ്യുന്നു; അവസാനഭാഗത്തെ കേട് തിരിച്ചറിയൽ നഷ്ടപ്പെടുത്തില്ല.
- കുക്കിക്ക് 400 ദിവസത്തെ സാധുതാകാലയളവുണ്ട്; `HttpOnly`, `Secure`, `Path=/`, `Partitioned` എന്നിവയും ഉൾപ്പെടുന്നു. പുതുക്കൽ ഇടവേളയ്ക്കുള്ളിൽ റെസ്പോൺസ് ഹെഡറുകൾ എഴുതാതെതന്നെ അത് പുനഃപ്രയോജനപ്പെടുത്തുന്നു.
- ഡൊമെയ്ൻ നയം സ്വയംകൃത eTLD+1, സ്ഥിരീകരിച്ച സ്ഥിര ഡൊമെയ്ൻ, ഹോസ്റ്റ്-മാത്രം എന്നിവ പിന്തുണയ്ക്കുന്നു.
- `DeviceId` `hio_api_core::Extract` നടപ്പിലാക്കുകയും `Ctx::attr` വഴി തിരിച്ച

## ഉപയോഗം

താഴെ നൽകിയിരിക്കുന്ന ഉദാഹരണം `examples/cookie.rs`-നോട് അനുസൃതമാണ്.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ഡെമോ ഡിസ്പാച്ചർ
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

ജനിപ്പിച്ച ഡിസ്പാച്ചർ `Ext<DeviceId>` വഴി മൂല്യം ബിസിനസ് ഫംഗ്ഷനിലേക്ക് കൈമാറുന്നു; `Ext` എക്സ്ട്രാക്ടറിലേക്ക് ഡീറഫറൻസ് ചെയ്യുന്നു:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, `with_tld_level`; `hio_srv::Layer` നടപ്പിലാക്കുന്നു.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, `fixed`; പേര് അസാധുവായാൽ `CookieErr::BadDomain` തിരികെ നൽകുന്നു.
- `CookieErr`: പേരോ ഡൊമെയ്നോ അസാധുവായാലോ, ഓട്ടോമാറ്റിക് eTLD+1-ന് 2-ൽ കുറവ് ലേബലുകളുണ്ടായാലോ ഉയരുന്നു.
- `DeviceId`: `bin`, `as_b64`, `is_new`, `is_renew`; `Extract` നടപ്പിലാക്കുന്നു.
- `DEVICE_ID_LEN`: റാവ് ഐഡന്റിഫയറിന്റെ ബൈറ്റ് ദൈർഘ്യം.
