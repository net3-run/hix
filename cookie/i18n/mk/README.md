[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Мејлварската програма за колачиња на уредот и екстракторот `DeviceId` за [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Уредот добива стабилна случајна идентификација дури и без најавување. Мејлварската програма ја разрешува идентификацијата пред рутирањето, ја издава повторно кога датумот на издавање го надминува интервалот за обновување и го запишува резултатот во атрибутите на барањето за екстракторот да го прочита.

## Основни карактеристики

- Се користи едно колаче `i`, чија вредност претставува бездополнето base64url кодирање на 16-бајтен идентификатор проследен со 3-бајтен датум на издавање, без разделувач. Вредноста секогаш има 26 знаци; префиксот на идентификаторот останува непроменет при обновувањето, овозможувајќи им на крајните прокси-сервери да го врзат уредот за истата задна страна.
- Недостапниот или неважечки идентификатор се заменува со случајни бајтови. Недостапниот или оштетен датум на издавање го зачувува идентификаторот и предизвикува само повторно издавање; оштетувањето на крајот не ја губи идентификацијата.
- Колачето има важечност од 400 дена со `HttpOnly`, `Secure`, `Path=/` и `Partitioned`. Во рамките на интервалот за обновување се користи повторно без запишување заглавија во одговорот.
- Политиката за домен поддржува автоматско eTLD+1, потврден фиксен домен и само-домаќин.
- `DeviceId` го имплементира `hio_api_core::Extract`, читајќи го идентификаторот и знаците преку `Ctx::attr`; кога мејлварската програма не е монтирана, се генерира нова идентификација, а колачињата доставени од клиентот не се сметаат за доверливи.

## Употреба

Следниов пример соодветствува на `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демо диспечер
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

Генерираниот диспечер ја пренесува вредноста до деловната функција преку `Ext<DeviceId>`; `Ext` се дереференцира до екстракторот:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` и `with_tld_level`; имплементира `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` и `fixed`; враќа `CookieErr::BadDomain` кога името е неважечко.
- `CookieErr`: се појавува кога името или доменот се неважечки, или кога автоматскиот eTLD+1 има помалку од 2 ознаки.
- `DeviceId`: `bin`, `as_b64`, `is_new` и `is_renew`; имплементира `Extract`.
- `DEVICE_ID_LEN`: должината во бајти на необработениот идентификатор.
