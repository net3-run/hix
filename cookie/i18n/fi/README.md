[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englanti](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Yksinkertaistettu kiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) -laitteen Cookie-keskitin ja `DeviceId`-poimija.

Laitteet voivat saada vakaan satunnaisen tunnisteen myös ilman kirjautumista. Keskitin käsittelee tunnisteen ennen reititystä, lähettää sen uudelleen, jos julkaisupäivä ylittää uudistamisvälin, ja kirjoittaa tuloksen pyyntöattribuuttiin poimijan luettavaksi.

## Keskeiset ominaisuudet

- Käytetään vain yhtä `i`-Cookiea, jonka arvo koostuu kuudestatoista tavusta muodostuvasta täydentämättömästä base64url-koodatussa tunnisteesta ja sitä seuraavasta kolmen tavun julkaisupäivästä ilman erottimia. Arvo on aina 26 merkkiä pitkä. Tunnisteen etuliike pysyy uudistamisen yhteydessä ennallaan, minkä ansiosta reunaoperaattori voi sitoa laitteen samaan taustajärjestelmään.
- Jos tunniste puuttuu tai on virheellinen, se korvataan satunnaisilla byteilla. Jos julkaisupäivä puuttuu tai on vioittunut, tunniste säilytetään ja vain uudelleenlähetys käynnistetään; loppuosan vioittuminen ei aiheuta tunnisteen menettämistä.
- Cookie on voimassa 400 päivää, ja sen asetukset ovat `HttpOnly`, `Secure`, `Path=/` ja `Partitioned`. Uudistamisvälin sisällä sitä käytetään uudelleen kirjoittamatta vastausotsakkeita.
- Domeenipolitiikka tukee automaattista päädomenia, tarkistettua kiinteää domenia sekä pelkkää isäntänimeä.
- `DeviceId` toteuttaa `hio_api_core::Extract` ja lukee tunnisteen sekä merkit `Ctx::attr`:n kautta. Jos keskitintä ei ole liitetty, se luo uuden tunnisteen eikä luota asiakkaan Cookie-tietoihin.

## Käyttö

Seuraava esimerkki vastaa kohtaa `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Esittelyjakaja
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

Luotu jakaja välittää arvon liiketoimintafunktiolle `Ext<DeviceId>`:n kautta, ja `Ext` dereferenssaa sen poimijaksi:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Rajapinnat

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ja `with_tld_level`; toteuttaa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ja `fixed`; virheellinen nimi palauttaa `CookieErr::BadDomain`.
- `CookieErr`: virheellinen nimi tai domeeni, tai automaattisen päädomenin tasonumerot ovat alle 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` ja `is_renew`; toteuttaa `Extract`.
- `DEVICE_ID_LEN`: alkuperäisen tunnisteen tavumäärä.
