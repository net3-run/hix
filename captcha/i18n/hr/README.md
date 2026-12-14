[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Pojednostavljeni kineski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Izvlačitelj potvrde za ponovni pokušaj provjere iz [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nakon što poziv vrati status provjere, preglednik ponovno šalje zahtjev stavljajući potvrdu u zaglavlje `c`. Izvlačitelj dekodira to zaglavlje u `CaptchaToken`, pa jezgra RPC-a ne mora poznavati to poslovno polje.

## Ključne značajke

- Dekodira zaglavlje `c` kao base64url bez dopune; odbija dopunu, neispravne znakove i nultu završnu bit.
- Ako zaglavlje nedostaje, izvlačenje daje prazni označivač; ako zaglavlje postoji, ali je prazno ili nevaljano, vraća se `State::ArgsInvalid` — ta se dva slučaja mogu razlikovati.
- `require` bez potvrde vraća `State::Captcha`; tu se pogrešku stanja može pomoću `?` pretvoriti u bilo koji poslovni rezultat.
- `CAPTCHA_HEADER` navodi naziv zaglavlja, što olakšava uporabu `allow_header` u CORS-u i pri testiranju.

## Uporaba

Sljedeći primjer odgovara datoteci `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstracijski distributer
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Poslovna funkcija: prosljeđuje potvrdu pomoću `?`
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

Generirani distributer poslovnim funkcijama predaje potvrdu kao `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Prilikom postavljanja `hio_srv_mw::Cors` upotrijebite `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` kako biste dopustili zaglavlje za ponovni pokušaj.

## Sučelje

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` i `require`; implementira `Extract`.
- `CAPTCHA_HEADER`: naziv zaglavlja zahtjeva.
