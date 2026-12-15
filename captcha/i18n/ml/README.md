[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![ലൈസൻസ്](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ഇംഗ്ലീഷ്](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ചുരുക്കിയ ചൈനീസ്](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-നുള്ള കാപ്ച്ച പുനർപരീക്ഷണ ക്രെഡൻഷ്യൽ എക്സ്ട്രാക്ടർ.

ഒരു കോൾ കാപ്ച്ച സ്ഥിതി തിരികെ നൽകിയ ശേഷം, ബ്രൗസർ `c` ഹെഡറിലെ സ്ഥിരീകരണ ക്രെഡൻഷ്യൽ ഉപയോഗിച്ച് പുനർപരീക്ഷണം നടത്തുന്നു. എക്സ്ട്രാക്ടർ ആ ഹെഡർ ഒരു `CaptchaToken` ആയി ഡീകോഡ് ചെയ്യുന്നു; അതിനാൽ RPC കേർണലിന് ഈ ബിസിനസ് ഫീൽഡിനെക്കുറിച്ച് അറിയേണ്ടതില്ല.

## പ്രധാന സവിശേഷതകൾ

- `c` ഹെഡർ പാഡ് ചെയ്യാത്ത base64url ആയി ഡീകോഡ് ചെയ്യുന്നു; പാഡിങ്ങും അപരിചിത അക്ഷരങ്ങളും പൂജ്യമല്ലാത്ത അവസാന ബിറ്റുകളും നിരസിക്കുന്നു.
- ഹെഡർ ഇല്ലെങ്കിൽ എക്സ്ട്രാക്ഷൻ ഒരു none മാർക്കർ നൽകുന്നു; ഹെഡർ ഉണ്ടെങ്കിലും ശൂന്യമോ രൂപ തെറ്റോ ആണെങ്കിൽ `State::ArgsInvalid` തിരികെ നൽകുന്നു — ഈ രണ്ട് സാഹചര്യങ്ങളും വേർതിരിച്ചറിയാനാകും.
- ക്രെഡൻഷ്യൽ ഇല്ലെങ്കിൽ `require` `State::Captcha` തിരികെ നൽകുന്നു; ഈ സ്ഥിതിപ്പിഴ `?` ഉപയോഗിച്ച് ഏതെങ്കിലും ബിസിനസ് ഫലമായി പരിവർത്തനം ചെയ്യാം.
- `CAPTCHA_HEADER` CORS-ലെ `allow_header`-ഉം ടെസ്റ്റുകളിലും ഉപയോഗിക്കാവുന്ന ഹെഡർ പേര് നൽകുന്നു.

## ഉപയോഗം

താഴെയുള്ള ഉദാഹരണങ്ങൾ `examples/captcha.rs`-നോട് അനുരൂപമാണ്.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ഡെമോ ഡിസ്പാച്ചർ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ബിസിനസ് ഫങ്ഷൻ: `?` വഴി ക്രെഡൻഷ്യൽ കൈമാറുക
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

ജനറേറ്റ് ചെയ്ത ഡിസ്പാച്ചർ `Ext<CaptchaToken>` വഴി ക്രെഡൻഷ്യൽ ബിസിനസ് ഫങ്ഷനിലേക്ക് കൈമാറുന്നു:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` മൗണ്ടിംഗ് ചെയ്യുമ്പോൾ, റീട്രൈ റിക്കസ്റ്റ് ഹെഡർ അനുവദിക്കാനായി `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ഉപയോഗിക്കുക.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, `require`; `Extract` implement ചെയ്യുന്നു.
- `CAPTCHA_HEADER`: റിക്കസ്റ്റ് ഹെഡറിന്റെ പേര്.
