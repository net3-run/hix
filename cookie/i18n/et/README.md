[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![litsents](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglise](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Lihtsustatud hiina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Seadme küpsise vahenditarkvara ja `DeviceId`-ekstraktor [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) jaoks.

Seade omandab stabiilse juhusliku identiteedi isegi ilma sisselogimata. Vahenditarkvara lahendab identiteedi enne suunamist, väljastab selle uuesti, kui väljastamise kuupäev ületab uuendamisperioodi, ning kirjutab tulemuse päringu atribuutidesse, et ekstraktor saaks seda lugeda.

## Põhifunktsioonid

- Kasutatakse üht `i` küpsist, mille väärtuseks on 16-baidise identifikaatori ja 3-baidise väljastamise kuupäeva pakkimata base64url-kodeering ilma eraldajata. Väärtus on alati 26 tähemärki pikk; uuendamisel jääb identifikaatori eesliide muutumatuks, mis võimaldab servaproksiidel seadme sama tagaplaadini fikseerida.
- Puuduv või kehtetu identifikaator asendatakse juhuslike baididega. Puuduv või kahjustatud väljastamise kuupäev säilitab identifikaatori ja käivitab ainult uue väljastamise; lõpus toimunud kahjustus ei kaota identiteeti.
- Küpsise kehtivusaeg on 400 päeva ning see hõlmab atribute `HttpOnly`, `Secure`, `Path=/` ja `Partitioned`. Uuendamisperioodi jooksul kordkasutatakse seda ilma vastuse päiseid kirjutamata.
- Domeenipoliitika toetab automaatset eTLD+1, valideeritud fikseeritud domeeni ja ainult hosti domeeni.
- `DeviceId` rakendab `hio_api_core::Extract`-i, lugedes identifikaatori ja lipud `Ctx::attr` kaudu; kui vahenditarkvara ei ole paigaldatud, genereeritakse uus identiteet ja kliendi esitatud küpsiseid ei usaldata.

## Kasutamine

Järgnev näide vastab failile `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demodispetšer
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

Genereritud dispäiter edastab väärtuse ärifunktsioonile `Ext<DeviceId>` kaudu; `Ext` lahneb ekstraktoriks:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ja `with_tld_level`; rakendab `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ja `fixed`; tagastab `CookieErr::BadDomain`, kui nimi on kehtetu.
- `CookieErr`: tekib, kui nimi või domeen on kehtetu või kui automaatsel eTLD+1-l on vähem kui 2 märki.
- `DeviceId`: `bin`, `as_b64`, `is_new` ja `is_renew`; rakendab `Extract`.
- `DEVICE_ID_LEN`: tooridentifikaatori baitepikkus.
