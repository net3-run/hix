[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Pojednostavljeni kineski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Izvlačitelj vjerodajnice za ponovni pokušaj CAPTCHA-e za [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nakon što poziv vrati status CAPTCHA-e, preglednik ponavlja poziv s vjerodajnicom za provjeru u zaglavlju `c`. Izvlačitelj dekodira to zaglavlje u `CaptchaToken`, pa jezgra RPC-a ne mora biti upoznata s tim poslovnim poljem.

## Osnovne značajke

- Dekodira zaglavlje `c` kao base64url bez ispunjenja, odbijajući ispunjenje, strana znakova i završne bite različite od nule.
- Ako zaglavlje nedostaje, izvlačenje vraća oznaku `none`; ako je zaglavlje prisutno, ali prazno ili neispravno, vraća `State::ArgsInvalid` — ta se dva slučaja mogu razlikovati.
- `require` vraća `State::Captcha` kada vjerodajnica nije prisutna; ta se pogreška u statusu može pretvoriti u bilo koji poslovni rezultat putem `?`.
- `CAPTCHA_HEADER` pruža naziv zaglavlja za uporabu s CORS-ovim `allow_header` i u testovima.

## Uporaba

Donji primjeri odgovaraju datoteci `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo raspodjelnik
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Poslovna funkcija: proslijedi vjerodajnicu putem `?`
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

Generirani raspodjelnik prenosi vjerodajnicu poslovnoj funkciji putem `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Pri postavljanju `hio_srv_mw::Cors`, koristite `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` za dopuštenje zaglavlja ponovnog zahtjeva.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` i `require`; implementira `Extract`.
- `CAPTCHA_HEADER`: naziv zaglavlja zahtjeva.
