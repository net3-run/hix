[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Enhetens cookie-middleware och `DeviceId`-extrahering för [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

En enhet erhåller en stabil slumpmässig identitet även utan inloggning. Middleware:t löser upp identiteten före routing, utger om den när utgivningsdatumet överskrider förnyelseintervallet, och skriver resultatet i anropsattribut för extraheraren att läsa.

## Kärnfunktioner

- En enda `i`-cookie används, med ett värde bestående av base64url-kodning utan utfyllnads tecken av en 16 bytes lång identifierare följt av ett 3 bytes långt utgivningsdatum, utan avgränsare. Värdet är alltid 26 tecken; identifierareprefixet förblir oförändrat vid förnyelse, vilket möjliggör att kantproxyar kan binda en enhet till samma backend.
- En saknad eller ogiltig identifierare ersätts med slumpmässiga bytes. Ett saknat eller skadat utgivningsdatum bevarar identifieraren och utlöser endast omutgivning; skada i svansen förlorar inte identiteten.
- Cookien har en giltighetstid på 400 dagar med `HttpOnly`, `Secure`, `Path=/` och `Partitioned`. Inom förnyelseintervallet återanvänds den utan att svara med cookie-huvuden.
- Domänhanteringen stöder automatisk eTLD+1, en validerad fix domän och endast värd.
- `DeviceId` implementerar `hio_api_core::Extract` och läser identifieraren samt flaggor via `Ctx::attr`; när middleware:t inte är monterat genereras en ny identitet och klientens cookies beaktas inte.

## Användning

Följande exempel motsvarar `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrationsdispatcher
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

Den genererade dispatchern skickar värdet till affärsfunktionen via `Ext<DeviceId>`; `Ext` derefererar till extraktorn:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` och `with_tld_level`; implementerar `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` och `fixed`; returnerar `CookieErr::BadDomain` när namnet är ogiltigt.
- `CookieErr`: kastas när namnet eller domänen är ogiltig, eller när den automatiska eTLD+1:an har färre än 2 etiketter.
- `DeviceId`: `bin`, `as_b64`, `is_new` och `is_renew`; implementerar `Extract`.
- `DEVICE_ID_LEN`: bytelängden för den råa identifieraren.
