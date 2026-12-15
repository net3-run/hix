[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![licença](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglês](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chinês Simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

O extrator de credenciais de nova tentativa de captcha para [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Quando uma chamada retorna um status de captcha, o navegador faz nova tentativa com a credencial de verificação no cabeçalho `c`. O extrator decodifica esse cabeçalho em um `CaptchaToken`, de modo que o kernel RPC não precisa conhecer esse campo de negócio.

## Recursos Principais

- Decodifica o cabeçalho `c` como base64url sem preenchimento, rejeitando preenchimento, caracteres estranhos e bits finais não nulos.
- Quando o cabeçalho está ausente, a extração produz um marcador nulo; quando o cabeçalho está presente, mas vazio ou malformado, retorna `State::ArgsInvalid` — os dois casos são distinguíveis.
- `require` retorna `State::Captcha` quando nenhuma credencial está presente; esse erro de status pode ser convertido em qualquer resultado de negócio por meio de `?`.
- `CAPTCHA_HEADER` fornece o nome do cabeçalho para uso com `allow_header` do CORS e em testes.

## Uso

Os exemplos abaixo correspondem a `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Despachante de demonstração
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Função de negócio: repassa a credencial por meio de `?`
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

O despachante gerado repassa a credencial para a função de negócio por meio de `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Ao montar `hio_srv_mw::Cors`, use `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` para permitir o cabeçalho da solicitação de nova tentativa.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` e `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: o nome do cabeçalho de solicitação.
