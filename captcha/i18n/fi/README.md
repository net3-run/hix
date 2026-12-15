[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![lisenssi](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englanti](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Yksinkertaistettu kiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Captcha-uudelleenyrityksen todennustietojen poimija [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) -rajapinnalle.

Kun kutsu palauttaa captcha-tilan, selain yrittää uudelleen käyttäen `c`-otsakkeessa olevaa todennustietoa. Poimija purkaa otsakkeen `CaptchaToken`-arvoksi, joten RPC-ydin ei tarvitse tietää tästä liiketoimintakentästä.

## Ydinominaisuudet

- Purkaa `c`-otsakkeen täydentämättömänä base64url-koodattuna, hyläten täydennykset, vieraat merkit ja nollasta poikkeavat loppubitit.
- Kun otsake puuttuu, poiminta tuottaa ei-arvon; kun otsake on läsnä mutta tyhjä tai virheellisesti muotoiltu, se palauttaa `State::ArgsInvalid` — nämä kaksi tapausta voidaan erottaa toisistaan.
- `require` palauttaa `State::Captcha`, kun todennustietoa ei ole; tämä tilavirhe voidaan muuntaa millään tahansa liiketoimintatuloksella `?`-operaattorin avulla.
- `CAPTCHA_HEADER` tarjoaa otsakkeen nimen CORS:n `allow_header`-käyttöön ja testeihin.

## Käyttö

Alla olevat esimerkit vastaavat tiedostoa `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Esimerkin ohjain
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Liiketoimintafunktio: välitä todennustieto `?`-operaattorilla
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

Generoitu ohjain välittää todennustiedon liiketoimintafunktiolle `Ext<CaptchaToken>`-tyypin kautta:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kun asennat `hio_srv_mw::Cors`-moduulia, käytä `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` sallimaan toistopyynnön otsakeen.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ja `require`; toteuttaa `Extract`.
- `CAPTCHA_HEADER`: pyynnön otsakkeen nimi.
