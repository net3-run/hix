[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Das Device-Cookie-Middleware und der `DeviceId`-Extractor für [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Ein Gerät erhält eine stabile zufällige Identität, selbst ohne Anmeldung. Das Middleware löst die Identität vor der Routungen auf, stellt sie neu aus, wenn das Ausstellungsdatum das Erneuerungsintervall überschreitet, und schreibt das Ergebnis in die Request-Attribute, damit der Extractor sie lesen kann.

## Kernfunktionen

- Ein einzelnes `i`-Cookie wird verwendet, dessen Wert die nicht gepolsterte base64url-Kodierung eines 16-Byte-Identifiers gefolgt von einem 3-Byte-Ausstellungsdatum ohne Trenner darstellt. Der Wert umfasst stets 26 Zeichen; das Präfix des Identifiers bleibt bei der Erneuerung unverändert, sodass Edge-Proxys ein Gerät auf denselben Backend-Knoten pinnen können.
- Ein fehlender oder ungültiger Identifier wird durch zufällige Bytes ersetzt. Ein fehlendes oder beschädigtes Ausstellungsdatum erhält den Identifier und löst lediglich eine erneute Ausgabe aus; eine Beschädigung am Ende führt nicht zum Verlust der Identität.
- Das Cookie hat eine Gültigkeitsdauer von 400 Tagen mit `HttpOnly`, `Secure`, `Path=/` und `Partitioned`. Innerhalb des Erneuerungsintervals wird es wiederverwendet, ohne Response-Header zu schreiben.
- Die Domain-Richtlinie unterstützt automatisch eTLD+1, eine validierte fixe Domain und host-only.
- `DeviceId` implementiert `hio_api_core::Extract` und liest den Identifier sowie die Flags über `Ctx::attr`; wenn das Middleware nicht eingebunden ist, wird eine neue Identität erzeugt und vom Client gelieferte Cookies werden nicht vertraut.

## Verwendung

Das folgende Beispiel entspricht `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-Dispatcher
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

Der generierte Dispatcher übergibt den Wert an die Geschäftslogik-Funktion über `Ext<DeviceId>`; `Ext` wird auf den Extractor dereferenziert:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` und `with_tld_level`; implementiert `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` und `fixed`; gibt `CookieErr::BadDomain` zurück, wenn der Name ungültig ist.
- `CookieErr`: wird ausgelöst, wenn Name oder Domain ungültig sind oder die automatische eTLD+1 weniger als 2 Labels aufweist.
- `DeviceId`: `bin`, `as_b64`, `is_new` und `is_renew`; implementiert `Extract`.
- `DEVICE_ID_LEN`: die Byte-Länge des rohen Identifiers.
