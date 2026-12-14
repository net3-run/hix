[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Lihtsustatud hiina keel](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) seadme cookie' vahetarkvara ja `DeviceId`-ekstraaktor.

Seade saab sisselogimata oleku korral stabiilse juhusliku identiteedi. Vahetarkvara lahendab identiteedi enne marsruutimist, saadab uuesti, kui väljastamiskuupäev ületab uuendamisperioodi, ning kirjutab tulemuse päringu atribuutidesse, et ekstraaktor saaks seda lugeda.

## Põhijooned

- Kasutatakse ainult ühte `i`-cookie'd, mille väärtus on kuusteistbaidilise identifikatori täitmata base64url-kodeeringule järgnev kolmebaidiline väljastamiskuupäev, ilma eraldajata. Väärtus on fikseeritud kuuekümneksaks märgiks; uuendamisel jääb identifikatori eesliide muutumatuks, mille alusel servaproksi suunab seadme samale tagasüsteemile.
- Kui identifikator puudub või on ebaõige, asendatakse see juhuslike baitidega. Kui väljastamiskuupäev puudub või on kahjustatud, jäetakse identifikator alles ja käivitatakse ainult uuesti väljastamine; lõpukuju kahjustumine ei põhjusta identiteedi kaotamist.
- Cookie' kehtivusaeg on neli sada päeva ning sellel on lipud `HttpOnly`, `Secure`, `Path=/` ja `Partitioned`. Uuendamisperioodi jooksul toimuv korduskasutus ei kirjuta vastuse päise.
- Domeenipoliitika toetab automaatset peamist domeeni, kontrollitud fikseeritud domeeni ja ainult hosti režiimi.
- `DeviceId` realiseerib `hio_api_core::Extract` ja loeb identifikatori ning lipud `Ctx::attr` kaudu; kui vahetarkvara pole paigaldatud, genereeritakse uus identiteet ega usaldata kliendi cookie'd.

## Kasutamine

Järgmine näide vastab failile `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Näidisjaotur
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

Genereeritud jaotur edastab väärtuse `Ext<DeviceId>` abil ärifunktsioonile; `Ext` lahireferentseerib ekstraaktori juurde:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Liides

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ja `with_tld_level`; realiseerib `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ja `fixed`; ebaõige nime korral tagastab `CookieErr::BadDomain`.
- `CookieErr`: ebaõige nimi või domeen, või automaatse peamise domeeni siltade arv on vähem kui 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` ja `is_renew`; realiseerib `Extract`.
- `DEVICE_ID_LEN`: algse identifikatori baitepikkus.
