[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Vereenvoudigd Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

De cookie-middleware en `DeviceId`-extractor van [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) voor apparaten.

Een apparaat kan ook zonder in te loggen een stabiele, willekeurige identiteit verkrijgen. De middleware lost de identiteit op vóór de routing, heruitte bij een uitgegeven datum die de verlengingsperiode overschrijdt en schrijft het resultaat in de request-attributen, zodat de extractor het kan lezen.

## Kernkenmerken

- Er wordt slechts één `i`-cookie gebruikt. De waarde is een base64url-codering zonder opvulling van een zestien-byte identificator, gevolgd door een drie-byte uitgegeven datum, zonder scheidingstekens. De waarde telt altijd zesentwintig tekens; het identificatieprefix blijft bij verlenging ongewijzigd, zodat een edge-proxy een apparaat aan dezelfde backend kan toewijzen.
- Als de identificator ontbreekt of ongeldig is, wordt deze vervangen door willekeurige bytes. Als de uitgegeven datum ontbreekt of beschadigd is, blijft de identificator behouden en wordt alleen een heruitzending getriggerd; beschadiging aan het einde leidt niet tot verlies van de identiteit.
- De cookie heeft een geldigheidsduur van vierhonderd dagen en bevat `HttpOnly`, `Secure`, `Path=/` en `Partitioned`. Binnen de verlengingsperiode wordt deze hergebruikt zonder de response-header te wijzigen.
- Het domeinbeleid ondersteunt automatisch het hoofddomein, een gevalideerd vast domein en alleen de hostnaam.
- `DeviceId` implementeert `hio_api_core::Extract` en leest de identificator en vlaggen via `Ctx::attr`. Als de middleware niet is gemonteerd, wordt een nieuwe identiteit gegenereerd en worden client-cookies niet vertrouwd.

## Gebruik

Het volgende voorbeeld komt overeen met `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstratiedistributeur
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

De gegenereerde distributeur geeft de waarde via `Ext<DeviceId>` door aan de businessfunctie; `Ext` ont-dereference naar de extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfaces

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` en `with_tld_level`; implementeert `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` en `fixed`; bij een ongeldige naam wordt `CookieErr::BadDomain` geretourneerd.
- `CookieErr`: ongeldige naam of domein, of het aantal labels van het automatisch hoofddomein is kleiner dan 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` en `is_renew`; implementeert `Extract`.
- `DEVICE_ID_LEN`: het aantal bytes van de oorspronkelijke identificator.
