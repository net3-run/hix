[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licencja](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angielski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chiński uproszczony](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware plików cookie urządzenia oraz ekstraktor `DeviceId` dla [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Urządzenie uzyskuje stabilną losową tożsamość nawet bez logowania. Middleware rozwiązuje tożsamość przed trasowaniem, wystawia ją ponownie, gdy data wystawienia przekroczy okres odnowienia, i zapisuje wynik w atrybutach żądania do odczytu przez ekstraktor.

## Główne funkcje

- Używany jest pojedynczy plik cookie `i`, którego wartość to kodowanie base64url bez uzupełniania 16-bajtowego identyfikatora, po którym następuje 3-bajtowa data wystawienia, bez separatora. Wartość zawsze ma 26 znaków; prefiks identyfikatora pozostaje niezmieniony podczas odnowienia, co pozwala proxyom brzegowym przypiąć urządzenie do tego samego backendu.
- Brakujący lub nieprawidłowy identyfikator jest zastępowany losowymi bajtami. Brakująca lub uszkodzona data wystawienia zachowuje identyfikator i powoduje jedynie ponowne wystawienie; uszkodzenie na końcu nie powoduje utraty tożsamości.
- Plik cookie ma 400-dniowy okres ważności z atrybutami `HttpOnly`, `Secure`, `Path=/` i `Partitioned`. W ramach okresu odnowienia jest ponownie wykorzystywany bez zapisywania nagłówków odpowiedzi.
- Polityka domeny obsługuje automatyczne eTLD+1, zweryfikowaną stałą domenę oraz tryb tylko host.
- `DeviceId` implementuje `hio_api_core::Extract`, odczytując identyfikator i flagi za pomocą `Ctx::attr`; gdy middleware nie jest zamontowany, generowana jest nowa tożsamość, a pliki cookie dostarczone przez klienta nie są uznawane za zaufane.

## Użycie

Poniższy przykład odpowiada plikowi `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Przykładowy dyspozytor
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

Wygenerowany dispatcher przekazuje wartość do funkcji biznesowej za pośrednictwem `Ext<DeviceId>`; `Ext` dereferencjuje się do ekstraktora:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` oraz `with_tld_level`; implementuje `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` oraz `fixed`; zwraca `CookieErr::BadDomain`, gdy nazwa jest nieprawidłowa.
- `CookieErr`: jest rzucany, gdy nazwa lub domena są nieprawidłowe albo gdy automatyczne eTLD+1 ma mniej niż 2 etykiety.
- `DeviceId`: `bin`, `as_b64`, `is_new` oraz `is_renew`; implementuje `Extract`.
- `DEVICE_ID_LEN`: długość w bajtach surowego identyfikatora.
