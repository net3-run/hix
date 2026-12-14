[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Förenklad kinesiska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Enhetens cookie-middleware och `DeviceId`-extraktor i [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

En enhet kan få en stabil slumpmässig identitet även utan inloggning. Middleware-modulen löser identifiering före routning, skickar om vid att utgivningsdatumet överskrider förnyelseintervallet och skriver resultatet till begäransattribut för att extraktorn ska läsa.

## Huvuddrag

- Endast en `i`-cookie används. Värdet är en utfyllnadsfri base64url-kodning av en 16 bytes identifierare, följt av ett 3-bytes utgivningsdatum utan avgränsare. Värdet är alltid 26 tecken långt. Identifierarens prefix förblir oförändrat vid förnyelse, vilket låter en edge-proxy knyta en enhet till samma backend.
- Om identifieraren saknas eller är ogiltig ersätts den med slumpmässiga bytes. Om utgivningsdatumet saknas eller är skadat behålls identifieraren och endast en omsändning utlöses; skador i slutet leder inte till identitetsförlust.
- Cookien har en giltighetstid på 400 dagar med `HttpOnly`, `Secure`, `Path=/` och `Partitioned`. Inom förnyelseintervallet återanvänds den utan att skrivas till svarshuvudet.
- Domänstrategin stöder automatisk huvuddomän, validerad fast domän och endast värdnamn.
- `DeviceId` implementerar `hio_api_core::Extract` och läser identifierare samt flaggor via `Ctx::attr`. Om middleware-modulen inte är monterad genereras en ny identitet och klientens cookie anses ej pålitlig.

## Användning

Följande exempel motsvarar `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrationsdistributör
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

Den genererade distributören skickar värdet till affärsfunktionen som `Ext<DeviceId>`, där `Ext` derefererar till extraktorn:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Gränssnitt

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` och `with_tld_level`; implementerar `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` och `fixed`; returnerar `CookieErr::BadDomain` om namnet är ogiltigt.
- `CookieErr`: Ogiltigt namn eller domän, eller färre än 2 etiketter i den automatiska huvuddomänen.
- `DeviceId`: `bin`, `as_b64`, `is_new` och `is_renew`; implementerar `Extract`.
- `DEVICE_ID_LEN`: Antalet bytes i den råa identifieraren.
