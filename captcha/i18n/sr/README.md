[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Jednostavni kineski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Izvlačivač kredencijala za ponovni pokušaj CAPTCHA-e iz [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nakon što poziv vrati status CAPTCHA-e, pregledač ponovo šalje zahtev sa kredencijalom za potvrdu u zaglavlju `c`. Izvlačivač dekodira to zaglavlje u `CaptchaToken`, pa RPC jezgro ne mora da razume ovo poslovno polje.

## Ključne karakteristike

- Dekodira zaglavlje `c` pomoću base64url bez dopune, odbijajući dopunu, strane znakove i ne-nulte završne bitove.
- Ako zaglavlje nedostaje, izvlači praznu oznaku; ako postoji, ali je prazno ili neispravno, vraća `State::ArgsInvalid`, pa se ta dva slučaja mogu razlikovati.
- `require` vraća `State::Captcha` kada kredencijal ne postoji, a tu grešku se pomoću `?` može pretvoriti u bilo koji poslovni rezultat.
- `CAPTCHA_HEADER` navodi ime zaglavlja, što olakšava upotrebu u CORS-ovom `allow_header` i testiranju.

## Upotreba

Sledeći primer odgovara datoteci `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstracioni distributer
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Poslovna funkcija: prosleđuje kredencijal pomoću `?`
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

Generisani distributer prosleđuje kredencijal poslovnoj funkciji kao `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Prilikom montiranja `hio_srv_mw::Cors` koristite `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` da biste dozvolili zaglavlje za ponovni pokušaj.

## Interfejs

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` i `require`; implementira `Extract`.
- `CAPTCHA_HEADER`: ime zahtevnog zaglavlja.
