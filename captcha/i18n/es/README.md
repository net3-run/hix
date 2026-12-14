[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chino simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extractor de credenciales de reintentos de CAPTCHA de [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Tras la llamada que devuelve el estado del CAPTCHA, el navegador reenvía la solicitud colocando la credencial de verificación en el encabezado `c`. El extractor decodifica dicho encabezado en un `CaptchaToken`, de modo que el núcleo RPC no necesita conocer este campo de negocio.

## Características principales

- Decodifica el encabezado `c` como base64url sin relleno, rechazando rellenos, caracteres ajenos y bits finales distintos de cero.
- Si falta este encabezado, se extrae un marcador vacío; si el encabezado existe pero está vacío o es inválido, se devuelve `State::ArgsInvalid`, lo que permite distinguir ambos casos.
- Cuando no hay credenciales, `require` devuelve `State::Captcha`; este error de estado puede convertirse en cualquier resultado de negocio mediante `?`.
- `CAPTCHA_HEADER` proporciona el nombre del encabezado, lo que facilita su uso en `allow_header` de CORS y en pruebas.

## Uso

El siguiente ejemplo corresponde a `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distribuidor de demostración
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Función de negocio: transmite la credencial mediante `?`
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

El distribuidor generado entrega la credencial a la función de negocio como `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Al montar `hio_srv_mw::Cors`, utilice `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` para permitir el encabezado de reintentos.

## Interfaz

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` y `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: nombre del encabezado de solicitud.
