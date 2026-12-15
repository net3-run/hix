[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

De extractor voor de verificatiekwalificatie bij captcha-herhaling voor [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nadat een oproep een captcha-status retourneert, herhaalt de browser de oproep met de verificatiekwalificatie in de `c`-header. De extractor decodeert die header naar een `CaptchaToken`, zodat de RPC-kern geen kennis van dit zakelijke veld hoeft te hebben.

## Kernfuncties

- Decodeert de `c`-header als unpadded base64url, waarbij padding, vreemde tekens en niet-nul-afsluitende bits worden afgewezen.
- Wanneer de header ontbreekt, levert de extractie een none-marker op; wanneer de header aanwezig is maar leeg of onjuist geformatteerd, geeft het `State::ArgsInvalid` terug — de twee gevallen zijn te onderscheiden.
- `require` retourneert `State::Captcha` wanneer geen kwalificatie aanwezig is; deze statusfout kan via `?` omgezet worden naar elk zakelijk resultaat.
- `CAPTCHA_HEADER` levert de header-naam voor gebruik met CORS `allow_header` en in tests.

## Gebruik

De onderstaande voorbeelden komen overeen met `examples/captcha.rs`.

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

// Zakelijke functie: de kwalificatie doorgeven via `?`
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

De gegenereerde dispatcher overhandigt de kwalificatie aan de zakelijke functie via `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Bij het monteren van `hio_srv_mw::Cors`, gebruik `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` om de verzoekkop voor herhaling toe te staan.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` en `require`; implementeert `Extract`.
- `CAPTCHA_HEADER`: de naam van de verzoekkop.
