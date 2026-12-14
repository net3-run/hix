[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplifiseerde Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) se toestel-Cookie-middelware en `DeviceId`-onttrekker.

Selfs sonder aanmelding kan 'n toestel 'n stabiele ewekansige identiteit verkry. Die middelware ontleed die identiteit voordat die roete verwerk word; indien die uitreikdatum ouer as die hernuwingsinterval is, word dit weer uitgereik, en die resultaat word in die versoekeienskappe geskryf sodat die onttrekker dit kan lees.

## Kernkenmerke

- Net een `i`-Cookie word gebruik. Die waarde is 'n opvulvrye base64url-kodering van 'n sestien-byte-identifiseerder, gevolg deur 'n drie-byte-uitreikdatum, sonder enige skeiders. Die waarde is altyd presies ses-en-twintig karakters lank. Die identifiseerder se voorvoegsel bly tydens hernuwing onveranderd, sodat randagente dieselfde toestel aan dieselfde agterkant kan toewys.
- Wanneer die identifiseerder ontbreek of ongeldig is, word dit deur ewekansige byte vervang. Wanneer die uitreikdatum ontbreek of beskadig is, bly die identifiseerder behoue en word slegs 'n heruitreiking geaktiveer; beskadiging aan die einde beteken nie dat die identiteit verlore gaan nie.
- Die Cookie is vierhonderd dae geldig en bevat `HttpOnly`, `Secure`, `Path=/` en `Partitioned`. Binne die hernuwingsinterval word dit hergebruik sonder om die antwoordkopskrifte te skryf.
- Die domeinbeleid ondersteun outomatiese hoofdomeine, gevalideerde vaste domeine en slegs-gastheermodus.
- `DeviceId` implementeer `hio_api_core::Extract` en lees die identifiseerder en vlaggetjies deur `Ctx::attr`; wanneer die middelware nie gekoppel is nie, word 'n nuwe identiteit gegenereer en word kliënt-Cookies nie vertrou nie.

## Gebruik

Die volgende voorbeeld stem ooreen met `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrasiedistribueerder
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

Die gegenereerde distributeerder gee die waarde as `Ext<DeviceId>` aan die sakefunksie; `Ext` word na die onttrekker ontverwys:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Koppelvlakke

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` en `with_tld_level`; implementeer `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` en `fixed`; indien die naam ongeldig is, word `CookieErr::BadDomain` teruggegee.
- `CookieErr`: Die naam of domein is ongeldig, of die aantal etikette in die outomatiese hoofdomein is minder as 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` en `is_renew`; implementeer `Extract`.
- `DEVICE_ID_LEN`: Die aantal byte van die oorspronklike identifiseerder.
