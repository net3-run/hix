![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licenza](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Cinese Semplificato](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Il middleware per i cookie del dispositivo e l'estrattore `DeviceId` per [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Un dispositivo ottiene un'identità casuale stabile anche senza effettuare l'accesso. Il middleware risolve l'identità prima del routing, la rielabora quando la data di emissione supera l'intervallo di rinnovo e scrive il risultato negli attributi della richiesta per l'estrattore.

## Funzionalità Principali

- Viene utilizzato un singolo cookie `i`, con un valore costituito dalla codifica base64url non padding di un identificatore di 16 byte seguito da una data di emissione di 3 byte, senza delimitatore. Il valore è sempre di 26 caratteri; il prefisso dell'identificatore rimane invariato durante il rinnovo, consentendo ai proxy di bordo di associare un dispositivo allo stesso backend.
- Un identificatore mancante o non valido viene sostituito con byte casuali. Una data di emissione mancante o corrotta preserva l'identificatore e attiva solo la rielaborazione; la corruzione alla fine non fa perdere l'identità.
- Il cookie ha un periodo di validità di 400 giorni con `HttpOnly`, `Secure`, `Path=/` e `Partitioned`. All'interno dell'intervallo di rinnovo, viene riutilizzato senza scrivere intestazioni di risposta.
- La politica del dominio supporta automaticamente eTLD+1, un dominio fisso validato e host-only.
- `DeviceId` implementa `hio_api_core::Extract`, leggendo l'identificatore e i flag tramite `Ctx::attr`; quando il middleware non è montato, viene generata una nuova identità e i cookie forniti dal client non sono considerati attendibili.

## Utilizzo

L'esempio seguente corrisponde a `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dispatcher di esempio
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

Il dispatcher generato passa il valore alla funzione di business tramite `Ext<DeviceId>`; `Ext` si dereferenzia all'extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` e `with_tld_level`; implementa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` e `fixed`; restituisce `CookieErr::BadDomain` quando il nome non è valido.
- `CookieErr`: sollevato quando il nome o il dominio non è valido, oppure quando l'eTLD+1 automatico ha meno di 2 etichette.
- `DeviceId`: `bin`, `as_b64`, `is_new` e `is_renew`; implementa `Extract`.
- `DEVICE_ID_LEN`: la lunghezza in byte dell'identificatore grezzo.
