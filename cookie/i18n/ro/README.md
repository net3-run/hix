[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleză](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chineză simplificată](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware-ul pentru Cookie-uri de dispozitiv și extractorul `DeviceId` din [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Dispozitivele pot obține o identitate aleatorie stabilă chiar și fără autentificare. Middleware-ul analizează identitatea înainte de rutare, o retrimite dacă data de emitere depășește intervalul de reînnoire și scrie rezultatul în atributele cererii, pentru a fi citit de extractor.

## Caracteristici principale

- Folosește un singur Cookie `i`, a cărui valoare este o codificare base64url fără umplere a unui identificator de șaisprezece octeți, urmat de data de emitere de trei octeți, fără separator. Valoarea are o lungime fixă de douăzeci și șase de caractere; prefixul identificatorului rămâne neschimbat la reînnoire, permițând proxy-ului de la margine să asocieze un dispozitiv cu același backend.
- Dacă identificatorul lipsește sau este invalid, acesta este înlocuit cu octeți aleatorii. Dacă data de emitere lipsește sau este deteriorată, identificatorul este păstrat și se declanșează doar retrimiterea; deteriorarea părții finale nu duce la pierderea identității.
- Cookie-ul are o valabilitate de patru sute de zile și include `HttpOnly`, `Secure`, `Path=/` și `Partitioned`. În intervalul de reînnoire, reutilizarea sa nu implică scrierea în antetul răspunsului.
- Politica de domeniu acceptă domeniul principal automat, un domeniu fix verificat și modul doar-gazdă.
- `DeviceId` implementează `hio_api_core::Extract` și citește identificatorul și indicatorii prin `Ctx::attr`; dacă middleware-ul nu este montat, se generează o identitate nouă, fără a avea încredere în Cookie-urile clientului.

## Utilizare

Exemplul de mai jos corespunde fișierului `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distribuitor demonstrativ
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

Distribuitorul generat transmite valoarea funcției de business prin `Ext<DeviceId>`; `Ext` se dereferențiază către extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfețe

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` și `with_tld_level`; implementează `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` și `fixed`; dacă numele este invalid, returnează `CookieErr::BadDomain`.
- `CookieErr`: nume sau domeniu invalid, sau numărul de etichete ale domeniului principal automat este mai mic de 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` și `is_renew`; implementează `Extract`.
- `DEVICE_ID_LEN`: lungimea în octeți a identificatorului brut.
