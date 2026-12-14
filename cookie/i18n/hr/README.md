[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Pojednostavljeni kineski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Uređajni cookie middleware i izvlačivač `DeviceId` iz [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Uređaj može dobiti stabilan nasumični identitet i bez prijave. Middleware analizira identitet prije usmjeravanja, ponovno ga izdaje kada datum izdavanja premaši razdoblje obnove te rezultat zapisuje u značajke zahtjeva kako bi izvlačivač mogao pročitati.

## Ključne značajke

- Koristi se samo jedan cookie `i`, čija je vrijednost base64url-kodirani bezdodatni šesnaestobajtni identifikator nakon kojeg slijede trobajtni datum izdavanja, bez razdjelnika. Vrijednost uvijek ima dvadeset šest znakova; prefiks identifikatora ostaje nepromijenjen tijekom obnove, pa granični proksi na temelju toga uređaj veže za isti backend.
- Ako identifikator nedostaje ili je nevaljan, zamjenjuje se nasumičnim bajtovima. Ako datum izdavanja nedostaje ili je oštećen, identifikator se zadržava i pokreće se samo ponovno izdavanje; oštećenje završnog dijela ne dovodi do gubitka identiteta.
- Cookie vrijedi četiristo dana i ima oznake `HttpOnly`, `Secure`, `Path=/` i `Partitioned`. Unutar razdoblja obnove ponovno se upotrebljava bez pisanja u zaglavlje odgovora.
- Politika domene podržava automatski glavni domen, provjereni fiksni domen i samo domenu hosta.
- `DeviceId` implementira `hio_api_core::Extract` i putem `Ctx::attr` čita identifikator i zastavice; ako middleware nije postavljen, generira se novi identitet, a cookie klijenta ne smatra se pouzdanim.

## Upotreba

Sljedeći primjer odgovara datoteci `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstracijski distributer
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

Generirani distributer proslijeđuje vrijednost poslovnoj funkciji kao `Ext<DeviceId>`, pri čemu se `Ext` dereferencira na izvlačivač:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfejsi

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` i `with_tld_level`; implementira `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` i `fixed`; ako je naziv nevaljan, vraća `CookieErr::BadDomain`.
- `CookieErr`: nevaljan naziv ili domen, odnosno manje od 2 oznake automatskog glavnog domena.
- `DeviceId`: `bin`, `as_b64`, `is_new` i `is_renew`; implementira `Extract`.
- `DEVICE_ID_LEN`: broj bajtova izvornog identifikatora.
