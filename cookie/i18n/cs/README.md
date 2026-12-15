[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Zjednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware pro soubory cookie zařízení a extraktor `DeviceId` pro [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Zařízení získá stabilní náhodnou identitu i bez přihlášení. Middleware identitu vyřeší před směrováním, převydá ji, pokud datum vydání překročí interval obnovy, a zapíše výsledek do atributů požadavku pro čtení extraktorem.

## Hlavní funkce

- Používá se jediný soubor cookie `i`, jehož hodnota je nezaplněné base64url kódování 16-byte identifikátoru následovaného 3-byte datem vydání, bez oddělovače. Hodnota má vždy 26 znaků; prefix identifikátoru zůstává při obnově beze změny, což umožňuje okrajovým proxy připoutat zařízení ke stejnému backendu.
- Chybějící nebo neplatný identifikátor je nahrazen náhodnými bajty. Chybějící nebo poškozené datum vydání zachovává identifikátor a spouští pouze převydání; poškození na konci identitu neztratí.
- Soubor cookie má 400denní platnost s příznaky `HttpOnly`, `Secure`, `Path=/` a `Partitioned`. Během intervalu obnovy se znovu používá bez zápisu odpovědních hlaviček.
- Doménová politika podporuje automatické eTLD+1, ověřenou pevnou doménu a pouze hostitele.
- `DeviceId` implementuje `hio_api_core::Extract`, čte identifikátor a příznaky pomocí `Ctx::attr`; pokud middleware není namontován, vygeneruje se nová identita a soubory cookie dodané klientem nejsou důvěryhodné.

## Použití

Následující příklad odpovídá souboru `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ukázkový dispatcher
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

Vygenerovaný dispatcher předává hodnotu obchodní funkci prostřednictvím `Ext<DeviceId>`; `Ext` se dereferencuje na extraktor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` a `with_tld_level`; implementuje `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` a `fixed`; vrací `CookieErr::BadDomain`, pokud je název neplatný.
- `CookieErr`: vyvolává se, pokud je název nebo doména neplatná, nebo pokud automatické eTLD+1 obsahuje méně než 2 značky.
- `DeviceId`: `bin`, `as_b64`, `is_new` a `is_renew`; implementuje `Extract`.
- `DEVICE_ID_LEN`: délka surového identifikátoru v bytech.
