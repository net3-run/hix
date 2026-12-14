[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) – enhetenes Cookie-mellomlagringsmodul og `DeviceId`-ekstraktor.

Enheter kan oppnå en stabil, tilfeldig identitet selv uten pålogging. Mellomlagringsmodulen tolker identiteten før rutingen, sender den på nytt når utstedelsesdatoen har overstått fornyelsesintervallet, og skriver resultatet til forespørselsattributter for at ekstraktoren skal kunne lese det.

## Hovedtrekk

- Bruker kun én `i`-Cookie. Verdien er base64url-kodet uten utfylling, bestående av seksten bytes identifikator etterfulgt av tre bytes utstedelsesdato, uten skillemerke. Verdien er alltid tjueseks tegn lang. Identifikatorens prefiks forblir uendret ved fornyelse, slik at en edge-proxy kan knytte en enhet fast til samme backend.
- Hvis identifikatoren mangler eller er ugyldig, erstattes den med tilfeldige bytes. Hvis utstedelsesdatoen mangler eller er skadet, beholdes identifikatoren og bare en fornyelse utløses – skade på slutten fører ikke til identitetstap.
- Cookieen har en gyldighetsperiode på fire hundre dager og inneholder `HttpOnly`, `Secure`, `Path=/` og `Partitioned`. Den brukes på nytt innenfor fornyelsesintervallet uten at responsheadere skrives.
- Domenestrategien støtter automatisk hoveddomene, validerte faste domener og vertsnavn kun.
- `DeviceId` implementerer `hio_api_core::Extract` og leser identifikator og flagg via `Ctx::attr`. Hvis mellomlagringsmodulen ikke er montert, genereres en ny identitet, og klientens Cookie stoles det ikke på.

## Bruk

Følgende eksempel svarer til `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrasjonsdistributør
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

Den genererte distributøren overleverer verdien til forretningsfunksjonen som `Ext<DeviceId>`, der `Ext` derefereres til ekstraktoren:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Grensesnitt

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` og `with_tld_level`; implementerer `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` og `fixed`; returnerer `CookieErr::BadDomain` hvis navnet er ugyldig.
- `CookieErr`: ugyldig navn eller domene, eller antall etiketter i det automatiske hoveddomenet er mindre enn 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` og `is_renew`; implementerer `Extract`.
- `DEVICE_ID_LEN`: antall bytes i den opprinnelige identifikatoren.
