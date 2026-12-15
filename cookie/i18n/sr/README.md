[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licenca](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Pojednostavljeni kineski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware za kolačiće uređaja i ekstraktor `DeviceId` za [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Uređaj dobija stabilan nasumični identitet čak i bez prijavljivanja. Middleware razrešava identitet pre usmeravanja, ponovo ga izdaje kada datum izdavanja premaši interval obnavljanja i zapisuje rezultat u atribute zahteva kako bi ga ekstraktor mogao pročitati.

## Osnovne funkcionalnosti

- Koristi se jedan kolačić `i`, čija je vrednost neispunjeno base64url kodiranje identifikatora dužine 16 bajtova, praćeno datumom izdavanja dužine 3 bajta, bez delimičnog znaka. Vrednost se uvek sastoji od 26 karaktera; prefiks identifikatora ostaje nepromenjen prilikom obnavljanja, što omogućava graničnim proksijima da vežu uređaj za isti backend.
- Nedostajući ili nevažeći identifikator zamenjuje se nasumičnim bajtovima. Nedostajući ili oštećeni datum izdavanja čuva identifikator i samo pokreće ponovno izdavanje; oštećenje na kraju ne dovodi do gubitka identiteta.
- Kolačić ima period važenja od 400 dana i sadrži oznake `HttpOnly`, `Secure`, `Path=/` i `Partitioned`. Tokom intervala obnavljanja ponovo se koristi bez pisanja zaglavlja odgovora.
- Politika domena podržava automatsko eTLD+1, potvrđeni fiksni domen i samo host.
- `DeviceId` implementira `hio_api_core::Extract`, čitajući identifikator i zastave putem `Ctx::attr`; kada middleware nije montiran, generiše se novi identitet, a kolačići koje šalje klijent se ne smatraju pouzdanim.

## Korišćenje

Sledeći primer odgovara datoteci `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispečer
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

Генерисани диспачер прослеђује вредност пословној функцији преко `Ext<DeviceId>`; `Ext` се дереференцира на екстрактор:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` и `with_tld_level`; реализује `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` и `fixed`; враћа `CookieErr::BadDomain` када је назив неважећи.
- `CookieErr`: подиже се када су назив или домен неважећи, или када аутоматски eTLD+1 има мање од 2 ознаке.
- `DeviceId`: `bin`, `as_b64`, `is_new` и `is_renew`; реализује `Extract`.
- `DEVICE_ID_LEN`: дужина у бајтовима сировог идентификатора.
