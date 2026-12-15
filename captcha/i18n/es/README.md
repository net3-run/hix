[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

El extractor de credenciales de reintento de captcha para [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Después de que una llamada devuelve un estado de captcha, el navegador reintenta con la credencial de verificación en el encabezado `c`. El extractor decodifica dicho encabezado en un `CaptchaToken`, de modo que el kernel RPC no necesita conocer este campo de negocio.

## Características principales

- Decodifica el encabezado `c` como base64url sin relleno, rechazando el relleno, caracteres ajenos y bits finales distintos de cero.
- Cuando el encabezado está ausente, la extracción produce un marcador nulo; cuando el encabezado está presente pero vacío o malformado, devuelve `State::ArgsInvalid` — los dos casos son distinguibles.
- `require` devuelve `State::Captcha` cuando no hay credencial presente; este error de estado puede convertirse en cualquier resultado de negocio mediante `?`.
- `CAPTCHA_HEADER` proporciona el nombre del encabezado para su uso con `allow_header` de CORS y en pruebas.

## Uso

Los ejemplos siguientes corresponden a `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Despachador de demostración
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Función de negocio: pasar la credencial mediante `?`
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

El despachador generado entrega la credencial a la función de negocio mediante `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Al montar `hio_srv_mw::Cors`, use `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` para permitir el encabezado de la solicitud de reintento.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` y `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: el nombre del encabezado de la solicitud.
