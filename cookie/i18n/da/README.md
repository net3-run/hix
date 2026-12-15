[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licens](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middelware til enhedscookies og `DeviceId`-ekstraktor til [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

En enhed får en stabil tilfældig identitet selv uden logind. Middelwaren resolverer identiteten før routing, genudsteder den, når udstedelsesdatoen overstiger fornyelsesintervallet, og skriver resultatet i anmodningsattributter, så ekstraktoren kan læse det.

## Kernefunktioner

- Der bruges en enkelt `i`-cookie med en værdi, der er base64url-kodningen uden padding af en 16-bytes identifikator efterfulgt af en 3-bytes udstedelsesdato, uden skilletegn. Værdien er altid 26 tegn; identifikatorens præfiks forbliver uændret ved fornyelse, så kantenproksier kan forankre en enhed til samme backend.
- En manglende eller ugyldig identifikator erstattes med tilfældige bytes. En manglende eller beskadiget udstedelsesdato bevarer identifikatoren og udløser kun genudstedelse; beskadigelse i enden mister ikke identiteten.
- Cookieen har en gyldighedsperiode på 400 dage med `HttpOnly`, `Secure`, `Path=/` og `Partitioned`. Inden for fornyelsesintervallet genbruges den uden at skrive svarhoveder.
- Domænepolitikken understøtter automatisk eTLD+1, et valideret fast domæne og kun vært.
- `DeviceId` implementerer `hio_api_core::Extract` og læser identifikatoren og flags via `Ctx::attr`; når middelwaren ikke er monteret, genereres en ny identitet, og klientleverede cookies tillides ikke.

## Brug

Følgende eksempel svarer til `examples/cookie.rs`.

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

Den genererede dispatcher sender værdien til forretningsfunktionen via `Ext<DeviceId>`; `Ext` derefererer til ekstraktoren:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` og `with_tld_level`; implementerer `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` og `fixed`; returnerer `CookieErr::BadDomain`, når navnet er ugyldigt.
- `CookieErr`: udløses, når navnet eller domænet er ugyldigt, eller den automatiske eTLD+1 har færre end 2 labels.
- `DeviceId`: `bin`, `as_b64`, `is_new` og `is_renew`; implementerer `Extract`.
- `DEVICE_ID_LEN`: bytelængden af den rå identifikator.
