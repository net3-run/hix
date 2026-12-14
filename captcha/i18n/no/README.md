[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Uttrekker for gjenprøvsbevis for verifiseringskode i [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Etter at anropet har returnert verifiseringskodestatus, legger nettleseren beviset i `c`-hodet og prøver på nytt. Uttrekkeren avkoder hodet til en `CaptchaToken`, slik at RPC-kjernen ikke trenger å kjenne til dette forretningsfeltet.

## Hovedegenskaper

- Avkoder `c`-hodet som base64url uten utfylling og avviser utfylling, fremmede tegn og ikke-null-biter i siste byte.
- Hvis hodet mangler, uttrekkes et tomt merke. Hvis hodet finnes, men er tomt eller ugyldig, returneres `State::ArgsInvalid`. De to tilfellene kan skilles fra hverandre.
- Ved manglende bevis returnerer `require` `State::Captcha`. Denne tilstandsfeilen kan konverteres til et vilkårlig forretningsresultat med `?`.
- `CAPTCHA_HEADER` angir hodenavnet, noe som forenkler bruken av `allow_header` i CORS og i tester.

## Bruk

Følgende eksempel svarer til `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demoavsender
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Forretningsfunksjon: videreformidl beviset med `?`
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

Den genererte avsenderen videreformidler beviset til forretningsfunksjonen som `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Når du monterer `hio_srv_mw::Cors`, bruker du `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` for å tillate gjenprøvens forespørselshode.

## Grensesnitt

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` og `require`; implementerer `Extract`.
- `CAPTCHA_HEADER`: Hodenavn for forespørselen.
