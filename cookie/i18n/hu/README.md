[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angol](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Egyszerűsített kínai](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

A [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) eszközös Cookie-közvetítője és `DeviceId`-kinyerője.

Az eszköz bejelentkezés nélkül is stabil, véletlenszerű azonosítót kaphat. A közvetítő az útvonalazás előtt feloldja az azonosítót; ha a kibocsátási napja túl régi a megújítási intervallumhoz, újra elküldi, és az eredményt kérésattribútumba írja, amelyet a kinyerő olvashat.

## Főbb jellemzők

- Csak egyetlen `i` Cookie-t használ; az érték egy tizenhat bájtos azonosító kitöltés nélküli base64url-kódolása, amelyet három bájtos kibocsátási nap követ, elválasztó nélkül. Az érték hossza mindig huszonhat karakter; az azonosító előtagja megújításkor változatlan marad, így a peremi proxy ugyanahhoz a háttérrendszerhez rögzít egy adott eszközt.
- Hiányzó vagy érvénytelen azonosító esetén véletlenszerű bájtokkal helyettesítik. Hiányzó vagy sérült kibocsátási nap esetén az azonosítót megtartják, és csak az újbóli elküldést indítják el; a végén jelentkező sérülés nem okoz azonosító-veszteséget.
- A Cookie érvényességi ideje négyszáz nap, `HttpOnly`, `Secure`, `Path=/` és `Partitioned` attribútumokkal. A megújítási intervallumon belüli újratelepítéskor nem írják a válaszfejet.
- A domain-stratégia támogatja az automatikus fődomaint, az ellenőrzött rögzített domain és a kizárólag gazdagépnél való használat.
- A `DeviceId` megvalósítja a `hio_api_core::Extract`-et, és a `Ctx::attr` segítségével olvassa ki az azonosítót és a jelzőket; ha a közvetítő nincs csatolva, új azonosítót generál, és nem bízik meg a kliens Cookie-jában.

## Használat

A következő példa az `examples/cookie.rs` fájlban található.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Bemutató diszpécser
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

A generált diszpécser az `Ext<DeviceId>`-en keresztül adja át az értéket az üzleti funkciónak; az `Ext` dereferenciálja a kinyerőt:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfészek

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` és `with_tld_level`; megvalósítja a `hio_srv::Layer`-t.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` és `fixed`; érvénytelen név esetén `CookieErr::BadDomain`-t ad vissza.
- `CookieErr`: érvénytelen név vagy domain, illetve az automatikus fődomain címkéinek száma kevesebb mint 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` és `is_renew`; megvalósítja az `Extract`-et.
- `DEVICE_ID_LEN`: az eredeti azonosító bájthossza.
