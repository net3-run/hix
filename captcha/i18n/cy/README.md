[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![trwydded](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Saesneg](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chinaidd Syml](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Tynnyddiwr credensys ailgynnulliad captcha ar gyfer [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Ar ôl i alwad ddychwelyd statws captcha, mae'r porwr yn ceisio eto gyda'r credensys dilysu yn y pennawd `c`. Mae'r tynnyddiwr yn dad-codïo'r pennawd hynny i `CaptchaToken`, felly nid oes angen ymwybyddiaeth o'r maes busnes hwn gan grynell RPC.

## Nodweddion Craidd

- Dad-codïo'r pennawd `c` fel base64url heb farc, yn gwrthod marc, cymeriadau estrang, a bitiau ollog an-sero.
- Pan fo'r pennawd ar goll, mae tynnu yn cynhyrchu marc naill; pan fo'r pennawd yn bresenol ond wag neu mewn ffurf anghyffredin, mae'n dychwelyd `State::ArgsInvalid` — gellir gwahaniaethu rhwng yr ddau achos.
- Mae `require` yn dychwelyd `State::Captcha` pan na fod credensys yn bresenol; gellir troi'r gwall statws hwn i
- `CAPTCHA_HEADER` yn darparu enw'r pen ar gyfer defnyddio â `allow_header` CORS ac mewn profion.

## Defnydd

Mae'r enghreifftiau isod yn cyfateb i `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Rheolydd arddangosyn
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Swyddogaeth fusnes: pasio'r tystysgrif drwy `?`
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

Mae'r rheolydd a gynhyrchir yn rhoi'r tystysgrif i'r swyddogaeth fusnes drwy `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Wrth gosod `hio_srv_mw::Cors`, defnyddiwch `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` i ganiatáu penawd cais ailgais.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, a `require`; mae'n cyflawni `Extract`.
- `CAPTCHA_HEADER`: enw penawd y cais.
