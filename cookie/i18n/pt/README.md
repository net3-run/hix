[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglês](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chinês simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware de Cookie de dispositivo e extrator de `DeviceId` do [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

O dispositivo obtém uma identidade aleatória estável mesmo sem login. O middleware resolve a identidade antes do roteamento, reenvia-a quando a data de emissão ultrapassa o intervalo de renovação e grava o resultado nos atributos da requisição para que o extrator possa lê-lo.

## Principais recursos

- Utiliza apenas um Cookie `i`, cujo valor é a codificação base64url sem preenchimento de um identificador de dezesseis bytes, seguida por três bytes da data de emissão, sem separadores. O valor tem sempre vinte e seis caracteres; o prefixo do identificador permanece inalterado na renovação, permitindo que um proxy de borda fixe um dispositivo ao mesmo backend.
- Se o identificador estiver ausente ou for inválido, é substituído por bytes aleatórios. Se a data de emissão estiver ausente ou corrompida, o identificador é mantido e apenas o reenvio é acionado; danos na parte final não causam perda da identidade.
- O Cookie tem validade de quatrocentos dias e inclui `HttpOnly`, `Secure`, `Path=/` e `Partitioned`. Dentro do intervalo de renovação, é reutilizado sem gravar cabeçalho de resposta.
- A política de domínio suporta domínio principal automático, domínio fixo validado e modo apenas host.
- `DeviceId` implementa `hio_api_core::Extract` e lê o identificador e as flags por meio de `Ctx::attr`; quando o middleware não está montado, uma nova identidade é gerada, sem confiar nos Cookies do cliente.

## Uso

O exemplo a seguir corresponde a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distribuidor de demonstração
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

O distribuidor gerado passa o valor à função de negócio como `Ext<DeviceId>`; `Ext` é desreferenciado para o extrator:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfaces

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` e `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` e `fixed`; se o nome for inválido, retorna `CookieErr::BadDomain`.
- `CookieErr`: nome ou domínio inválidos, ou número de rótulos do domínio principal automático menor que 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` e `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: comprimento em bytes do identificador original.
