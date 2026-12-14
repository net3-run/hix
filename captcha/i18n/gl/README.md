[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chinés simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extractora de credenciais de reintento do captcha de [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Tras chamar e obter o estado do captcha, o navegador insire a credencial de verificación no cabezal `c` e reintenta. A extractora descodifica ese cabezal en `CaptchaToken`, polo que o núcleo RPC non precisa coñecer este campo de negocio.

## Características principais

- Descodifica o cabezal `c` mediante base64url sen recheo e rexeita recheo, caracteres distintos e bits finais distintos de cero.
- Cando falta o cabezal, extrae un marcador baleiro; se o cabezal existe pero está baleiro ou é inválido, devolve `State::ArgsInvalid`, polo que ambos os casos poden distinguirse.
- `require` devolve `State::Captcha` cando non hai credenciais; este erro de estado pode converterse en calquera resultado de negocio mediante `?`.
- `CAPTCHA_HEADER` proporciona o nome do cabezal, o que facilita o seu uso con `allow_header` de CORS e nas probas.

## Uso

O seguinte exemplo corresponde a `examples/captcha.rs`.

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

// Función de negocio: transmite a credencial mediante `?`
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

O distribuidor xerado pasa a credencial á función de negocio como `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Cando se monta `hio_srv_mw::Cors`, utilice `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` para permitir o cabezal das solicitudes de reintento.

## Interfaz

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` e `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: nome do cabezal da solicitude.
