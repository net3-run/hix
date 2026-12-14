[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![forenkla kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Cookie-middleware for einingar og ein `DeviceId`-ekstraktor i [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Einingar kan få ein stabil, tilfeldig identitet sjølv utan å logge inn. Middleware-n tolkar identiteten før rutinga, sender han på nytt når utferingsdatoen er eldre enn fornyingsintervallet, og skriv resultatet inn i førespurnadsattributta slik at ekstraktoren kan lese han.

## Hovudtrekk

- Berre éin `i`-cookie blir brukt. Verdien er base64url-koding utan utfylling av eit seksten byte stort identifikator, etterfølgd av ein trebyte-utferingsdato utan skiljeteikn. Verdien er alltid tjueseks teikn lang. Identifikatorprefiksen blir uendra ved fornying, slik at kanteproksyar kan knyte ei eining til same backend.
- Dersom identifikatoren manglar eller er ugyldig, blir han erstatta med tilfeldige byte. Dersom utferingsdatoen manglar eller er skadd, blir identifikatoren halden, og det utløser berre ei ny utsending. Skadar i slutten fører ikkje til at identiteten går tapt.
- Cookieen er gyldig i fire hundre dagar og har `HttpOnly`, `Secure`, `Path=/` og `Partitioned`. Innan fornyingsintervallet blir han brukt på nytt utan å skrive noko i svarhovudet.
- Domenestrategien støttar automatisk hovudomene, validerte faste domenar og berre vertsnamn.
- `DeviceId` implementerer `hio_api_core::Extract` og les identifikatoren og flagga via `Ctx::attr`. Dersom middleware ikkje er montert, blir ein ny identitet generert, og cookies frå klienten blir ikkje tillit til.

## Bruk

Dømet nedanfor svarar til `examples/cookie.rs`.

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

Den genererte distributøren gjev verdien vidare til forretningsfunksjonen som `Ext<DeviceId>`, der `Ext` blir avreferert til ekstraktoren:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Grensesnitt

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` og `with_tld_level`; implementerer `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` og `fixed`; returnerer `CookieErr::BadDomain` dersom namnet er ugyldig.
- `CookieErr`: ugyldig namn eller domene, eller færre enn to nivå i det automatiske hovudområdet.
- `DeviceId`: `bin`, `as_b64`, `is_new` og `is_renew`; implementerer `Extract`.
- `DEVICE_ID_LEN`: talet på byte i den opphavlege identifikatoren.
