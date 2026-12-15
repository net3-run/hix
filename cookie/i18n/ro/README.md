[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licență](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleză](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chineză simplificată](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware-ul pentru cookie-urile de dispozitiv și extractorul `DeviceId` pentru [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Un dispozitiv obține o identitate aleatorie stabilă chiar și fără autentificare. Middleware-ul rezolvă identitatea înainte de rutare, o reemite atunci când data emiterii depășește intervalul de reînnoire și scrie rezultatul în atributele cererii pentru a fi citit de extractor.

## Funcționalități principale

- Se utilizează un singur cookie `i`, a cărui valoare este codificarea base64url fără padding a unui identificator de 16 octeți urmat de o dată de emitere de 3 octeți, fără delimitator. Valoarea are întotdeauna 26 de caractere; prefixul identificatorului rămâne neschimbat la reînnoire, permițând proxy-urilor de la marginea rețelei să asocieze un dispozitiv cu același backend.
- Un identificator lipsă sau invalid este înlocuit cu octeți aleatori. O dată de emitere lipsă sau coruptă păstrează identificatorul și declanșează doar reemiterea; coruperea la final nu duce la pierderea identității.
- Cookie-ul are o perioadă de valabilitate de 400 de zile și include atributele `HttpOnly`, `Secure`, `Path=/` și `Partitioned`. În cadrul intervalului de reînnoire, este reutilizat fără a scrie antete de răspuns.
- Politica de domeniu suportă eTLD+1 automat, un domeniu fix validat și doar host.
- `DeviceId` implementează `hio_api_core::Extract`, citind identificatorul și flag-urile prin `Ctx::attr`; atunci când middleware-ul nu este montat, se generează o identitate nouă, iar cookie-urile furnizate de client nu sunt considerate de încredere.

## Utilizare

Exemplul de mai jos corespunde cu `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dispatcher de demonstrație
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

Dispatcher-ul generat transmite valoarea către funcția de business prin `Ext<DeviceId>`; `Ext` se dereferențiază la extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` și `with_tld_level`; implementează `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` și `fixed`; returnează `CookieErr::BadDomain` atunci când numele este invalid.
- `CookieErr`: este generat atunci când numele sau domeniul este invalid, sau când eTLD+1 automat are mai puțin de 2 etichete.
- `DeviceId`: `bin`, `as_b64`, `is_new` și `is_renew`; implementează `Extract`.
- `DEVICE_ID_LEN`: lungimea în octeți a identificatorului brut.
