[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![lisens](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Uttrekksmodulen for captcha-legitimasjon ved nye forsøk for [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Når et kall returnerer en captcha-status, prøver nettleseren på nytt med verifiseringslegitimasjonen i `c`-headeren. Uttrekksmodulen dekoder denne headeren til en `CaptchaToken`, slik at RPC-kjernen ikke trenger å kjenne til dette forretningsfeltet.

## Kjernefunksjoner

- Dekoder `c`-headeren som base64url uten padding, og avviser padding, fremmede tegn og avsluttende bit som ikke er null.
- Når headeren mangler, gir uttrekket en markør for ingen verdi; når headeren finnes, men er tom eller feilformatert, returneres `State::ArgsInvalid` — de to tilfellene kan skjelnes fra hverandre.
- `require` returnerer `State::Captcha` når det ikke finnes noen legitimasjon; denne statusfeilen kan konverteres til et hvilket som helst forretningsresultat via `?`.
- `CAPTCHA_HEADER` angir headernavnet til bruk med CORS `allow_header` og i tester.

## Bruk

Eksemplene nedenfor samsvarer med `examples/captcha.rs`.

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

// Forretningsfunksjon: send legitimasjonen videre via `?`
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

Den genererte dispatcheren gir legitimasjonen videre til forretningsfunksjonen via `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Når du monterer `hio_srv_mw::Cors`, bruk `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` for å tillate gjentaksforespørselshodet.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` og `require`; implementerer `Extract`.
- `CAPTCHA_HEADER`: navnet på forespørselshodet.
