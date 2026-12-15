[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licencë](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglisht](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Kinez i thjeshtuar](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware-i i cookie-ve të pajisjes dhe ekstraktori `DeviceId` për [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Një pajisje merr një identitet të qëndrueshëm të rastësishëm edhe pa u identifikuar. Middleware-i e zgjidh identitetin para rrugëzimit, e rilëshon kur data e lëshimit e tejon intervalin e rinovimit dhe e shkruan rezultatin në atributet e kërkesës për ta lexuar ekstraktori.

## Karakteristikat kryesore

- Përdoret një cookie e vetme `i`, me vlerën e kodimit base64url pa mbushje të një identifikuesi 16-bajtësh, pasuar nga një datë lëshimi 3-bajtëshe, pa ndarës. Vlera është gjithmonë 26 karaktere; prefiksi i identifikuesit mbetet i pandryshuar gjatë rinovimit, duke lejuar që proksitë e skajit ta lidhin pajisjen me të njëjtin backend.
- Një identifikues i munguar ose i pavlefshëm zëvendësohet me bajte të rastësishme. Një datë lëshimi e munguar ose e dëmtuar e ruaj identifikuesin dhe vetëm shkakton rilëshim; dëmtimi në fund nuk e humb identitetin.
- Cookie-ja ka një periudhë vlefshmërie prej 400 ditësh me `HttpOnly`, `Secure`, `Path=/` dhe `Partitioned`. Brenda intervalit të rinovimit, ajo ripërdoret pa shkruar krye përgjigjeje.
- Politika e domenit mbështet eTLD+1 automatik, një domen të fiksuar të vërtetuar dhe vetëm host.
- `DeviceId` implementon `hio_api_core::Extract`, duke lexuar identifikuesin dhe flamujt përmes `Ctx::attr`; kur middleware-i nuk është montuar, gjenerohet një identitet i ri dhe cookie-ja e ofruar nga klienti nuk besohet.

## Përdorimi

Shembulli i mëposhtëm korrespondon me `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dispacher demonstrues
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

Dispatcher-i i gjeneruar i kalon vlerën në funksionin e biznesit përmes `Ext<DeviceId>`; `Ext` referon drejtpërdrejtë te ekstraktori:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, dhe `with_tld_level`; implementon `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, dhe `fixed`; kthen `CookieErr::BadDomain` kur emri është i pavlefshëm.
- `CookieErr`: ngritet kur emri ose domeni është i pavlefshëm, ose eTLD+1 automatik ka më pak se 2 etiketa.
- `DeviceId`: `bin`, `as_b64`, `is_new`, dhe `is_renew`; implementon `Extract`.
- `DEVICE_ID_LEN`: gjatësia në bajte e identifikuesit të papërpunuar.
