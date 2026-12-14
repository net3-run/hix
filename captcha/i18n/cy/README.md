[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Saesneg](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Tsieineiddiedd Syml](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Derbyniwr credyd ailgeisio cadarnhad o [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Ar ôl i alwad ddychwelyd cyflwr y cadarnhad, mae'r porwr yn rhoi'r credyd cadarnhad yn y penod `c` ac yn ailgeisio. Mae'r derbyniwr yn ddehongli'r penod hwnnw'n `CaptchaToken`, heb orfod i gwrn RPC adnabod y maes busnes hwn.

## Prif nodweddion

- Mae'n ddehongli'r penod `c` fel base64url heb atodiad, gan wrthod atodiad, cymeriadau anghywir a bitiau terfynol nad ydynt yn sero.
- Pan fydd y penod ar goll, mae'n dynnodi nodwedd wag; pan fydd y penod yn bodoli ond yn wag neu'n anghyfreithlon, mae'n dychwelyd `State::ArgsInvalid`, gan allu gwahaniaethu rhwng y ddau achos.
- Pan nad oes credyd ar gael, mae `require` yn dychwelyd `State::Captcha`; gellir troi'r camgymeriad cyflwr hwn i unrhyw ganlyniad busnes gan ddefnyddio `?`.
- Mae `CAPTCHA_HEADER` yn rhoi enw'r penod, sy'n hwyluso defnydd `allow_header` mewn CORS a thystio.

## Defnydd

Mae'r enghraifft isod yn cyfateb i `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dosbarthwr arddangos
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Swyddogaeth fusnes: trosglwyddo credydau gyda `?`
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

Mae'r dosbarthwr a gynhyrchir yn pasio'r credydau i'r swyddogaeth fusnes fel `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Pan fyddwch yn gosod `hio_srv_mw::Cors`, defnyddiwch `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` i ganiatáu penodau ceisiadau ailgeisio.

## Rhyngwyneb

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` a `require`; mae'n gweithredu `Extract`.
- `CAPTCHA_HEADER`: enw'r penod gofyniad.
