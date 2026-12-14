[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chino simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware de cookies de dispositivo y extractor de `DeviceId` de [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

El dispositivo puede obtener una identidad aleatoria estable incluso sin iniciar sesión. El middleware analiza la identidad antes del enrutamiento; si la fecha de emisión supera el intervalo de renovación, se reemite, y el resultado se escribe en los atributos de la solicitud para que lo lea el extractor.

## Características principales

- Utiliza una única cookie `i`, cuyo valor es una codificación base64url sin relleno de un identificador de dieciséis bytes, seguida de tres bytes con la fecha de emisión, sin separadores. El valor tiene una longitud fija de veintiséis caracteres; el prefijo del identificador no cambia durante la renovación, lo que permite a un proxy de borde fijar un dispositivo en el mismo backend.
- Si el identificador falta o es inválido, se sustituye por bytes aleatorios. Si la fecha de emisión falta o está dañada, se conserva el identificador y solo se activa la reemisión; un daño en el tramo final no provoca pérdida de identidad.
- La cookie tiene una validez de cuatrocientos días y lleva `HttpOnly`, `Secure`, `Path=/` y `Partitioned`. Dentro del intervalo de renovación se reutiliza sin escribir en el encabezado de respuesta.
- La política de dominio admite dominio principal automático, dominio fijo verificado y modo solo host.
- `DeviceId` implementa `hio_api_core::Extract` y lee el identificador y los indicadores a través de `Ctx::attr`; si el middleware no está montado, genera una nueva identidad y no confía en las cookies del cliente.

## Uso

El siguiente ejemplo corresponde a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distribuidor de demostración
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

El distribuidor generado pasa el valor a la función de negocio mediante `Ext<DeviceId>`; `Ext` se desreferencia al extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfaz

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` y `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` y `fixed`; si el nombre no es válido, devuelve `CookieErr::BadDomain`.
- `CookieErr`: nombre o dominio no válidos, o número de etiquetas del dominio principal automático inferior a 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` e `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: longitud en bytes del identificador original.
