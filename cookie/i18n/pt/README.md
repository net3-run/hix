[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglês](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chinês Simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

O middleware de cookie de dispositivo e o extrator `DeviceId` para [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Um dispositivo obtém uma identidade aleatória estável mesmo sem fazer login. O middleware resolve a identidade antes do roteamento, reemite-a quando a data de emissão excede o intervalo de renovação e grava o resultado nos atributos da requisição para que o extrator possa lê-lo.

## Recursos Principais

- É usado um único cookie `i`, cujo valor é a codificação base64url sem preenchimento de um identificador de 16 bytes seguido por uma data de emissão de 3 bytes, sem delimitador. O valor sempre tem 26 caracteres; o prefixo do identificador permanece inalterado na renovação, permitindo que proxies de borda vinculem um dispositivo ao mesmo backend.
- Um identificador ausente ou inválido é substituído por bytes aleatórios. Uma data de emissão ausente ou corrompida preserva o identificador e aciona apenas a reemissão; a corrupção na parte final não resulta na perda da identidade.
- O cookie tem um período de validade de 400 dias com `HttpOnly`, `Secure`, `Path=/` e `Partitioned`. Dentro do intervalo de renovação, ele é reutilizado sem a necessidade de escrever cabeçalhos de resposta.
- A política de domínio suporta eTLD+1 automático, um domínio fixo validado e modo apenas para host.
- `DeviceId` implementa `hio_api_core::Extract`, lendo o identificador e as flags por meio de `Ctx::attr`; quando o middleware não está montado, uma nova identidade é gerada e os cookies fornecidos pelo cliente não são confiáveis.

## Uso

O exemplo a seguir corresponde a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Despachante de demonstração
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

O dispatcher gerado passa o valor para a função de negócio por meio de `Ext<DeviceId>`; `Ext` derefencia para o extrator:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` e `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` e `fixed`; retorna `CookieErr::BadDomain` quando o nome é inválido.
- `CookieErr`: lançado quando o nome ou o domínio é inválido, ou quando o eTLD+1 automático tem menos de 2 rótulos.
- `DeviceId`: `bin`, `as_b64`, `is_new` e `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: o comprimento em bytes do identificador bruto.
