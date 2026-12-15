[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licencia](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![zjednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware pre súbory cookie zariadenia a extraktor `DeviceId` pre [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Zariadenie získa stabilnú náhodnú identitu aj bez prihlásenia. Middleware identitu zistí pred smerovaním, opätovne ju vydá, keď je dátum vydania starší ako interval obnovy, a výsledok zapíše do atribútov požiadavky, odkiaľ ho prečíta extraktor.

## Hlavné funkcie

- Používa sa jediný súbor cookie `i`, ktorého hodnotou je 16-bajtový identifikátor zakódovaný pomocou base64url bez výplne, za ktorým bez oddeľovača nasleduje 3-bajtový dátum vydania. Hodnota má vždy 26 znakov; predpona identifikátora zostáva pri obnove nezmenená, čo okrajovým proxy serverom umožňuje priradiť zariadenie stále k rovnakému backendu.
- Chýbajúci alebo neplatný identifikátor sa nahradí náhodnými bajtmi. Chýbajúci alebo poškodený dátum vydania zachová identifikátor a spustí iba opätovné vydanie; poškodenie na konci hodnoty teda neznamená stratu identity.
- Súbor cookie má platnosť 400 dní a atribúty `HttpOnly`, `Secure`, `Path=/` a `Partitioned`. Počas intervalu obnovy sa opätovne používa bez zapisovania hlavičiek odpovede.
- Zásady domény podporujú automatické určenie eTLD+1, overenú pevnú doménu a režim iba pre hostiteľa.
- `DeviceId` implementuje `hio_api_core::Extract`, pričom identifikátor a príznaky číta pomocou `Ctx::attr`; ak middleware nie je pripojený, vygeneruje sa nová identita a súbory cookie dodané klientom sa nepovažujú za dôveryhodné.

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

Vygenerovaný dispečer odovzdáva hodnotu obchodnej funkcii prostredníctvom `Ext<DeviceId>`; `Ext` sa dereferencuje na extraktor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` a `with_tld_level`; implementuje `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` a `fixed`; vráti `CookieErr::BadDomain`, ak je názov neplatný.
- `CookieErr`: vyvolá sa, ak je názov alebo doména neplatná, alebo ak automatické eTLD+1 má menej ako 2 úrovne.
- `DeviceId`: `bin`, `as_b64`, `is_new` a `is_renew`; implementuje `Extract`.
- `DEVICE_ID_LEN`: dĺžka surového identifikátora v bajtoch.
