[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglise keel](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Lihtsustatud hiina keel](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) CAPTCHA-i taaskatse tõendite ekstraaktor.

Pärast CAPTCHA-i staatuse tagastamist paigutab brauser tõendit `c` päisesse taaskatseks. Ekstraaktor dekodeerib selle päise `CaptchaToken`-iks; RPC-kerel pole vaja seda äripõhist välja tundma õppida.

## Põhilised omadused

- Dekodeerib `c` päise täitmata base64url-i, lükkab tagasi täitmise, võõrad märgid ja nullist erinevad lõpubitid.
- Kui päis puudub, ekstraakteeritakse tühi märgis; kui päis on olemas, kuid tühi või ebaseaduslik, tagastatakse `State::ArgsInvalid` — need kaks juhtu on eristatavad.
- `require` tagastab `State::Captcha`, kui tõend puudub; selle oleku vea saab `?` abil teisendada mis tahes äritulemuseks.
- `CAPTCHA_HEADER` annab päise nime, hõlbustades CORS-i `allow_header`-i ja testide kasutamist.

## Kasutamine

Järgmised näited vastavad failile `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Näidisjaotur
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Ärifunktsioon: edastab tõendid läbi `?`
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

Loodud jaotur edastab tõendid ärifunktsioonile vormis `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kui paigaldate `hio_srv_mw::Cors`, kasutage `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, et lubada taaskatse päise.

## Liides

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ja `require`; rakendab `Extract`.
- `CAPTCHA_HEADER`: päise nimi.
