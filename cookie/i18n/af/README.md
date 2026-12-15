[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![lisensie](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Vereenvoudigde Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Die toestelkoekie-middelware en `DeviceId`-ekstrakteerder vir [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

'n Toestel verkry 'n stabiele ewekansige identiteit selfs sonder om aan te meld. Die middelware los die identiteit voor roeteplanning op, gee dit weer uit wanneer die uitreikingsdatum die vernuwingsinterval oorskry, en skryf die resultaat in versoekeienskappe sodat die ekstrakteerder dit kan lees.

## Kernkenmerke

- 'n Enkele `i`-koekie word gebruik, met 'n waarde wat bestaan uit die onopgepooide base64url-kodering van 'n 16-greep-identifiseerder gevolg deur 'n 3-greep-uitreikingsdatum, sonder enige afbakening. Die waarde is altyd 26 karakters; die identifiseerder-voorskakel bly onveranderd tydens vernuwing, sodat randproksies 'n toestel aan dieselfde agterkant kan vaspen.
- 'n Ontbrekende of ongeldige identifiseerder word met ewekansige grepe vervang. 'n Ontbrekende of beskadigde uitreikingsdatum behou die identifiseerder en ontlok slegs 'n heruitreiking; beskadiging aan die swaal verloor nie die identiteit nie.
- Die koekie het 'n geldigheidsduur van 400 dae met `HttpOnly`, `Secure`, `Path=/` en `Partitioned`. Binne die vernuwingsinterval word dit hergebruik sonder om antwoordkopskrifte te skryf.
- Die domeinbeleid ondersteun outomatiese eTLD+1, 'n gevalideerde vaste domein en slegs-gastheer.
- `DeviceId` implementeer `hio_api_core::Extract` en lees die identifiseerder en vlags via `Ctx::attr`; wanneer die middelware nie gemonteer is nie, word 'n nuwe identiteit gegenereer en word kliënt-verskafde koekies nie vertrou nie.

## Gebruik

Die volgende voorbeeld stem ooreen met `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-afwikkelaar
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

Die gegenereerde dispatcher oorhandig die waarde aan die besigheidsfunksie via `Ext<DeviceId>`; `Ext` ontleed na die onttrekker:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` en `with_tld_level`; implementeer `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` en `fixed`; gee `CookieErr::BadDomain` terug wanneer die naam ongeldig is.
- `CookieErr`: word opgewek wanneer die naam of domein ongeldig is, of wanneer die outomatiese eTLD+1 minder as 2 etikette het.
- `DeviceId`: `bin`, `as_b64`, `is_new` en `is_renew`; implementeer `Extract`.
- `DEVICE_ID_LEN`: die bytelengte van die ruwe identifikator.
