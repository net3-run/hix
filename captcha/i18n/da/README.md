[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simpelkinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Ekstraktor til captcha-retry-bevis i [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Når anropet returnerer captcha-status, placerer browseren beviset i `c`-headeren og forsøger igen. Ekstraktoren afkoder headeren til `CaptchaToken`, så RPC-kernen ikke behøver at kende forretningsfeltet.

## Kernetegenskaber

- Afkoder `c`-headeren som base64url uden padding og afviser padding, udefinerede tegn og ikke-nul afsluttende bit.
- Hvis headeren mangler, udføres ekstraktion som et tomt mærke; hvis headeren findes, men er tom eller ugyldig, returneres `State::ArgsInvalid`. De to tilfælde kan skelnes fra hinanden.
- `require` returnerer `State::Captcha`, når der ikke foreligger et bevis; denne fejltilstand kan konverteres til ethvert forretningsresultat med `?`.
- `CAPTCHA_HEADER` angiver headernavnet, nemmere at bruge med CORS' `allow_header` og til testformål.

## Brug

Følgende eksempel svarer til `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-distributør
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Forretningsfunktion: videresender beviset gennemsigtigt med `?`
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

Den genererede distributør overfører beviset til forretningsfunktionen via `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Når du monterer `hio_srv_mw::Cors`, skal du bruge `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` for at tillade genindlæsningsforespørgselens header.

## Grænseflade

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` og `require`; implementerer `Extract`.
- `CAPTCHA_HEADER`: Navnet på forespørgselens header.
