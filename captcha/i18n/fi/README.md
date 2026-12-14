[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englanti](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Yksinkertaistettu kiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) -moduulin CAPTCHA-uudelleenyrityksen todennustokenin poimija.

Kun kutsu palauttaa CAPTCHA-tilan, selain sijoittaa todennustokenin `c`-pääliköön ja yrittää uudelleen. Poimija dekoodaa kyseisen päälikön `CaptchaToken`-arvoksi, joten RPC-ydintä ei tarvitse tuntea tätä liiketoimintakohtaista kenttää.

## Keskeiset ominaisuudet

- Dekoodaa `c`-päälikön täydentämättömänä base64url-koodauksena; hylkää täydennykset, poikkeavat merkit ja nollasta poikkeavat loppubitit.
- Jos päälikö puuttuu, poiminta palauttaa tyhjän merkin; jos päälikö on olemassa mutta tyhjä tai virheellinen, palautetaan `State::ArgsInvalid`. Nämä kaksi tapausta voidaan erottaa toisistaan.
- `require` palauttaa `State::Captcha`-tilan, jos todennustokenia ei ole; virhetila voidaan muuntaa `?`-operaattorilla minkä tahansa liiketoimintatuloksen sisään.
- `CAPTCHA_HEADER` määrittää päälikön nimen, mikä helpottaa CORS:n `allow_header`-määrittelyä ja testausta.

## Käyttö

Seuraava esimerkki vastaa tiedostoa `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Esittelyjakaja
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Liiketoimintafunktio: välitä todennustokeni läpi `?`-operaattorilla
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

Generoitu jakaja luovuttaa todennustokenin liiketoimintafunktiolle `Ext<CaptchaToken>`-muodossa:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kun liität `hio_srv_mw::Cors`-middlewaren, anna uudelleenyrityksen pyyntöpäälikölle luvallinen käyttämällä `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`.

## Rajapinnat

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ja `require`; toteuttaa `Extract`.
- `CAPTCHA_HEADER`: pyyntöpäälikön nimi.
