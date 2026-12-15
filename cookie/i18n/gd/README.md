[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![ceadannas](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Beurlais](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Sìonais shimplichte](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Meadhan-ùir cookie an inneil agus neach-àsnaidh `DeviceId` airson [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Gheibh inneal dearbh-aithne air thuaiream seasmhach fiù's às aonais logadh a-steach. Fuasglaidh a' mheadhan-ùir an dearbh-aithne mus tèid an stiùireadh, ath-fhoillseachaidh i a' cheann-latha nuair a tha e nas sine na an t-eadar-ama ùrachaidh, agus sgrìobhaidh i an toradh ann an trèithean an iarrtais airson an neach-àsnaidh a leughadh.

## Prìomh Fheartan

- Chleachdar aon chookie `i`, le luach a tha na chòdachadh base64url gun phadadh de chomharraiche 16-baidse, air a leantainn le ceann-latha foillseachaidh 3-baidse, gun roinneadair. Tha an luach 26 caractar an-còmhnaidh; fuiricheas ro-ràdh a' chomharraiche gun atharrachadh nuair a nìthear ùrachadh, a' leigeil le prògsaidhean oir-beinne inneal a cheangal ris an aon chùl-raon.
- Ma tha an comharraiche air chall no mì-iomchaidh, thèid e a chur an àite le baidsean air thuaiream. Ma tha an ceann-latha foillseachaidh air chall no air a mhilleadh, cumaidh e air a' chomharraiche agus cha bhrosnaich e ach ath-fhoillseachadh; cha chaillear an dearbh-aithne ma thachras milleadh aig an deireadh.
- Tha ùine-dhligheachd 400-latha aig a' chookie, còmhla ri `HttpOnly`, `Secure`, `Path=/`, agus `Partitioned`. Taobh a-staigh an eadar-ama ùrachaidh, thathar a' dèanamh ath-chleachdaidh gun chinn-latha freagairt a sgrìobhadh.
- Tha poileasaidh an raoin a' toirt taic do eTLD+1 fèin-obrachail, raon stèidhichte dearbhte, agus host-a-mhàin.
- Tha `DeviceId` a' cur `hio_api_core::Extract` an gnìomh, a' leughadh a' chomharraiche agus nam brathan tro `Ctx::attr`; mura h-eil a' mheadhan-ùir air a cur an sàs, thèid dearbh-aithne ùr a ghineadh agus cha chur e earbsa ann an coookies a chuir an neach-cleachdaidh seachad.

## Cleachdadh

Tha an eisimpleir a leanas a' freagairt ri `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Sgarbhair taisbeanaidh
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

Tha an dàilearach a chaidh a ghineadh a' còmhdail a' luach chun ghnìomh gnothachais tro `Ext<DeviceId>`; tha `Ext` a' searbhas an luach chun an t-slabhraidh:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, agus `with_tld_level`; a' cur an gnìomh `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, agus `fixed`; a' tilleadh `CookieErr::BadDomain` nuair nach eil an t-ainm dligheach.
- `CookieErr`: a' èirigh nuair nach eil an t-ainm no an raon dligheach, no nuair a tha nas lugha na 2 leubail aig an eTLD+1 fèin-obrachail.
- `DeviceId`: `bin`, `as_b64`, `is_new`, agus `is_renew`; a' cur an gnìomh `Extract`.
- `DEVICE_ID_LEN`: fad bhìodan an dearbh-aithne tùsail.
