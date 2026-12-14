[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angleščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Poenostavljena kitajščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Izvlečevalnik poverilnic za ponovni poskus preverjanja kode iz [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Po tem, ko klic vrne stanje preverjanja kode, brskalnik v glavo `c` shrani poverilnice in poskusi znova. Izvlečevalnik to glavo dekodira v `CaptchaToken`, zato jedro RPC tega poslovnega polja ni treba poznati.

## Ključne značilnosti

- Glavo `c` dekodira kot base64url brez dopolnjevanja ter zavrne dopolnjene znake, tuje znake in ne-nilne končne bite.
- Če glava manjka, se izvleče prazna oznaka; če je glava prisotna, vendar prazna ali neveljavna, vrne `State::ArgsInvalid`, zato je mogoče ti dve situaciji razlikovati.
- `require` pri manjkajočih poverilnicah vrne `State::Captcha`; to stanje napake je mogoče s `?` pretvoriti v poljubni poslovni rezultat.
- `CAPTCHA_HEADER` navaja ime glave, kar olajša uporabo v `allow_header` za CORS in pri testiranju.

## Uporaba

Naslednji primer ustreza datoteki `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Prikaz distributerja
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Poslovna funkcija: poverilnice posreduje s `?`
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

Generirani distributer poverilnice posreduje poslovni funkciji prek `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Ob namestitvi `hio_srv_mw::Cors` z `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` dovolite glavo ponovnih poskusov.

## Vmesnik

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` in `require`; implementira `Extract`.
- `CAPTCHA_HEADER`: ime zahtevkovne glave.
