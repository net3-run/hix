[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglês](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chinês Simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extrator de credenciais de reenvio de captcha do [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Após a chamada retornar o estado do captcha, o navegador insere a credencial de verificação no cabeçalho `c` para reenviar a solicitação. O extrator decodifica esse cabeçalho em um `CaptchaToken`, de modo que o núcleo RPC não precisa conhecer esse campo de negócio.

## Principais características

- Decodifica o cabeçalho `c` como base64url sem preenchimento, rejeitando preenchimento, caracteres fora do alfabeto e bits finais não nulos.
- Na ausência desse cabeçalho, extrai um marcador vazio; se o cabeçalho existir, mas estiver vazio ou for inválido, retorna `State::ArgsInvalid`, permitindo distinguir os dois casos.
- `require` retorna `State::Captcha` quando não há credenciais; esse erro de estado pode ser convertido para qualquer resultado de negócio usando `?`.
- `CAPTCHA_HEADER` fornece o nome do cabeçalho, facilitando o uso em `allow_header` do CORS e em testes.

## Uso

O exemplo a seguir corresponde a `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstração do distribuidor
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Função de negócio: encadeia as credenciais com `?`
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

O distribuidor gerado entrega as credenciais à função de negócio como `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Ao montar o `hio_srv_mw::Cors`, use `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` para liberar o cabeçalho de reenvio.

## Interface

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` e `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: nome do cabeçalho da solicitação.
