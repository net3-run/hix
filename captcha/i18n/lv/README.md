[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angļu valoda](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Vienkāršā ķīniešu valoda](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) CAPTCHA atkārtota mēģinājuma identifikācijas datu izguvējs.

Pēc tam, kad izsaukums atgriež CAPTCHA statusu, pārlūkprogramma ievieto identifikācijas datus galvenē `c` un atkārto pieprasījumu. Izguvējs šo galveni dekodē par `CaptchaToken`; RPC kodolam nav jāpārzina šis lietojuma lauks.

## Galvenās īpašības

- Galveni `c` dekodē kā bezpapildinājuma base64url, noraidot papildinājumus, svešus simbolus un nullei nēsošas beigu bitus.
- Ja galvene nav pieejama, izņemšana dod tukšu marķieri; ja galvene pastāv, bet ir tukša vai nederīga, tiek atgriezts `State::ArgsInvalid`. Šos divus gadījumus var nošķirt.
- `require` atgriež `State::Captcha`, ja identifikācijas dati nav pieejami; šo stāvokļa kļūdu ar `?` var pārvērst jebkurā lietojuma rezultātā.
- `CAPTCHA_HEADER` norāda galvenes nosaukumu, kas ir ērti CORS `allow_header` un testēšanai.

## Lietošana

Turpmāk dotais piemērs atbilst `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrācijas izplatītājs
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Lietojuma funkcija: identifikācijas dati tiek caurlaisti ar `?`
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

Ģenerētais izplatītājs nodod identifikācijas datus lietojuma funkcijai caur `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Pievienojot `hio_srv_mw::Cors`, izmantojiet `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, lai atļautu atkārtota mēģinājuma galveni.

## Saskarne

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` un `require`; īsteno `Extract`.
- `CAPTCHA_HEADER`: pieprasījuma galvenes nosaukums.
