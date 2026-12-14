[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Zjednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware pro cookies zařízení a extraktor `DeviceId` z balíčku [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Zařízení získává stabilní náhodnou identitu i bez přihlášení. Middleware identitu rozluští před zpracováním trasy, při překročení intervalu pro obnovení ji znovu odešle a výsledek zapíše do atributů požadavku, odkud jej čte extraktor.

## Klíčové vlastnosti

- Používá se jediný cookie `i`, jehož hodnota je bezvýplňový base64url kód šestnáctibajtového identifikátoru doplněný o třibajtové datum vydání, bez oddělovačů. Hodnota má vždy 26 znaků; předpona identifikátoru se při obnovování nemění, takže okrajový proxy může díky tomu přiřadit stejné zařízení ke stejnému backendu.
- Chybějící nebo neplatný identifikátor se nahradí náhodnými bajty. Chybějící nebo poškozené datum vydání identifikátor ponechá a spustí pouze opětovné odeslání – poškození závěru proto nevede ke ztrátě identity.
- Cookie platí čtyři sta dní a nese značky `HttpOnly`, `Secure`, `Path=/` a `Partitioned`. Během intervalu pro obnovení se znovu používá bez zápisu do hlaviček odpovědi.
- Strategie domén podporuje automatickou hlavní doménu, ověřenou pevnou doménu i režim pouze hostitele.
- `DeviceId` implementuje `hio_api_core::Extract` a přes `Ctx::attr` čte identifikátor i příznaky; pokud middleware není namontován, vygeneruje novou identitu a cookie od klienta nebere za důvěryhodný.

## Použití

Následující příklad odpovídá souboru `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ukázkový distributor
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

Vygenerovaný distributor předává hodnotu aplikační funkci jako `Ext<DeviceId>`; `Ext` se dereferencuje na extraktor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Rozhraní

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` a `with_tld_level`; implementuje `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` a `fixed`; při neplatném názvu vrátí `CookieErr::BadDomain`.
- `CookieErr`: neplatný název nebo doména, případně automatická hlavní doména s méně než 2 úrovněmi.
- `DeviceId`: `bin`, `as_b64`, `is_new` a `is_renew`; implementuje `Extract`.
- `DEVICE_ID_LEN`: počet bajtů původního identifikátoru.
