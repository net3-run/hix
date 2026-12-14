[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Vereenvoudigd Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

De extractor voor het captcha-herhalingsbewijs van [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Na de retour van de captcha-status plaatst de browser het verificatiebewijs in de `c`-header en probeert opnieuw. De extractor decodeert deze header naar `CaptchaToken`; de RPC-kernel hoeft dit bedrijfsveld niet te kennen.

## Kernkenmerken

- Decodeert de `c`-header als base64url zonder opvulling; weigert opvulling, afwijkende tekens en niet-nul bits aan het einde.
- Ontbreekt de header, dan wordt een lege marker geëxtraheerd; bestaat de header maar is deze leeg of ongeldig, dan wordt `State::ArgsInvalid` geretourneerd. Deze twee gevallen zijn van elkaar te onderscheiden.
- `require` retourneert `State::Captcha` wanneer er geen bewijs aanwezig is; deze foutstatus kan met `?` worden omgezet naar elk willekeurig bedrijfsresultaat.
- `CAPTCHA_HEADER` geeft de headernaam, handig voor `allow_header` bij CORS en voor tests.

## Gebruik

De onderstaande voorbeelden komen overeen met `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Voorbeeld-dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Bedrijfsfunctie: bewijs doorgeven met `?`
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

De gegenereerde dispatcher geeft het bewijs via `Ext<CaptchaToken>` aan de bedrijfsfunctie:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Bij het koppelen van `hio_srv_mw::Cors` gebruik je `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` om de herhalingsverzoek-header toe te staan.

## Interface

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` en `require`; implementeert `Extract`.
- `CAPTCHA_HEADER`: de naam van de verzoek-header.
