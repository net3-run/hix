[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angļu valoda](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Vienkāršotā ķīniešu valoda](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ierīču sīkdatņu starpniekprogramma un `DeviceId` ekstraktors.

Pat bez pieteikšanās ierīce var iegūt stabilu nejaušu identifikatoru. Starpniekprogramma pirms maršrutēšanas izvirza identitāti; ja izdošanas datums pārsniedz atjaunināšanas intervālu, tā atkārtoti izdod sīkdatni un ieraksta rezultātu pieprasījuma atribūtos, lai ekstraktors to varētu nolasīt.

## Galvenās īpašības

- Tiek izmantota tikai viena `i` sīkdatne; tās vērtība ir sešpadsmit baitu identifikatora bez papildinājuma base64url kodējums, kam seko trīs baiti izdošanas datuma, bez atdalītājiem. Vērtība vienmēr ir 26 rakstzīmes gara, un atjaunināšanas laikā identifikatora prefikss paliek nemainīgs — malas starpniekserveris pēc tā piesaista vienu ierīci pie tā paša aizmugures servera.
- Ja identifikators trūkst vai ir nederīgs, tas tiek aizstāts ar nejaušiem baitiem. Ja izdošanas datums trūkst vai ir bojāts, identifikators tiek saglabāts un tiek izraisīta tikai atkārtota izdošana; galotnes bojājums neizraisa identitātes zudumu.
- Sīkdatnes derīguma termiņš ir 400 dienas; tai ir pievienoti `HttpOnly`, `Secure`, `Path=/` un `Partitioned`. Atjaunināšanas intervāla laikā tā tiek izmantota atkārtoti, nerakstot atbildes galvenes.
- Domēnu politika atbalsta automātisko galveno domēnu, validētu fiksētu domēnu un tikai tīmekļa vietnes domēnu.
- `DeviceId` īsteno `hio_api_core::Extract` un ar `Ctx::attr` nolasīta identifikatoru un karodziņus; ja starpniekprogramma nav piesaistīta, tiek ģenerēta jauna identitāte, un klienta sīkdatnei netic.

## Lietošana

Šis piemērs atbilst `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrācijas izplatītājs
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

Ģenerētais izplatītājs ar `Ext<DeviceId>` nodo vērtību lietojuma funkcijai; `Ext` atreferencējas uz ekstraktoru:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Saskarnes

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` un `with_tld_level`; īsteno `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` un `fixed`; ja nosaukums ir nederīgs, tiek atgriezts `CookieErr::BadDomain`.
- `CookieErr`: nederīgs nosaukums vai domēns, vai arī automātiskā galvenā domēna domēna līmeņu skaits ir mazāks par 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` un `is_renew`; īsteno `Extract`.
- `DEVICE_ID_LEN`: sākotnējā identifikatora baitu garums.
