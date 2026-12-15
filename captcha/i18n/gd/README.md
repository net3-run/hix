[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![cead-laidis](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Beurla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Sìonis Shìmplidh](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

An tarraingear creideas ath-iarraidh captcha airson [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

An dèidh dha gairm staid captcha a thilleadh, ath-iarras am brùstar leis an chreideas dearbhadh san earrann `c`. Thuga an tarraingear an earrann sin a-steach mar `CaptchaToken`, mar sin chan fheum an niùclas RPC aon eòlas sam mun raon gnìomhachais seo.

## Prìomh Fheartan

- Tha e a' toirt a-mach an earrann `c` mar base64url gun phadadh, a' dhiùrtadh padadh, caractaran cèin, agus bittichean deireannach neo-niallach.
- Nuair nach eil an earrann ann, bho tha an tarraing a' toirt a-mach comharra neo; nuair a tha an earrann ann ach fhalach no neo-chùramach, a' tilleadh `State::ArgsInvalid` — faodar na dà chùis a sgaradh.
- `require` a' tilleadh `State::Captcha` nuair nach eil creideas ann; faodar mearachd staid seo a thionndadh gu buaidh gnìomhachais sam bitt le `?`.
- `CAPTCHA_HEADER` a' toirt seachad ainm an earrainn airson a chleachdadh le CORS `allow_header` ann an deuchainnean.

## Cleachdadh

Tha na h-eisimpleidean gu h-ìosal a' freagairt ri `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Gnìomh gnìomhachais: cuir an dearbhadh tro `?`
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

Tha an dìreachadair a chaidh a ghineadh a’ toirt an dearbhadh don ghnìomh gnìomhachais tro `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Nuair a bhios tu a’ mountadh `hio_srv_mw::Cors`, cleachd `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` gus ceann-riaghailt an iarrtais ath-dhèanaimh a cheadachadh.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, agus `require`; a’ cur an gnìomh `Extract`.
- `CAPTCHA_HEADER`: ainm cheann-riaghailt an iarrtais.
