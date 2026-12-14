[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Zjednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Cookie middleware pre zariadenia a extraktor `DeviceId` v [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Zariadenie môže získať stabilnú náhodnú identitu aj bez prihlásenia. Middleware pred smerovaním rozoberie identitu; ak je dátum vydania starší ako interval obnovy, identita sa odošle znova a výsledok sa zapíše do atribútov požiadavky, odkiaľ ho prečíta extraktor.

## Kľúčové vlastnosti

- Používa sa iba jeden súbor cookie `i`, ktorého hodnota je bezvýplňové base64url zakódovanie šestnásťbajtového identifikátora, za ktorým nasledujú tri bajty dátumu vydania, bez deliteľa. Hodnota má pevne stanovených dvadsaťšesť znakov; predpona identifikátora zostáva pri obnove nezmenená, vďaka čomu okrajový proxy môže zariadenie priradiť k rovnakému backendu.
- Ak identifikátor chýba alebo je neplatný, nahradí sa náhodnými bajtmi. Ak dátum vydania chýba alebo je poškodený, identifikátor sa zachová a spustí sa iba opätovné odoslanie; poškodenie koncových znakov nespôsobí stratu identity.
- Súbor cookie má platnosť štyristo dní a obsahuje atribúty `HttpOnly`, `Secure`, `Path=/` a `Partitioned`. V rámci intervalu obnovy sa opätovne používa bez zapisovania hlavičky do odpovede.
- Stratégia domény podporuje automatickú hlavnú doménu, overenú pevnú doménu a režim iba hostiteľa.
- `DeviceId` implementuje `hio_api_core::Extract` a prostredníctvom `Ctx::attr` načítava identifikátor a príznaky; ak nie je middleware namontovaný, vygeneruje novú identitu a nedôveruje súborom cookie od klienta.

## Použitie

Nasledujúci príklad zodpovedá súboru `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ukážkový dispečer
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

Vygenerovaný dispečer odovzdáva hodnotu aplikačnej funkcii pomocou `Ext<DeviceId>`; `Ext` sa dereferencuje na extraktor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Rozhrania

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` a `with_tld_level`; implementuje `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` a `fixed`; pri neplatnom názve vráti `CookieErr::BadDomain`.
- `CookieErr`: neplatný názov alebo doména, prípadne počet úrovní automaticky určenej hlavnej domény je menší ako 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` a `is_renew`; implementuje `Extract`.
- `DEVICE_ID_LEN`: počet bajtov pôvodného identifikátora.
