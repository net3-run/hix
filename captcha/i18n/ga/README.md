[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Béarla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Sínis Shimplí](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Sníomhóir cruthúnais athdhéanaimh do thástáil CAPTCHA in [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Tar éis don ghlaoch stádas an CAPTCHA a fhilleadh, cuireann an brabhsálaí an cruthúnas bailíochta sa gceann `c` agus déanann sé iarracht arís. Déanann an sníomhóir an ceann sin a dhíchódú ina `CaptchaToken`; níl gá ag croílár an RPC an réimse gnó seo a aithint.

## Príomhthréithe

- Díchódaíonn sé an ceann `c` mar base64url gan líontán, agus diúltaíonn sé do líontán, do charachtair neamhchomhoiriúnacha agus do bhits deiridh neamh-nialasacha.
- Nuair atá an ceann in easnamh, tairgtar comhartha folamh; má tá sé ann ach folamh nó neamhbhailí, fillear `State::ArgsInvalid` ar ais, rud a ligeann idirdhealú a dhéanamh idir an dá chás.
- Fillear `State::Captcha` ag `require` nuair nach bhfuil cruthúnas ann; is féidir an earráid stádais sin a thiontú isteach i dtoradh gnó ar bith le `?`.
- Soláthraíonn `CAPTCHA_HEADER` ainm an chinn, rud a fhágann go bhfuil sé níos fusa é a úsáid in `allow_header` CORS agus i dtástálacha.

## Úsáid

Freagraíonn na samplaí seo thíos do `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dáileoir léirithe
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Feidhm ghnó: cuir an cruthúnas treas le `?`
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

Tabharfaidh an dáileoir a ghintear an cruthúnas don fheidhm ghnó mar `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Ag `hio_srv_mw::Cors` a nascadh, úsáid `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` chun an ceann iarrachta athdhéanta a cheadú.

## Comhéadan

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` agus `require`; curtha `Extract` i bhfeidhm air.
- `CAPTCHA_HEADER`: ainm an chinn iarratais.
