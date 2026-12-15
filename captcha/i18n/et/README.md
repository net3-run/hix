[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

CAPTCHA uuekatse tõendite väljavõtja [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) jaoks.

Pärast seda, kui funktsiooni väljakutse tagastab CAPTCHA-i oleku, katseb brauser uuesti kontrollitõendiga `c` päises. Väljavõtja dekodeerib selle päise `CaptchaToken`-iks, mistõttu ei vaja RPC-keerm teavet selle ärivaldkonna kohta.

## Põhifunktsioonid

- Dekodeerib `c` päise täitemärgita base64url kujul, lükates tagasi täitemärgid, võõrdähed ja mittenullilised lõpupidad.
- Kui päis puudub, annab väljavõtmine `None` märgi; kui päis on olemas, kuid tühi või vigase kujuga, tagastatakse `State::ArgsInvalid` — need kaks juhtu on eristatavad.
- `require` tagastab `State::Captcha`, kui tõend puudub; see olekuviga on võimalik muundada mis tahes äritulemuseks `?` abil.
- `CAPTCHA_HEADER` annab päise nime kasutamiseks CORS-i `allow_header`-is ja testides.

## Kasutamine

Allpooltoodud näited vastavad failile `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Näidisdispetšer
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Ärifunktsioon: edasta tõend `?` kaudu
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

Generitud dispetšer edastab usaldusandmed ärifunktsioonile `Ext<CaptchaToken>` kaudu:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kui paigaldate `hio_srv_mw::Cors`, kasutage `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, et lubada kordamispäringu päis.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ja `require`; rakendab `Extract`.
- `CAPTCHA_HEADER`: päringu päise nimi.
