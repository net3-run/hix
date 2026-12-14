[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englisch](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Vereinfachtes Chinesisch](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Das Geräte-Cookie-Middleware und der `DeviceId`-Extraktor aus [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Auch ohne Anmeldung erhält ein Gerät eine stabile, zufällige Identität. Die Middleware löst die Identität vor der Routenzuweisung auf, sendet sie erneut, wenn das Ausstellungsdatum das Erneuerungsintervall überschreitet, und schreibt das Ergebnis in die Anfrageattribute, damit der Extraktor es lesen kann.

## Kernmerkmale

- Es wird nur ein einziges `i`-Cookie verwendet. Der Wert ist die base64url-Kodierung (ohne Padding) eines 16-Byte-Identifiers, gefolgt von einem 3-Byte-Ausstellungsdatum – ohne Trennzeichen. Der Wert ist stets 26 Zeichen lang. Das Kennungsprefix bleibt bei der Erneuerung unverändert, sodass ein Edge-Proxy ein Gerät anhand davon an dasselbe Backend bindet.
- Fehlt der Identifier oder ist er ungültig, wird er durch zufällige Bytes ersetzt. Fehlt das Ausstellungsdatum oder ist es beschädigt, bleibt der Identifier erhalten; es wird lediglich eine erneute Sendung ausgelöst. Beschädigungen am Ende führen nicht zum Verlust der Identität.
- Das Cookie ist vierhundert Tage gültig und trägt `HttpOnly`, `Secure`, `Path=/` sowie `Partitioned`. Innerhalb des Erneuerungsintervalls wird es wiederverwendet, ohne einen Antwort-Header zu schreiben.
- Die Domänenstrategie unterstützt die automatische Hauptdomäne, eine geprüfte feste Domäne sowie den Modus »nur Host«.
- `DeviceId` implementiert `hio_api_core::Extract` und liest Identifier sowie Flags über `Ctx::attr`. Ohne eingebundene Middleware wird eine neue Identität generiert; dem Client-Cookie wird nicht vertraut.

## Verwendung

Die folgenden Beispiele entsprechen `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Beispiel-Distributor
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

Der generierte Distributor übergibt den Wert als `Ext<DeviceId>` an die Anwendungsfunktion. `Ext` dereferenziert ihn zum Extraktor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Schnittstellen

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` und `with_tld_level`; implementiert `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` und `fixed`; bei ungültigem Namen wird `CookieErr::BadDomain` zurückgegeben.
- `CookieErr`: Ungültiger Name oder ungültige Domäne, oder die Label-Anzahl der automatischen Hauptdomäne ist kleiner als 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` und `is_renew`; implementiert `Extract`.
- `DEVICE_ID_LEN`: Die Byte-Länge des ursprünglichen Identifiers.
