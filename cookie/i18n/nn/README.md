[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Forenkla kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Midlaren for einingskaker og `DeviceId`-ekstraktoren for [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Ei eining får ein stabil, tilfeldig identitet sjølv utan innlogging. Midlaren løyser identiteten før ruting, gjev han ut på nytt når utferingsdatoen overstig fornyingsintervallet, og skriv resultatet inn i førespurnadsattributta slik at ekstraktoren kan lese det.

## Hovudfunksjonar

- Det blir brukt éi `i`-kake, med ein verdi som er base64url-koding utan utfylling av ein 16 bytes lang identifikator etterfølgd av ein 3 bytes lang utferingsdato, utan skiljeteikn. Verdien er alltid 26 teikn; identifikatorprefikset er uendra ved fornying, noko som gjer at kantproksiar kan knyte ei eining til same backend.
- Manglande eller ugyldig identifikator blir erstatta med tilfeldige byte. Manglande eller skada utferingsdato bevarar identifikatoren og utløyser berre ny utfering; skade i slutten fører ikkje til at identiteten går tapt.
- Kaken har ei gyldigheitsperiode på 400 dagar med `HttpOnly`, `Secure`, `Path=/` og `Partitioned`. Innom fornyingsintervallet blir han brukt om att utan at det skrivast svarhovud.
- Domainpolicyen støttar automatisk eTLD+1, eit validert fast domene og berre vert.
- `DeviceId` implementerer `hio_api_core::Extract` og les identifikatoren og flagga via `Ctx::attr`; når midlaren ikkje er montert, blir ein ny identitet generert, og kaker tilsendt frå klienten blir ikkje tillit til.

## Bruk

Følgjande døme svarer til `examples/cookie.rs`.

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

Den genererte dispatcharen reikar verdien til forretningsfunksjonen via `Ext<DeviceId>`; `Ext` derefererer til ekstraktoren:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` og `with_tld_level`; implementerer `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` og `fixed`; returnerer `CookieErr::BadDomain` når namnet er ugyldig.
- `CookieErr`: vert kasta når namnet eller domenet er ugyldig, eller den automatiske eTLD+1-en har færre enn to etikettar.
- `DeviceId`: `bin`, `as_b64`, `is_new` og `is_renew`; implementerer `Extract`.
- `DEVICE_ID_LEN`: byteleddet til den rå identifikatoren.
