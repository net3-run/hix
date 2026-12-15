[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licentie](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Vereenvoudigd Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

De apparaatcookie-middleware en `DeviceId`-extractor voor [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Een apparaat verkrijgt een stabiele willekeurige identiteit, zelfs zonder in te loggen. De middleware lost de identiteit op voordat de routing plaatsvindt, geeft deze opnieuw uit wanneer de uitgiftedatum het vernieuwingsinterval overschrijdt, en schrijft het resultaat in de request-attributen zodat de extractor het kan lezen.

## Kernfuncties

- Een enkele `i`-cookie wordt gebruikt, met een waarde die bestaat uit de onopgeschaalde base64url-codering van een 16-byte-identificator gevolgd door een 3-byte-uitgiftedatum, zonder scheidingsteken. De waarde is altijd 26 tekens lang; het identificatorprefix blijft onveranderd bij vernieuwing, waardoor edge-proxies een apparaat aan dezelfde backend kunnen koppelen.
- Een ontbrekende of ongeldige identificator wordt vervangen door willekeurige bytes. Een ontbrekende of beschadigde uitgiftedatum behoudt de identificator en activeert alleen een nieuwe uitgifte; beschadiging aan het einde verliest de identiteit niet.
- De cookie heeft een geldigheidsperiode van 400 dagen met `HttpOnly`, `Secure`, `Path=/` en `Partitioned`. Binnen het vernieuwingsinterval wordt deze hergebruikt zonder antwoordheaders te schrijven.
- Het domeinbeleid ondersteunt automatische eTLD+1, een gevalideerd vast domein en host-only.
- `DeviceId` implementeert `hio_api_core::Extract` en leest de identificator en vlaggen via `Ctx::attr`; wanneer de middleware niet is gemonteerd, wordt een nieuwe identiteit gegenereerd en worden door de client aangeleverde cookies niet vertrouwd.

## Gebruik

Het volgende voorbeeld komt overeen met `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-dispatcher
struct Api;

impl RpcHandler voor Api {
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

De gegenereerde dispatcher geeft de waarde door aan de bedrijfsfunctie via `Ext<DeviceId>`; `Ext` wordt gedererefereerd naar de extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` en `with_tld_level`; implementeert `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` en `fixed`; geeft `CookieErr::BadDomain` terug wanneer de naam ongeldig is.
- `CookieErr`: wordt opgeworpen wanneer de naam of het domein ongeldig is, of wanneer de automatische eTLD+1 minder dan 2 labels heeft.
- `DeviceId`: `bin`, `as_b64`, `is_new` en `is_renew`; implementeert `Extract`.
- `DEVICE_ID_LEN`: de bytegrootte van de ruwe identifier.
