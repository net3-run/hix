[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licencia](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angol](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Egyszerűsített kínai](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

A [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) eszközközvetítőprogramja és `DeviceId` kinyerője.

Egy eszköz bejelentkezés nélkül is stabil véletlen azonosítót kap. A közvetítőprogram az azonosítót a továbbítás előtt feloldja, majd ha a kiállítási dátum meghaladja a megújítási időszakot, újra kiadja azt, és az eredményt kérésattribútumokba írja, hogy a kinyerő elolvashassa.

## Alapvető funkciók

- Egyetlen `i` sütit használ, amelynek értéke egy 16 bájtos azonosító padded nélküli base64url kódolása, amelyet egy 3 bájtos kiállítási dátum követ, elválasztó karakter nélkül. Az érték mindig 26 karakter hosszú; az azonosító prefixe megújításkor sem változik, így a peremhálózati proxyk ugyanahhoz a háttérrendszerhez rögzíthetik az eszközt.
- Egy hiányzó vagy érvénytelen azonosítót véletlen bájtokkal helyettesít. Egy hiányzó vagy sérült kiállítási dátum esetén az azonosító megmarad, és csak az újraelosztás indul el; a farokrész sérülése esetén sem veszik el az azonosítót.
- A süti 400 napos érvényességi idővel rendelkezik, és `HttpOnly`, `Secure`, `Path=/`, valamint `Partitioned` beállításokkal van ellátva. A megújítási időszakon belül újrahasznosítják, anélkül, hogy válaszfejet írna.
- A domain-szabályzat támogatja az automatikus eTLD+1-et, az ellenőrzött rögzített domaint, valamint a csak gazdagépre korlátozott beállítást.
- A `DeviceId` megvalósítja a `hio_api_core::Extract` traitet, és a `Ctx::attr` segítségével olvassa ki az azonosítót és a flag-eket; ha a közvetítőprogram nincs telepítve, új azonosítót generál, és nem bízik meg a kliens által szolgáltatott sütikben.

## Használat

A következő példa az `examples/cookie.rs` fájlhoz tartozik.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demó diszpécser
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

A generált dispatcher az értéket `Ext<DeviceId>`-n keresztül adja át az üzleti funkciónak; az `Ext` dereferenciája az extractor-t adja:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` és `with_tld_level`; megvalósítja a `hio_srv::Layer`-t.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` és `fixed`; érvénytelen név esetén `CookieErr::BadDomain`-t ad vissza.
- `CookieErr`: akkor kerül kiváltásra, ha a név vagy a domain érvénytelen, illetve ha az automatikus eTLD+1 kevesebb mint 2 címkéből áll.
- `DeviceId`: `bin`, `as_b64`, `is_new` és `is_renew`; megvalósítja az `Extract`-et.
- `DEVICE_ID_LEN`: a nyers azonosító bájtban mért hossza.
