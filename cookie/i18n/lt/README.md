[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licencija](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglų](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Paprastoji kinų](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Įrenginio slapukų tarpinė ir `DeviceId` ekstraktorius skirtas [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Įrenginys įgauna stabilią atsitiktinę tapatybę net nes prisijungus. Tarpinė išsprendžia tapatybę prieš maršrutavimą, išduoda ją iš naujo, kai išdavimo data viršija atnaujinimo intervalą, ir įrašo rezultatą į užklausos atributus, kad ekstraktorius galėtų juos perskaityti.

## Pagrindinės funkcijos

- Naudojamas vienas `i` slapukas, kurio vertė – 16 baitų identifikatoriaus base64url kodavimas be papildymo, po kurio seka 3 baitų išdavimo data, be atskirties. Vertė visada yra 26 simboliai; identifikatoriaus priešdalis atnaujinant lieka nepakeista, todėl galiniai tarpiniai serveriai gali pririšti įrenginį prie to paties galinio serverio.
- Trūkstamas arba netinkamas identifikatorius pakeičiamas atsitiktiniais baitais. Trūkstama arba sugadinta išdavimo data išsaugo identifikatorių ir tik sukelia išdavimą iš naujo; sugadinimas gale nepraranda tapatybės.
- Slapukas turi 400 dienų galiojimo laikotarpį su `HttpOnly`, `Secure`, `Path=/` ir `Partitioned` atributais. Per atnaujinimo intervalą jis naudojamas iš naujo, nerašant atsakymo antraščių.
- Domeno politika palaiko automatinį eTLD+1, patvirtintą fiksuotą domeną ir tik hostą.
- `DeviceId` įgyvendina `hio_api_core::Extract`, skaitydamas identifikatorių ir žymas per `Ctx::attr`; kai tarpinė nėra įdiegta, generuojama nauja tapatybė, o kliento pateikti slapukai nelaikomi patikimais.

## Naudojimas

Paskesnis pavyzdys atitinka `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispečeris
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

Sugeneruotas dispečeris perduoda vertę verslo funkcijai per `Ext<DeviceId>`; `Ext` atskaituojamas į ekstraktorių:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ir `with_tld_level`; implementuoja `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ir `fixed`; grąžina `CookieErr::BadDomain`, kai pavadinimas negalioja.
- `CookieErr`: išmetamas, kai pavadinimas arba domenas negalioja, arba automatinis eTLD+1 turi mažiau nei 2 ženkleliai.
- `DeviceId`: `bin`, `as_b64`, `is_new` ir `is_renew`; implementuoja `Extract`.
- `DEVICE_ID_LEN`: neapdoroto identifikatoriaus baitų ilgis.
