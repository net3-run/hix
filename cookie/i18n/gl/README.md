[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chinés simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# Tradución

O middleware de cookies de dispositivo e o extractor `DeviceId` para [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Un dispositivo obtén unha identidade aleatoria estable mesmo sen iniciar sesión. O middleware resolve a identidade antes de enrutar, reemítea cando a data de emisión supera o intervalo de renovación e escribe o resultado nos atributos da solicitude para que o extractor o poida ler.

## Funcionalidades principais

- Úsase unha única cookie `i`, cun valor que consiste na codificación base64url sen recheo dun identificador de 16 bytes seguido dunha data de emisión de 3 bytes, sen ningún delimitador. O valor ten sempre 26 caracteres; o prefixo do identificador permanece inalterado durante a renovación, o que permite que os proxies de bordura vinculen un dispositivo ao mesmo backend.
- Un identificador ausente ou inválido substitúese por bytes aleatorios. Unha data de emisión ausente ou danada conserva o identificador e só desencadea a reemisión; unha corrupción na parte final non fai perder a identidade.
- A cookie ten un período de validez de 400 días e inclúe `HttpOnly`, `Secure`, `Path=/` e `Partitioned`. Dentro do intervalo de renovación, reutilízase sen escribir cabeceiras de resposta.
- A política de dominio admite automaticamente eTLD+1, un dominio fixo validado e unicamente o host.
- `DeviceId` implementa `hio_api_core::Extract` e le o identificador e as bandeiras mediante `Ctx::attr`; cando o middleware non está montado, xérase unha identidade nova e non se confía nas cookies proporcionadas polo cliente.

## Uso

O seguinte exemplo corresponde a `examples/cookie.rs`.

```rust
Tradución

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Despachador de demostración
Tradución

Tradución
  Tradución
    Tradución
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Tradución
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

O despachante xerado pasa o valor á función de negocio mediante `Ext<DeviceId>`; `Ext` desreferénciase ao extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` e `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` e `fixed`; devolve `CookieErr::BadDomain` cando o nome non é válido.
- `CookieErr`: xérase cando o nome ou o dominio non son válidos, ou cando o eTLD+1 automático ten menos de 2 etiquetas.
- `DeviceId`: `bin`, `as_b64`, `is_new` e `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: a lonxitude en bytes do identificador en bruto.
