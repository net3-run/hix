[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglų kalba](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Paprastoji kinų kalba](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) įrenginio slapukų tarpinis komponentas ir `DeviceId` išgavimo priemonė.

Prisijungimui nereikalingai įrenginys gali gauti stabilų atsitiktinį identitetą. Tarpinis komponentas išskiria identitetą prieš maršrutizavimą, o kai išdavimo data senesnė nei atnaujinimo intervalas, išsiunčia jį iš naujo ir įrašo rezultatą į užklausos atributus, kad jį galėtų perskaityti išgavimo priemonė.

## Pagrindinės savybės

- Naudojamas tik vienas `i` slapukas, kurio vertė – šešiolikos baitų identifikatoriaus be papildymo base64url koduotė, po jos seka trijų baitų išdavimo data, be jokių atskirtukų. Vertė visada turi dvidešimt šešis simbolius; atnaujinant identifikatoriaus priešdėlė lieka nepakitusi, todėl krašto tarpininkas gali prisišti tą patį įrenginį prie to patio galinio serverio.
- Trūkstamą arba netinkamą identifikatorių pakeičia atsitiktinai sugeneruoti baitai. Trūkstama arba sugadinta išdavimo data palieka identifikatorią ir sukelia tik pakartotinį išsiuntimą, todėl sugadinta galinė dalis nepraranda identiteto.
- Slapuko galiojimo laikas – keturi šimtai dienų; jį žymi `HttpOnly`, `Secure`, `Path=/` ir `Partitioned`. Per atnaujinimo intervalą slapukas naudojamas pakartotinai, todėl atsakymo antraštės nerašomos.
- Domeno strategija palaiko automatinį pagrindinį domeną, patikrintą fiksuotą domeną ir tik hosto domeną.
- `DeviceId` įgyvendina `hio_api_core::Extract` ir per `Ctx::attr` perskaito identifikatorių bei žymenis; jei tarpinis komponentas nepririštas, generuojamas naujas identitetas, o kliento slapukas nelaikomas patikimu.

## Naudojimas

Toliau pateiktas pavyzdys atitinka `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstracinis skirstytuvas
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

Sugeneruotas skirstytuvas perduoda vertę verslo funkcijai kaip `Ext<DeviceId>`, o `Ext` automatiškai atskaituoja į išgavimo priemonę:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Sąsajos

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ir `with_tld_level`; įgyvendina `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ir `fixed`; jei pavadinimas netinkamas, grąžina `CookieErr::BadDomain`.
- `CookieErr`: netinkamas pavadinimas arba domenas, arba automatinio pagrindinio domeno žymenų skaičius mažesnis nei 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` ir `is_renew`; įgyvendina `Extract`.
- `DEVICE_ID_LEN`: pradinio identifikatoriaus baitų ilgis.
