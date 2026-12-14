[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Beurla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Sìoineach Shimplichte](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Meadhan-bhogsaichean Cookie inneil agus tarraingeach `DeviceId` bho [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Faodaidh inneal dearbh-aithne air thuaiream seasmhach fhaighinn fiù 's gun urram logadh a-steach. Bidh am meadhan-bhogsaiche a' mìneachadh an dearbh-aithne mus tèil an rathad a dhealbhadh; ma tha an latha foillseachaidh nas sine na an eadar-ama ùrachaidh, cuiridh e an dearbh-aithne a-rithist agus sgrìobhaidh e an toradh gu feartan an iarrtais gus am faigh an tarraingeach e.

## Prìomh fheartan

- Chan eil ach aon Cookie `i` ann; 's e co-dhèanta base64url gun lìonadh a th' air an luach, a tha a' codachadh comharrach sia deug de bhait, le trì bhait de latha foillseachaidh às a dhèidh, gun sgaradh. Tha an luach daonnan sia caractar fichead, agus cumaidh prìomh-chomharraich a' chomharrach stèidheach nuair a nìthear ùrachadh, gus am faigh progsaidh oirbeil an inneal a cheangal ris an aon chùl-taice.
- Ma tha a' chomharrach air chall no mì-laghail, cuirtear baitean air thuaiream na àite. Ma tha an latha foillseachaidh air chall no air a mhilleadh, cumar a' chomharrach agus cha tèil ach ath-sgaoileadh a thògnamh; cha chall an dearbh-aithne ma mhuilear an deireadh.
- Tha an Cookie dligheach fad ceithir ceud latha, le `HttpOnly`, `Secure`, `Path=/` agus `Partitioned`. Taobh a-staigh an eadar-ama ùrachaidh, thèid ath-chleachdadh gun cheann-latha an fhreagairt a sgrìobhadh.
- Tha poileasaidh an ainm-sàr-ùrlair a' toirt taic do phrìomh-ainm fèin-obrachail, do dh'ainm-sàr-ùrlair stèidhichte air a dhearbhadh, agus do mhodh àrd-ainm a-mhàin.
- Tha `DeviceId` a' cur an gnìomh `hio_api_core::Extract` agus a' leughadh a' chomharrach agus nan comharran tro `Ctx::attr`; mura tèil am meadhan-bhogsaiche a chur air, cruthaichear dearbh-aithne ùr, chan eil earbsa ann an Cookie an neach-dèiligidh.

## Cleachdadh

Tha na h-eisimpleirean a leanas a' freagairt ri `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dìstribhuatar taisbeanaidh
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

Cuiridh an dìstribhuatar a thèid a chruthachadh an luach gu gnìomhan gnìomhachais tro `Ext<DeviceId>`; nì `Ext` dì-referensadh chun an tarraingeach:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Eadar-aghaidhean

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` agus `with_tld_level`; a' cur an gnìomh `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` agus `fixed`; ma tha an t-ainm mì-laghail, tilleadh `CookieErr::BadDomain`.
- `CookieErr`: ainm no ainm-sàr-ùrlair mì-laghail, no nas lugha na 2 leubail ann am prìomh-ainm fèin-obrachail.
- `DeviceId`: `bin`, `as_b64`, `is_new` agus `is_renew`; a' cur an gnìomh `Extract`.
- `DEVICE_ID_LEN`: fad na comharrach thùsail ann am baitean.
