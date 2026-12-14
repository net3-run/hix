[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglès](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![xinès simplificat](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware de galetes per a dispositius i extractor de `DeviceId` de [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Un dispositiu pot obtenir una identitat aleatòria estable encara que no hagi iniciat sessió. Abans d'encaminar la sol·licitud, el middleware analitza la identitat; si la data d'emissió supera l'interval de renovació, la torna a enviar i escriu el resultat en els atributs de la sol·licitud perquè l'extractor els pugui llegir.

## Característiques principals

- Només utilitza una galeta `i` codificada en base64url sense farciment, que conté un identificador de setze octets seguit d'una data d'emissió de tres octets, sense cap separador. El valor té sempre vint-i-sis caràcters; el prefix de l'identificador es manté inalterat durant la renovació, de manera que els proxies de vora poden associar un dispositiu al mateix backend.
- Si l'identificador falta o no és vàlid, se substitueix per bytes aleatoris. Si la data d'emissió falta o està danyada, es conserva l'identificador i només es desencadena una reemissió; els danys a la part final no fan perdre la identitat.
- La galeta té una vigència de quatre-cents dies i inclou `HttpOnly`, `Secure`, `Path=/` i `Partitioned`. Si es reutilitza dins de l'interval de renovació, no s'escriu cap capçalera de resposta.
- L'estratègia de dominis admet el domini principal automàtic, dominis fixes validats i només l'host.
- La implementació de `DeviceId` compleix `hio_api_core::Extract` i llegeix l'identificador i els indicadors mitjançant `Ctx::attr`; si el middleware no està muntat, genera una identitat nova i no confia en les galetes del client.

## Ús

L'exemple següent correspon a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distribuidor de demostració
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

El distribuidor generat passa el valor a les funcions de negoci mitjançant `Ext<DeviceId>`; `Ext` es desreferencia fins a l'extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfícies

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` i `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` i `fixed`; si el nom no és vàlid, retorna `CookieErr::BadDomain`.
- `CookieErr`: nom o domini no vàlid, o menys de 2 etiquetes en el domini principal automàtic.
- `DeviceId`: `bin`, `as_b64`, `is_new` i `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: nombre d'octets de l'identificador original.
