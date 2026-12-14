[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Íslenska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Tækja-Cookie-millihlutahugbúnaður og `DeviceId`-útdráttarbúnaður í [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Tæki getur fengið stöðugan handahæfigan auðkennara án skráningar. Millihlutahugbúnaðurinn greinir auðkennarann áður en leiðin er valin, endursendir hann þegar útgáfudagurinn fer yfir endurnýjunartíma og skrifar niðurstöðuna í beiðnueiginleika svo útdráttarbúnaðurinn geti lesið hana.

## Helstu eiginleikar

- Notað er aðeins einn `i`-Cookie; gildið er base64url-kóðun sextán baita auðkennara án fyllingar, fylgt þremur baita útgáfudegi, án aðskiljanda. Gildið er fast á tuttuga og sex stafi. Forskeyti auðkennarans helst óbreytt við endurnýjun, þann veg jaðargáttin festir tæki við sama bakenda.
- Ef auðkennarinn vantar eða er ógildur er honum skipt út fyrir handahæfilega baita. Ef útgáfudagurinn vantar eða er skemmdur er auðkennarinn haldinn óbreyttur og aðeins endursending er virkuð; skemmdir á enda gildisins valda ekki tapi á auðkennaranum.
- Cookie-ið gildir í fjörhundrað daga og ber `HttpOnly`, `Secure`, `Path=/` og `Partitioned`. Innan endurnýjunartímans er það endurnýtt án þess að svarhaus sé skrifaður.
- Lénstefan styður sjálfvirkt aðallén, staðfest fast lén og vélanafn aðeins.
- `DeviceId` útfærir `hio_api_core::Extract` og les auðkennara og merki með `Ctx::attr`; ef millihlutahugbúnaðurinn er ekki festur er nýr auðkenni búið til og klenti-Cookie er ekki treyst.

## Notkun

Dæmið hér á eftir samsvarar `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Sýnidæmi um dreifingarbúnað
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

Dreifingarbúnaðurinn sem er búið til miðlar gildinu til viðskiptafallsins með `Ext<DeviceId>`, þar sem `Ext` vísar til útdráttarbúnaðarins:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Viðmót

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` og `with_tld_level`; útfærir `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` og `fixed`; ef nafnið er ógilt er `CookieErr::BadDomain` skilað.
- `CookieErr`: nafnið eða lénið er ógilt, eða fjöldi lénmerkinga í sjálfvirku aðalléninu er minna en 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` og `is_renew`; útfærir `Extract`.
- `DEVICE_ID_LEN`: fjöldi baita í upprunalega auðkennaranum.
