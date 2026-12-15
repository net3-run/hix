[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Enhetens informasjonskapsel-middleware og `DeviceId`-ekstraktor for [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

En enhet får en stabil tilfeldig identitet selv uten innlogging. Middleware-en løser opp identiteten før routing, utsteder den på nytt når utstedelsesdatoen overskrider fornyelsesintervallet, og skriver resultatet inn i forespørselsattributter for at ekstraktoren skal kunne lese dem.

## Hovedfunksjoner

- Det brukes én enkelt `i`-informasjonskapsel, med en verdi som er upadde base64url-koding av en 16-byte-identifikator etterfulgt av en 3-byte-utstedelsesdato, uten skillemerke. Verdien er alltid 26 tegn; identifikatorprefikset forblir uendret ved fornyelse, slik at edge-proksier kan forankre en enhet til samme backend.
- Manglende eller ugyldig identifikator erstattes med tilfeldige bytes. Manglende eller skadet utstedelsesdato bevarer identifikatoren og utløser kun pånytt utstedelse; skade i slutten medfører ikke tap av identiteten.
- Informasjonskapselen har en 400-dagers gyldighetsperiode med `HttpOnly`, `Secure`, `Path=/` og `Partitioned`. Innenfor fornyelsesintervallet gjenbrukes den uten å skrive responsheaders.
- Domenepolicyen støtter automatisk eTLD+1, validering av fast domene og kun vert.
- `DeviceId` implementerer `hio_api_core::Extract` og leser identifikator og flagg via `Ctx::attr`; når middleware-en ikke er montert genereres en ny identitet, og klient-leverte informasjonskapsler stoles ikke på.

## Bruk

Følgende eksempel samsvarer med `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-dispatcher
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

Den genererte dispatcheren sender verdien til forretningsfunksjonen via `Ext<DeviceId>`; `Ext` derefereres til ekstraktoren:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` og `with_tld_level`; implementerer `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` og `fixed`; returnerer `CookieErr::BadDomain` når navnet er ugyldig.
- `CookieErr`: kastes når navnet eller domenet er ugyldig, eller den automatiske eTLD+1-en har færre enn 2 etiketter.
- `DeviceId`: `bin`, `as_b64`, `is_new` og `is_renew`; implementerer `Extract`.
- `DEVICE_ID_LEN`: byteantallet til den rå identifikatoren.
