[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Förenklad kinesiska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Verifieringskodens återförsöks-credentialextraherare för [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Efter att anropet har returnerat verifieringskodens status placerar webbläsaren verifieringscredentialet i `c`-headern och försöker igen. Extraheraren avkodar headern till en `CaptchaToken`, och RPC-kärnan behöver inte känna till detta affärsfält.

## Huvudfunktioner

- Avkodar `c`-headern som base64url utan utfyllnad; avvisar utfyllnadstecken, främmande tecken och nollskilda slutbitar.
- Saknar headern extraheras en tom markör; om headern finns men är tom eller ogiltig returneras `State::ArgsInvalid`, vilket gör att de två fallen kan skiljas åt.
- `require` returnerar `State::Captcha` när inget credential finns; detta felstatus kan med `?` omvandlas till valfritt affärsresultat.
- `CAPTCHA_HEADER` anger headerns namn, vilket underlättar användning i CORS `allow_header` och vid testning.

## Användning

Följande exempel motsvarar `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrationsdistributör
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Affärsfunktion: vidarebefordra credential med `?`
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

Den genererade distributören överlämnar credential till affärsfunktionen som `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

När du monterar `hio_srv_mw::Cors`, använd `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` för att släppa igenom återförsönsförfrågningsheadern.

## Gränssnitt

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` och `require`; implementerar `Extract`.
- `CAPTCHA_HEADER`: namn på förfrågningsheadern.
