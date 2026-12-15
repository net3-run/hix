[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licència](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglès](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Xinès simplificat](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

El middleware de galetes de dispositiu i l'extractor `DeviceId` per a [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Un dispositiu obté una identitat aleatòria estable fins i tot sense iniciar sessió. El middleware resol la identitat abans de l'enrutejament, la torna a emetre quan la data d'emissió supera l'interval de renovació i escriu el resultat en els atributs de la sol·licitud perquè l'extractor el pugui llegir.

## Funcionalitats principals

- S'utilitza una única galeta `i`, amb un valor que és la codificació base64url sense rellení d'un identificador de 16 bytes seguit d'una data d'emissió de 3 bytes, sense cap delimitador. El valor sempre té 26 caràcters; el prefix de l'identificador no canvia en renovar, cosa que permet als proxies de vora associar un dispositiu al mateix backend.
- Un identificador absent o no vàlid es substitueix per bytes aleatoris. Una data d'emissió absent o corrupta conserva l'identificador i només desencadena la reemissió; la corrupció al final no fa perdre la identitat.
- La galeta té un període de validesa de 400 dies amb `HttpOnly`, `Secure`, `Path=/` i `Partitioned`. Dins de l'interval de renovació, es reutilitza sense escriure capçaleres de resposta.
- La política de domini admet eTLD+1 automàtic, un domini fix validat i només host.
- `DeviceId` implementa `hio_api_core::Extract`, llegint l'identificador i les banderes mitjançant `Ctx::attr`; quan el middleware no està muntat, es genera una nova identitat i no es confia en les galetes proporcionades pel client.

## Ús

L'exemple següent correspon a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Despatxador de demostració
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

El despachador generat transmet el valor a la funció de negoci mitjançant `Ext<DeviceId>`; `Ext` es desreferencia a l'extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` i `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` i `fixed`; retorna `CookieErr::BadDomain` quan el nom no és vàlid.
- `CookieErr`: s'activa quan el nom o el domini no és vàlid, o quan l'eTLD+1 automàtic té menys de 2 etiquetes.
- `DeviceId`: `bin`, `as_b64`, `is_new` i `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: la longitud en bytes de l'identificador brut.
