[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licencia](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chino simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware de cookies de dispositivo y extractor `DeviceId` para [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Un dispositivo obtiene una identidad aleatoria estable incluso sin iniciar sesión. El middleware resuelve la identidad antes del enrutamiento, la vuelve a emitir cuando la fecha de emisión supera el intervalo de renovación y escribe el resultado en los atributos de la solicitud para que lo lea el extractor.

## Características principales

- Se utiliza una única cookie `i`, cuyo valor es la codificación base64url sin relleno de un identificador de 16 bytes seguido de una fecha de emisión de 3 bytes, sin delimitador. El valor siempre tiene 26 caracteres; el prefijo del identificador permanece inalterado durante la renovación, lo que permite a los proxies perimetrales fijar un dispositivo al mismo backend.
- Un identificador ausente o no válido se sustituye por bytes aleatorios. Una fecha de emisión ausente o dañada conserva el identificador y solo desencadena una nueva emisión; la corrupción al final no hace que se pierda la identidad.
- La cookie tiene un período de validez de 400 días con `HttpOnly`, `Secure`, `Path=/` y `Partitioned`. Dentro del intervalo de renovación, se reutiliza sin escribir encabezados de respuesta.
- La política de dominio admite eTLD+1 automático, un dominio fijo validado y el modo exclusivo del host.
- `DeviceId` implementa `hio_api_core::Extract` y lee el identificador y los indicadores mediante `Ctx::attr`; cuando el middleware no está montado, se genera una nueva identidad y no se confía en las cookies proporcionadas por el cliente.

## Uso

El siguiente ejemplo corresponde a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Despachador de demostración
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

El despachador generado pasa el valor a la función de negocio mediante `Ext<DeviceId>`; al desreferenciar `Ext`, se obtiene el extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` y `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` y `fixed`; devuelve `CookieErr::BadDomain` cuando el nombre no es válido.
- `CookieErr`: se produce cuando el nombre o el dominio no son válidos, o cuando el eTLD+1 automático tiene menos de 2 etiquetas.
- `DeviceId`: `bin`, `as_b64`, `is_new` y `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: la longitud en bytes del identificador sin procesar.
