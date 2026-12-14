[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Cinese semplificato](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware per i cookie del dispositivo ed estrattore `DeviceId` di [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Anche senza aver effettuato l'accesso, un dispositivo può ottenere un'identità casuale stabile. Il middleware analizza l'identità prima del routing; se la data di emissione supera l'intervallo di rinnovo, la reinvia e scrive il risultato negli attributi della richiesta, in modo che l'estrattore possa leggerlo.

## Caratteristiche principali

- Utilizza un unico cookie `i`, il cui valore è una codifica base64url senza padding di un identificatore a sedici byte, seguita da tre byte con la data di emissione, senza separatori. Il valore è fisso a ventisei caratteri; il prefisso dell'identificatore rimane invariato durante il rinnovo, consentendo al proxy periferico di associare un dispositivo allo stesso backend.
- Se l'identificatore è mancante o non valido, viene sostituito con byte casuali. Se la data di emissione è mancante o danneggiata, l'identificatore viene conservato e si attiva solo il reinvio; un danno alla parte finale non comporta la perdita dell'identità.
- Il cookie ha una validità di quattrocento giorni e include `HttpOnly`, `Secure`, `Path=/` e `Partitioned`. Se viene riutilizzato entro l'intervallo di rinnovo, non vengono scritti header di risposta.
- La politica di dominio supporta il dominio principale automatico, i domini fissi verificati e la modalità solo host.
- `DeviceId` implementa `hio_api_core::Extract` e legge l'identificatore e i flag tramite `Ctx::attr`; se il middleware non è montato, genera una nuova identità senza fidarsi dei cookie del client.

## Utilizzo

L'esempio seguente corrisponde a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distributore di esempio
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

Il distributore generato passa il valore alla funzione di business tramite `Ext<DeviceId>`; `Ext` lo dereferenzia all'estrattore:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfacce

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` e `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` e `fixed`; se il nome non è valido, restituisce `CookieErr::BadDomain`.
- `CookieErr`: nome o dominio non validi, oppure il numero di etichette del dominio principale automatico è inferiore a 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` e `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: lunghezza in byte dell'identificatore originale.
