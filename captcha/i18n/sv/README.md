[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![licens](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Förenklad kinesiska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extraherare för verifieringsuppgifter vid omläggning av captcha för [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

När ett anrop returnerar en captcha-status försöker webbläsaren igen med verifieringsuppgifterna i `c`-headern. Extraheraren avkodar headern till en `CaptchaToken`, så att RPC-kärnan inte behöver känna till detta affärsområde.

## Kärnfunktioner

- Avkodar `c`-headern som obuffrad base64url och avvisar fyllnadsbetecken, främmande tecken samt nollskilda avslutande bitar.
- När headern saknas ger extraheringen en ingen-markör; när headern finns men är tom eller felaktigt formaterad returneras `State::ArgsInvalid` — de två fallen kan skiljas åt.
- `require` returnerar `State::Captcha` när inga verifieringsuppgifter finns; detta statusfel kan konverteras till vilket affärsresultat som helst via `?`.
- `CAPTCHA_HEADER` tillhandahåller headernamnet för användning med CORS `allow_header` och i tester.

## Användning

Exemplen nedan motsvarar `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrationsdispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Affärsfunktion: skicka vidare verifieringsuppgifterna via `?`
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

Den genererade dispatchern överlämnar verifieringsuppgifterna till affärsfunktionen via `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

När du monterar `hio_srv_mw::Cors`, använd `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` för att tillåta återförsökets förfrågningsrubrik.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` och `require`; implementerar `Extract`.
- `CAPTCHA_HEADER`: namnet på förfrågningsrubriken.
