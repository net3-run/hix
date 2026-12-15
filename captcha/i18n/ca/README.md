[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglès](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Xinès simplificat](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

L'extractor de credencials de reintent de captcha per a [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Després que una trucada retorni un estat de captcha, el navegador reinicia la sol·licitud amb la credencial de verificació a l'encapçalament `c`. L'extractor descodifica aquest encapçalament en un `CaptchaToken`, de manera que el nucli RPC no necessita coneixement d'aquest camp de negoci.

## Funcionalitats principals

- Descodifica l'encapçalament `c` com a base64url sense farciment, rebutjant el farciment, els caràcters aliens i els bits finals no nuls.
- Quan l'encapçalament és absent, l'extracció retorna un marcador d'absència; quan l'encapçalament és present però buit o mal format, retorna `State::ArgsInvalid` — els dos casos són distingibles.
- `require` retorna `State::Captcha` quan no hi ha cap credencial; aquest error d'estat es pot convertir en qualsevol resultat de negoci mitjançant `?`.
- `CAPTCHA_HEADER` proporciona el nom de l'encapçalament per utilitzar-lo amb `allow_header` de CORS i en les proves.

## Ús

Els exemples següents corresponen a `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Despatxador de demostració
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funció de negoci: transmet la credencial mitjançant `?`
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

El despatxador generat transmet la credencial a la funció de negoci mitjançant `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Quan muntis `hio_srv_mw::Cors`, utilitza `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` per permetre l'encapçalament de la sol·licitud de reintent.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` i `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: el nom de l'encapçalament de la sol·licitud.
