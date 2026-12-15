[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![lisenssi](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Englanti](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Yksinkertaistettu kiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) -kirjaston laiteevästeväliohjelma ja `DeviceId`-erottaja.

Laite saa vakaan satunnaisen tunnisteen ilman kirjautumistakin. Väliohjelma ratkaisee tunnisteen ennen reititystä, uusii sen, kun myöntöpäivä ylittää uusintavälin, ja kirjoittaa tuloksen pyynnön attribuutteihin erottajan luettavaksi.

## Keskeiset ominaisuudet

- Käytetään yhtä `i`-evästettä. Arvo on 16 tavun tunnisteen ja 3 tavun myöntöpäivän täydentämättömän base64url-koodauksen yhdistelmä ilman erottelijaa. Arvo on aina 26 merkkiä; tunnisteen etuosaa ei muuteta uudistuksessa, joten reuna-proxyt voivat kiinnittää laitteen samaan taustapalvelimeen.
- Puuttuva tai virheellinen tunniste korvataan satunnaisilla tavuilla. Puuttuva tai vaurioitunut myöntöpäivä säilyttää tunnisteen ja laukaisee vain uudelleenmyöntämisen; päässä oleva vaurio ei menettä tunnistetta.
- Eväste on voimassa 400 päivää, ja siinä on `HttpOnly`, `Secure`, `Path=/` sekä `Partitioned`-ominaisuudet. Uusintavälin sisällä evästettä käytetään uudelleen ilman vastausotsakkeiden kirjoittamista.
- Aluemääräys tukee automaattista eTLD+1:ää, validoidun kiinteän alueen sekä vain isännän käytön.
- `DeviceId` toteuttaa `hio_api_core::Extract`-rajapinnan ja lukee tunnisteen sekä liput `Ctx::attr`-metodin kautta; jos väliohjelmaa ei ole asennettu, uusi tunnus generoidaan eikä asiakkaan toimittamia evästeitä luoteta.

## Käyttö

Seuraava esimerkki vastaa tiedostoa `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Esimerkkidispatcheri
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

Generoitu dispatchere välittää arvon liiketoimintafunktioon `Ext<DeviceId>`-tyypin kautta; `Ext` dereferensoidaan puristimeen:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ja `with_tld_level`; toteuttaa `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ja `fixed`; palauttaa `CookieErr::BadDomain`, jos nimi on virheellinen.
- `CookieErr`: heitetään, jos nimi tai verkkotunnus on virheellinen tai automaattinen eTLD+1 sisältää vähemmän kuin 2 tunnusta.
- `DeviceId`: `bin`, `as_b64`, `is_new` ja `is_renew`; toteuttaa `Extract`.
- `DEVICE_ID_LEN`: raakatunnisteen tavupituus.
