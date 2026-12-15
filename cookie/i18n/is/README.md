[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Tækis-smáköku milli og `DeviceId`-úthleypir fyrir [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Tæki fær stöðugt slembin auðkenni jafnvel án skráningar. Milliinn leysir auðkennið áður en leiðsla á sér stað, gefur það aftur út þegar útgáfudagurinn er eldri en endurnýjunartími, og skrifar niðurstöðuna í beiðnueiginleika svo úthleypirinn geti lesið hana.

## Grundvallareiginleikar

- Ein smákaka `i` er notuð, með gildi sem er ófyllt base64url-frálysing 16-bæta auðkennis fylgt 3-bæta útgáfudegi, án aðskiljanda. Gildið er alltaf 26 stafir; forskeyti auðkennisins breytist ekki við endurnýjun, sem gerir jaðarframboðum kleift að festa tæki við sama bakenda.
- Vantar eða ógilt auðkenni er skipt út fyrir slembnar bætur. Vantar eða skemmtur útgáfudagur varðveitir auðkennið og veldur aðeins endurútgáfu; skemmdir í endanum glæpa ekki auðkennið.
- Smákakan hefur 400 daga gildistíma með `HttpOnly`, `Secure`, `Path=/` og `Partitioned`. Innan endurnýjunartímans er hún endurnýjuð án þess að skrifa svarhaus.
- Domænastefnan styður sjálfvirka eTLD+1, staðfesta fasta domænu og aðeins vert.
- `DeviceId` innleiðir `hio_api_core::Extract`, les auðkennið og fána með `Ctx::attr`; þegar milliinn er ekki útfærð er nýtt auðkenni búið til og smákökur sem viðskiptavinurinn sendir eru ekki treystar.

## Notkun

Eftirfarandi dæmi samsvarar `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Sýndarúthlutar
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

Framleiddi sendillinn gefur gildið til starfsfallsins í gegnum `Ext<DeviceId>`; `Ext` er afvísun í útdrátsfallið:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, og `with_tld_level`; uppfyllir `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, og `fixed`; skilar `CookieErr::BadDomain` þegar nafnið er ógilt.
- `CookieErr`: vakt þegar nafnið eða svæðið er ógilt, eða þegar sjálfvirkt eTLD+1 hefur færri en 2 merki.
- `DeviceId`: `bin`, `as_b64`, `is_new`, og `is_renew`; uppfyllir `Extract`.
- `DEVICE_ID_LEN`: stakalengd rauðs auðkennis.
