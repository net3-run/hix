[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Ierīces sīkdatņu vidējā slāņa programmatūra un `DeviceId` ekstraktors [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Ierīce iegūst stabila nejauša identitāti pat bez pieteikšanās. Vidējā slāņa programmatūra nosaka identitāti pirms maršrutēšanas, izsniedz to atkārtoti, kad izsniegšanas datums pārsniedz atjaunošanas intervālu, un ieraksta rezultātu pieprasījuma atribūtos, lai ekstraktors to varētu izlasīt.

## Galvenās funkcijas

- Tiek izmantota viena `i` sīkdatne, kuras vērtība ir 16 baitu identifikatora neapstrādāta base64url kodēšana, kam seko 3 baitu izsniegšanas datums, bez atdalītāja. Vērtība vienmēr ir 26 simboli; identifikatora prefikss paliek nemainīgs atjaunošanas laikā, ļaujot malas starpniekserveriem piesaistīt ierīci pie tā paša aizmugures servera.
- Trūkstošs vai nederīgs identifikators tiek aizstāts ar nejaušiem baitiem. Trūkstošs vai sagrozīts izsniegšanas datums saglabā identifikatoru un izraisa tikai atkārtotu izsniegšanu; sagrozījums beigās nezaudē identitāti.
- Sīkdatnei ir 400 dienu derīguma periods ar `HttpOnly`, `Secure`, `Path=/` un `Partitioned`. Atjaunošanas intervāla laikā tā tiek atkārtoti izmantota, nerakstot atbildes galvenes.
- Domēna politika atbalsta automātisku eTLD+1, validētu fiksētu domēnu un tikai hosta režīmu.
- `DeviceId` īsteno `hio_api_core::Extract`, lasot identifikatoru un karogus ar `Ctx::attr`; ja vidējā slāņa programmatūra nav piestiprināta, tiek ģenerēta jauna identitāte, un klienta nodrošinātās sīkdatnes netiek uzticētas.

## Izmantošana

Nākamais piemērs atbilst `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispatcher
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

Ģenerētais dispečers pārnes vērtību uz biznesa funkciju ar `Ext<DeviceId>`; `Ext` atsaucas uz ekstraktoru:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` un `with_tld_level`; implementē `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` un `fixed`; atgriež `CookieErr::BadDomain`, ja nosaukums ir nederīgs.
- `CookieErr`: tiek izraisīts, ja nosaukums vai domēns ir nederīgs, vai arī automātiskais eTLD+1 ir mazāks par 2 etiķetēm.
- `DeviceId`: `bin`, `as_b64`, `is_new` un `is_renew`; implementē `Extract`.
- `DEVICE_ID_LEN`: sākotnējā identifikatora baitu garums.
