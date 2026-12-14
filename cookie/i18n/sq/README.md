[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglisht](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Kinezisht e thjeshtuar](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware-i i Cookie-ve të pajisjes dhe nxjerrësi i `DeviceId`-së në [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Pajisja mund të marrë një identitet të qëndrueshëm të rastësishëm edhe pa u identifikuar. Middleware-i e analizon identitetin para rrugëzimit, e ripërtërit kur dita e lëshimit ka kaluar intervalin e ripërtëritjes dhe e shkruan rezultatin në atributet e kërkesës, që nxjerrësi ta lexojë.

## Karakteristikat kryesore

- Përdor vetëm një Cookie `i`, me vlerë të koduar në base64url pa mbushje, që përmban një identifikues prej gjashtëmbëdhjetë baitësh, të ndjekur nga dita e lëshimit prej tre baitësh, pa ndarës. Vlera ka gjithmonë njëzet e gjashtë karaktere; prefiksi i identifikuesit mbetet i pandryshuar gjatë ripërtëritjes, duke i lejuar proxyn skajore të lidhë një pajisje me të njëjtin backend.
- Nëse identifikuesi mungon ose është i pavlefshëm, zëvendësohet me baitë të rastësishëm. Nëse dita e lëshimit mungon ose është e dëmtuar, identifikuesi ruhet dhe aktivizohet vetëm ripërtëritja; dëmtimi i bishtit nuk e humb identitetin.
- Cookie-ja ka afat prej katërqind ditësh dhe mban `HttpOnly`, `Secure`, `Path=/` dhe `Partitioned`. Brenda intervalit të ripërtëritjes, ripërdoret pa u shkruar në kokën e përgjigjes.
- Politika e domenit mbështet domenin kryesor automatik, domenin e fiksuar të verifikuar dhe vetëm hostin.
- `DeviceId` implementon `hio_api_core::Extract` dhe lexon identifikuesin dhe shenjat përmes `Ctx::attr`; kur middleware-i nuk është montuar, gjeneron një identitet të ri dhe nuk u beson Cookie-ve të klientit.

## Përdorimi

Shembulli i mëposhtëm përkon me `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Shpërndarës demonstrues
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

Shpërndarësi i gjeneruar i përcjell vlerën funksionit të biznesit përmes `Ext<DeviceId>`; `Ext` e çreferon atë te nxjerrësi:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Ndërfaqet

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` dhe `with_tld_level`; implementon `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` dhe `fixed`; kur emri është i pavlefshëm, kthen `CookieErr::BadDomain`.
- `CookieErr`: emri ose domeni është i pavlefshëm, ose numri i etiketave të domenit kryesor automatik është më i vogël se 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` dhe `is_renew`; implementon `Extract`.
- `DEVICE_ID_LEN`: gjatësia në baitë e identifikuesit fillestar.
