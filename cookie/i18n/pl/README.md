[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angielski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chiński uproszczony](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware do obsługi cookie urządzeń oraz ekstraktor `DeviceId` z [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Urządzenie może uzyskać stabilną, losową tożsamość nawet bez logowania. Middleware analizuje tożsamość przed trasowaniem, ponownie ją wydaje, gdy data wystawienia przekracza interwał odnowienia, a wynik zapisuje w atrybutach żądania, skąd odczytuje go ekstraktor.

## Główne cechy

- Używane jest jedno cookie `i`; jego wartość to niesformatowany kod base64url szesnastobajtowego identyfikatora, za którym bezpośrednio następują trójbajtowa data wystawienia, bez separatora. Wartość ma stałą długość 26 znaków, prefiks identyfikatora nie zmienia się przy odnowieniu, co pozwala proxy brzegowym przypiąć urządzenie do tego samego backendu.
- W przypadku braku lub nieprawidłowości identyfikatora zastępuje się go losowymi bajtami. Gdy data wystawienia jest niekompletna lub uszkodzona, identyfikator jest zachowywany, a uruchamiane jest wyłącznie ponowne wydanie; uszkodzenie części końcowej nie powoduje utraty tożsamości.
- Cookie jest ważne przez 400 dni i posiada atrybuty `HttpOnly`, `Secure`, `Path=/` oraz `Partitioned`. W obrębie interwału odnowienia jest ponownie wykorzystywane bez zapisywania nagłówka odpowiedzi.
- Zasady domen obsługują automatyczną domenę główną, zweryfikowaną stałą domenę oraz tryb tylko-host.
- `DeviceId` implementuje `hio_api_core::Extract` i odczytuje identyfikator oraz flagi za pomocą `Ctx::attr`; gdy middleware nie jest zamontowany, generowana jest nowa tożsamość, a cookie od klienta nie są akceptowane.

## Użycie

Poniższy przykład odpowiada plikowi `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Przykładowy dystrybutor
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

Wygenerowany dystrybutor przekazuje wartość do funkcji biznesowej za pomocą `Ext<DeviceId>`; `Ext` jest dereferencjonowany do ekstraktora:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfejs

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` oraz `with_tld_level`; implementuje `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` oraz `fixed`; w przypadku nieprawidłowej nazwy zwraca `CookieErr::BadDomain`.
- `CookieErr`: nieprawidłowa nazwa lub domena, albo liczba etykiet automatycznej domeny głównej jest mniejsza niż 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` oraz `is_renew`; implementuje `Extract`.
- `DEVICE_ID_LEN`: długość oryginalnego identyfikatora w bajtach.
