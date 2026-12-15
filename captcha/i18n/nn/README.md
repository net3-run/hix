[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![lisens](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![forenkla kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Uttrekkaren for captcha-gjenbruksinformasjon for [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Når eit anrop returnerer ein captcha-status, prøver nettlesaren på nytt med verifiseringsinformasjonen i `c`-hovudet. Uttrekkaren avkodar dette hovudet til ein `CaptchaToken`, slik at RPC-kjernen ikkje treng å kjenne til dette forretningsfeltet.

## Hovudfunksjonar

- Avkodar `c`-hovudet som base64url utan utfylling, og avviser utfyllingsteikn, fremmede teikn og ikkje-null sluttbitar.
- Når hovudet manglar, gjev uttrekkinga ein ingen-markør; når hovudet er til stades, men tomt eller feilformatera, returnerer det `State::ArgsInvalid` — dei to tilfella er skiljlege.
- `require` returnerer `State::Captcha` når det ikkje finst nokon verifiseringsinformasjon; denne statusfeilen kan omformast til eit valfritt forretningsresultat via `?`.
- `CAPTCHA_HEADER` gjev hovudnamnet som kan brukast med CORS `allow_header` og i testar.

## Bruk

Dømea nedanfor svarar til `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Forretningsfunksjon: send verifiseringsinformasjonen vidare via `?`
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

Den genererte dispatcheren handsar verifiseringsinformasjonen til forretningsfunksjonen via `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Når ein monterer `hio_srv_mw::Cors`, bruk `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` for å tillate overskrifta for gjenforsøksforespurnaden.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` og `require`; implementerer `Extract`.
- `CAPTCHA_HEADER`: namnet på forespørselsoverskrifta.
