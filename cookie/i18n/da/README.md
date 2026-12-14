[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Kinesisk (forenklet)](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Enheds-Cookie-middleware og `DeviceId`-ekstraktor i [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Enhed kan få en stabil, tilfældig identitet uden at være logget ind. Middleware'en analyserer identiteten før routing, genudsteder den, når udløbsdatoen overskrider fornyelsesintervallet, og skriver resultatet til forespørgselsattributter, så ekstraktoren kan læse det.

## Kernegenskaber

- Der bruges kun én `i`-Cookie, hvis værdi er en base64url-kodet, udfyldningsfri sekvens bestående af et seksten-byte-identifikator efterfulgt af en tre-byte udløbsdato, uden skilletegn. Værdien er altid 26 tegn lang. Identifikatorens præfiks forbliver uændret ved fornyelse, så edge-proxyer kan knytte en enhed til den samme backend.
- Hvis identifikatoren mangler eller er ugyldig, erstattes den med tilfældige bytes. Hvis udløbsdatoen mangler eller er beskadiget, bevares identifikatoren, og kun en genudstedelse udløses; beskadigelse af slutningen medfører ikke tab af identitet.
- Cookie'en er gyldig i 400 dage og har `HttpOnly`, `Secure`, `Path=/` og `Partitioned`. Inden for fornyelsesintervallet genbruges den uden at skrive responseheaders.
- Domænestyringen understøtter automatisk hoveddomæne, validerede faste domæner og kun-vært.
- `DeviceId` implementerer `hio_api_core::Extract` og læser identifikator og flag via `Ctx::attr`. Hvis middleware'en ikke er monteret, genereres en ny identitet, og klientens Cookie betragtes ikke som pålidelig.

## Brug

Følgende eksempel svarer til `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-distributør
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

Den genererede distributør overfører værdien til forretningsfunktionen som `Ext<DeviceId>`, hvor `Ext` dereferenceeres til ekstraktoren:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Grænseflader

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` og `with_tld_level`; implementerer `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` og `fixed`; returnerer `CookieErr::BadDomain`, hvis navnet er ugyldigt.
- `CookieErr`: ugyldigt navn eller domæne, eller antallet af labels i det automatiske hoveddomæne er mindre end 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` og `is_renew`; implementerer `Extract`.
- `DEVICE_ID_LEN`: antallet af bytes i den oprindelige identifikator.
