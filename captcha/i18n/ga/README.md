[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

An t-aiscneamh athdhéanaimh chreidiúnaithe captcha do [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Tar éis d'ghlao stádas captcha a thabhairt ar ais, déanann an brabhsálaí iarracht eile leis an gcreidiúnacht fíoraithe i gceann scríbe `c`. Déanann an t-aiscneamh an ceann scríbe sin a dhíchódú ina `CaptchaToken`, mar sin ní gá don chroí RPC a bheith ar an eolas faoin réimse gnó seo.

## Príomhghnéithe

- Díchódann sé an ceann scríbe `c` mar bhun-64url gan páidín, agus diúltaíonn sé do pháidín, do charachtair seachtracha, agus do bhiteanna deiridh nach nialas iad.
- Nuair nach bhfuil an ceann scríbe i láthair, tugann an t-aiscneamh comhartha neamhi láthair; nuair atá an ceann scríbe i láthair ach folamh nó míshoiléir, tugann sé `State::ArgsInvalid` ar ais — is féidir an dá chás a idirdhealú.
- Tugann `require` `State::Captcha` ar ais nuair nach bhfuil creidiúnacht i láthair; is féidir an earráid stádais seo a thiontú ina toradh gnó ar bith trí `?`.
- Soláthraíonn `CAPTCHA_HEADER` ainm an cheann scríbe le húsáid le `allow_header` CORS agus i dtástálacha.

## Úsáid

Is ionann na samplaí thíos agus `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dílseoir taispeána
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Feidhm ghnó: seol an creidiúnacht trí `?`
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

An seoltóir a ghintear tugann an cruthúnas don bhfeidhm ghnó tríd `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Ag ceangal `hio_srv_mw::Cors`, úsáid `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` chun ceann airgead an iarratais athchúisimh a cheadú.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, agus `require`; nílíonn `Extract`.
- `CAPTCHA_HEADER`: ainm cheann airgead an iarratais.
