[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Beurla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Sìneach Shìmplidh](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Tagraiche dearbhaidh ath-dheuchainn CAPTCHA airson [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

An dèidh don ghairm staid an CAPTCHA a thoirt air ais, cuiridh a' bhrabhsair an dearbhadh gu ceann `c` agus nì e ath-dheuchainn. Bidh an tagraiche a' de-chòdachadh a' cheannaich sin gu `CaptchaToken`, chan fheum cridhe RPC an raon gnìomhachais seo aithneachadh.

## Prìomh fheartan

- De-chòdaich ceann `c` mar base64url gun lìonadh, agus diùlt lìonadh, caractaran eadar-dhealaichte agus bitichean deireannach nach eil neoni.
- Mura h-eil an ceann ann, thèid comharra falamh a tharraing; ma tha e ann ach falamh no mì-laghail, thèid `State::ArgsInvalid` a thoirt air ais, agus faodar an dà chùis aithneachadh bho chèile.
- Ma tha `require` gun dearbhadh ann, thèid `State::Captcha` a thoirt air ais; faodar mearachd na staid seo a thionndadh gu toradh gnìomhachais sam bith le `?`.
- Tha `CAPTCHA_HEADER` a' toirt seachad ainm a' cheannaich, rud a tha feumail airson `allow_header` ann an CORS agus airson deuchainnean.

## Cleachdadh

Tha na h-eisimpleirean a leanas a' freagairt ri `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dìstribhuidear taisbeanaidh
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Gnìomh gnìomhachais: cuir an dearbhadh troimhe le `?`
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

Tha an dìstribhuidear a chaidh a chruthachadh a' toirt an dearbhaidh don ghnìomh gnìomhachais mar `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Nuair a chuireas tu `hio_srv_mw::Cors` air dòigh, cleachd `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` gus ceann an ath-dheuchainn a cheadachadh.

## Eadar-aghaidh

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` agus `require`; a' coileanadh `Extract`.
- `CAPTCHA_HEADER`: ainm a' cheannaich iarrtais.
