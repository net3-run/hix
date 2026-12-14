[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englisch](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Vereinfachtes Chinesisch](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Der Extraktor für Captcha-Wiederholungsanmeldeinformationen von [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nachdem der Aufruf den Captcha-Status zurückgegeben hat, fügt der Browser die Verifizierungsanmeldeinformationen in den `c`-Header ein und wiederholt die Anfrage. Der Extraktor dekodiert diesen Header zu einem `CaptchaToken`, sodass der RPC-Kern dieses geschäftsspezifische Feld nicht kennen muss.

## Kernmerkmale

- Der `c`-Header wird als Base64-URL ohne Auffüllung dekodiert; Auffüllzeichen, abweichende Zeichen und nicht-nullige Endbits werden abgelehnt.
- Fehlt der Header, wird ein leeres Token extrahiert; ist der Header vorhanden, aber leer oder ungültig, wird `State::ArgsInvalid` zurückgegeben. Beide Fälle lassen sich unterscheiden.
- `require` gibt bei fehlenden Anmeldeinformationen `State::Captcha` zurück. Dieser Statusfehler lässt sich mit `?` in jedes beliebige geschäftsspezifische Ergebnis umwandeln.
- `CAPTCHA_HEADER` liefert den Namen des Headers, was die Verwendung in `allow_header` von CORS sowie für Tests erleichtert.

## Verwendung

Die folgenden Beispiele entsprechen `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Beispiel für einen Dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Geschäftsfunktion: Anmeldeinformationen mit `?` transparent weitergeben
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

Der generierte Dispatcher übergibt die Anmeldeinformationen als `Ext<CaptchaToken>` an die Geschäftsfunktion:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Beim Einbinden von `hio_srv_mw::Cors` muss `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` aufgerufen werden, um den Header der Wiederholungsanfrage zuzulassen.

## Schnittstelle

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` und `require`; implementiert `Extract`.
- `CAPTCHA_HEADER`: Name des Anfrage-Headers.
