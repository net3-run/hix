[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![licenza](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chinés simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

O extractor de credenciais de reintento de captcha para [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Despois de que unha chamada devolve un estado de captcha, o navegador reintenta a operación coa credencial de verificación no cabeceiro `c`. O extractor descodifica ese cabeceiro nun `CaptchaToken`, de modo que o núcleo RPC non precisa coñecer este ámbito de negocio.

## Funcionalidades principais

- Descodifica o cabeceiro `c` como base64url sen recheo, rexeitando recheos, caracteres alleos e bits finais distintos de cero.
- Cando o cabeceiro está ausente, a extracción devolve un marcador nulo; cando está presente pero baleiro ou mal formado, devolve `State::ArgsInvalid` — os dous casos poden distinguirse.
- `require` devolve `State::Captcha` cando non hai ningunha credencial; este erro de estado pode converterse en calquera resultado de negocio mediante `?`.
- `CAPTCHA_HEADER` fornece o nome do cabeceiro para o uso con `allow_header` de CORS e nas probas.

## Uso

Os exemplos seguintes corresponden a `examples/captcha.rs`.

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

O despachador xerado transmite a credencial á función de negocio mediante `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Ao montar `hio_srv_mw::Cors`, use `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` para permitir o cabaceiro da solicitude de repetición.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` e `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: o nome do cabaceiro da solicitude.
