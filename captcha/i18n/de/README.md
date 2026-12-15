[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Der Extrahierer für CAPTCHA-Wiederholungs-Authentifizierungsnachweise für [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nachdem ein Aufruf einen CAPTCHA-Status zurückgibt, wiederholt der Browser den Versuch mit dem Verifizierungsnachweis im `c`-Header. Der Extrahierer decodiert diesen Header in ein `CaptchaToken`, sodass der RPC-Kernel keine Kenntnis dieses Geschäftsfelds benötigt.

## Kernfunktionen

- Decodiert den `c`-Header als unpolsterte base64url und lehnt Polsterzeichen, fremde Zeichen und nicht-null-Bitendungen ab.
- Fehlt der Header, liefert die Extraktion einen Nichts-Marker; ist der Header vorhanden, aber leer oder fehlerhaft, wird `State::ArgsInvalid` zurückgegeben – die beiden Fälle sind unterscheidbar.
- `require` gibt `State::Captcha` zurück, wenn kein Nachweis vorliegt; dieser Statusfehler kann über `?` in jedes Geschäftsergebnis umgewandelt werden.
- `CAPTCHA_HEADER` stellt den Headernamen für die Verwendung mit CORS `allow_header` und in Tests bereit.

## Verwendung

Die nachfolgenden Beispiele entsprechen `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-Dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Geschäftsfunktion: Nachweis über `?` weitergeben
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

Der generierte Dispatcher übergibt den Nachweis an die Geschäftsfunktion über `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Wenn `hio_srv_mw::Cors` eingebunden wird, verwenden Sie `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, um den Retry-Anfrage-Header zuzulassen.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` und `require`; implementiert `Extract`.
- `CAPTCHA_HEADER`: der Name des Anfrage-Headers.
