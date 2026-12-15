[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Béarla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Sínis Shimpliúcháin](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Meánbhanda fíochán gléas agus bainteoir `DeviceId` do [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Faigheann gléas aitheantas randamach seasta fiú gan logáil isteach. Réitíonn an meánbhanda an t-aitheantas sula nglacann sé rútaíocht, ath-eisiann é nuair a sháraíonn an dáta eisiúna an t-idirbhliain athnuachana, agus scríobhann sé an toradh isteach i ngnéithe an iarratais chun go léifidh an bainteoir é.

## Príomhghnéithe

- Úsáidtear aon fíochán `i` amháin, ar a bhfuil luach i gcódú base64url gan líneáil d'aitheantas 16-bhearta, ar a leanann dáta eisiúna 3-bhearta, gan aon scaradh. Tá an luach 26 carachtar i gcónaí; fanann réamhábhar an aitheantais gan athrú ag athnuachan, rud a ligeann do thrasghiniúintí imeallacha gléas a ghreamú leis an gcúlpháirtí céanna.
- Ionadaítear aitheantas atá in easnamh nó neamhbhailí le bearta randamacha. Coinníonn dáta eisiúna atá in easnamh nó millte an t-aitheantas agus ní spreagtar ach ath-eisiúint; ní chailleann millteanacht sa chuid dheireanach an t-aitheantas.
- Tá bailíocht 400 lá ag an bhfíochán le `HttpOnly`, `Secure`, `Path=/`, agus `Partitioned`. Laistigh den idirbhliain athnuachana, athúsáidtear é gan ceannteidil fhreagartha a scríobh.
- Tacaíonn beartas an dhaimh le eTLD+1 uathoibríoch, domhan seasta bailíodh, agus host-amháin.
- Cuireann `DeviceId` `hio_api_core::Extract` chun feidhme, ag léamh an aitheantais agus na mbratach trí `Ctx::attr`; nuair nach bhfuil an meánbhanda suiteáilte, gineadh aitheantas nua agus ní chredhtar fíocháin a chuir an t-úsáideoir ar fáil.

## Úsáid

Freagraíonn an sampla seo a leanas do `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dílseoir taispeántais
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

Cuireann an díriú a ghintear an luach chuig an fheidhm ghnó trí `Ext<DeviceId>`; déantar `Ext` a dhíthagaradh go dtí an tarraingtóir:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, agus `with_tld_level`; cuireann sé `hio_srv::Layer` i bhfeidhm.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, agus `fixed`; tugann sé `CookieErr::BadDomain` ar ais nuair nach bhfuil an t-ainm bailí.
- `CookieErr`: ardaithe nuair nach bhfuil an t-ainm nó an suanach bailí, nó nuair go bhfuil níos lú ná 2 lipéad ag an eTLD+1 uathoibríoch.
- `DeviceId`: `bin`, `as_b64`, `is_new`, agus `is_renew`; cuireann sé `Extract` i bhfeidhm.
- `DEVICE_ID_LEN`: fad na n-éicéadtaí den t-aitheantóir bunúsach.
