[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ലളിത ചൈനീസ്](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ന്റെ ക്യാപ്ച്ച പുനരാവർത്തന ക്രെഡൻഷ്യൽ എക്സ്ട്രാക്ടർ.

ക്യാപ്ച്ച സ്റ്റേറ്റ് തിരികെ നൽകുന്ന കോൾ നടത്തിയ ശേഷം, ബ്രൗസർ സ്ഥിരീകരണ ക്രെഡൻഷ്യൽ `c` ഹെഡറിൽ വെച്ച് പുനരാവർത്തനം നടത്തുന്നു. എക്സ്ട്രാക്ടർ ഈ ഹെഡർ `CaptchaToken` ആയി ഡീകോഡ് ചെയ്യുന്നതിനാൽ, RPC കേർണലിന് ഈ ബിസിനസ് ഫീൽഡ് അറിയേണ്ടതില്ല.

## പ്രധാന സവിശേഷതകൾ

- `c` ഹെഡർ പാഡിംഗ് ഇല്ലാത്ത base64url പ്രകാരം ഡീകോഡ് ചെയ്യുന്നു; പാഡിംഗ്, അന്യ അക്ഷരങ്ങളും പൂജ്യമല്ലാത്ത അവസാന ബിറ്റുകളും നിരസിക്കുന്നു.
- ഈ ഹെഡർ ലഭ്യമല്ലെങ്കിൽ ഒഴിഞ്ഞ ടോക്കൺ എക്സ്ട്രാക്ട് ചെയ്യുന്നു; ഹെഡർ നിലവിലുണ്ടെങ്കിലും അത് ഒഴിഞ്ഞതോ അസാധുവോ ആണെങ്കിൽ `State::ArgsInvalid` തിരികെ നൽകുന്നു. ഈ രണ്ട് സാഹചര്യങ്ങളും വേർതിരിച്ചറിയാനാകും.
- ക്രെഡൻഷ്യൽ ലഭ്യമല്ലെങ്കിൽ `require` `State::Captcha` തിരികെ നൽകുന്നു; ഈ സ്റ്റേറ്റ് എററിനെ `?` ഉപയോഗിച്ച് ഏതെങ്കിലും ബിസിനസ് ഫലമായി പരിവർത്തനം ചെയ്യാം.
- `CAPTCHA_HEADER` ഹെഡറിന്റെ പേര് നൽകുന്നു; ഇത് CORS-യിലെ `allow_header`-നും പരീക്ഷണങ്ങൾക്കും സൗകര്യപ്രദമാണ്.

## ഉപയോഗം

താഴെയുള്ള ഉദാഹരണം `examples/captcha.rs`-നോട് അനുരൂപമാണ്.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ഡിസ്പാച്ചർ ഡെമോ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ബിസിനസ് ഫങ്ഷൻ: `?` ഉപയോഗിച്ച് ക്രെഡൻഷ്യൽ പരോക്ഷമായി കൈമാറുക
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

ഉരുവായ ഡിസ്പാച്ചർ `Ext<CaptchaToken>` ഉപയോഗിച്ച് ക്രെഡൻഷ്യൽ ബിസിനസ് ഫങ്ഷന് കൈമാറുന്നു:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` മൗണ്ട് ചെയ്യുമ്പോൾ, പുനരാവർത്തന റിക്വസ്റ്റ് ഹെഡർ അനുവദിക്കാൻ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ഉപയോഗിക്കുക.

## ഇന്റർഫേസ്

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, `require` എന്നിവ; `Extract` നടപ്പിലാക്കുന്നു.
- `CAPTCHA_HEADER`: റിക്വസ്റ്റ് ഹെഡറിന്റെ പേര്.
