[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglés](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chinés simplificado](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware de cookies de dispositivo e extractor de `DeviceId` de [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

O dispositivo obtén unha identidade aleatoria estable aínda sen iniciar sesión. O middleware analiza a identidade antes de enrutar; cando a data de emisión supera o intervalo de renovación, reenvíaa e escribe o resultado nos atributos da solicitude para que o extractor o lea.

## Características principais

- Só se usa unha cookie `i`, cuxo valor é a codificación base64url sen recheo dun identificador de dezaseis bytes seguido dunha data de emisión de tres bytes, sen separador. O valor ten sempre vinte e seis caracteres; o prefixo do identificador consérvase na renovación, o que permite que un proxy de bordo vincule un dispositivo ao mesmo backend.
- Cando falta ou non é válido o identificador, substitúese por bytes aleatorios. Cando falta ou está danada a data de emisión, consérvase o identificador e só se desencadea un reenvío; os danos na parte final non fan perder a identidade.
- A cookie ten unha validez de catrocentos días e inclúe `HttpOnly`, `Secure`, `Path=/` e `Partitioned`. Dentro do intervalo de renovación reutilízase sen escribir cabeceiras de resposta.
- A estratexia de dominio admite o dominio principal automático, dominios fixos validados e modo só host.
- `DeviceId` implementa `hio_api_core::Extract` e le o identificador e os indicadores mediante `Ctx::attr`; se o middleware non está montado, xera unha identidade nova sen confiar nas cookies do cliente.

## Uso

O seguinte exemplo corresponde a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distribuidor de demostración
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

O distribuidor xerado pasa o valor á función de negocio mediante `Ext<DeviceId>`; `Ext` desreferénciase ata o extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfaz

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` e `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` e `fixed`; se o nome non é válido, devolve `CookieErr::BadDomain`.
- `CookieErr`: nome ou dominio non válidos, ou menos de 2 etiquetas no dominio principal automático.
- `DeviceId`: `bin`, `as_b64`, `is_new` e `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: lonxitude en bytes do identificador orixinal.
