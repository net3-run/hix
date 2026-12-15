[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licenca](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Pojednostavljeni kineski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Srednji program za kolačiće uređaja i ekstraktor `DeviceId` za [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Uređaj dobiva stabilan nasumični identitet čak i bez prijavljivanja. Srednji program razrješava identitet prije usmjeravanja, ponovno ga izdaje kada datum izdavanja premaši interval obnavljanja te rezultat zapisuje u atribute zahtjeva kako bi ga ekstraktor mogao pročitati.

## Osnovne značajke

- Upotrebljava se jedan kolačić `i`, čija je vrijednost neispunjeno base64url kodiranje identifikatora od 16 bajtova, nakon kojeg slijedi datum izdavanja od 3 bajta, bez razdjelnika. Vrijednost uvijek ima 26 znakova; prefiks identifikatora ostaje nepromijenjen pri obnavljanju, što omogućava rubnim posrednicima da uređaj vežu za isti pozadinski poslužitelj.
- Nedostajući ili nevaljani identifikator zamjenjuje se nasumičnim bajtovima. Nedostajući ili oštećeni datum izdavanja čuva identifikator i samo pokreće ponovno izdavanje; oštećenje na kraju ne dovodi do gubitka identiteta.
- Kolačić ima razdoblje valjanosti od 400 dana te sadrži oznake `HttpOnly`, `Secure`, `Path=/` i `Partitioned`. Unutar intervala obnavljanja ponovno se upotrebljava bez pisanja zaglavlja odgovora.
- Politika domene podržava automatsko eTLD+1, provjereni fiksni domen i isključivo domenu hosta.
- `DeviceId` implementira `hio_api_core::Extract` te čita identifikator i zastave putem `Ctx::attr`; kada srednji program nije montiran, generira se novi identitet, a kolačići koje šalje klijent ne smatraju se pouzdanim.

## Upotreba

Sljedeći primjer odgovara datoteci `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo usmjeritelj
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

Generirani dispatcher proslijeđuje vrijednost poslovnoj funkciji putem `Ext<DeviceId>`; `Ext` se dereferencira na ekstraktor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` i `with_tld_level`; implementira `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` i `fixed`; vraća `CookieErr::BadDomain` kada je naziv nevaljan.
- `CookieErr`: podiže se kada su naziv ili domena nevaljani ili kada automatski eTLD+1 ima manje od 2 oznake.
- `DeviceId`: `bin`, `as_b64`, `is_new` i `is_renew`; implementira `Extract`.
- `DEVICE_ID_LEN`: duljina sirovog identifikatora u bajtovima.
