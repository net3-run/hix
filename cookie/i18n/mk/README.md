[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англиски](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Поедноставен кинески](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) — среден слој за уредни колачиња и извлекувач `DeviceId`.

Уредот добива стабилна случајна идентичност дури и без најавување. Средниот слој ја анализира идентичноста пред рутирањето, ја испраќа повторно кога датумот на издавање го надминава периодот за обновување и го запишува резултатот во атрибутите на барањето за да може извлекувачот да го прочита.

## Главни карактеристики

- Се користи само едно колаче `i`; вредноста е base64url-енкодирање без дополнување на шеснаесетбајтен идентификатор проследен со трибајтен датум на издавање, без разделувачи. Вредноста секогаш е долга дваесет и шест знаци; префиксот на идентификаторот останува непроменет при обновување, па крајниот прокси врзува еден уред на иста задна страна.
- Кога идентификаторот недостасува или е неважечки, се заменува со случајни бајтови. Кога датумот на издавање недостасува или е оштетен, идентификаторот се задржува и се предизвикува само повторна испраќање; оштетување на крајот не доведува до губење на идентичноста.
- Колачето важи четиристотини дена и има атрибути `HttpOnly`, `Secure`, `Path=/` и `Partitioned`. Во рамките на периодот за обновување се повторува употребата без запишување заглавја на одговорот.
- Стратегијата за домени поддржува автоматски главен домен, проверен фиксен домен и само домаќин.
- `DeviceId` го имплементира `hio_api_core::Extract` и преку `Ctx::attr` го чита идентификаторот и ознаките; кога средниот слој не е монитран, се генерира нова идентичност, без доверба во колачето на клиентот.

## Употреба

Следниов пример одговара на `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрациски диспетчер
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

Генерираниот диспетчер ја предава вредноста на бизнис-функцијата преку `Ext<DeviceId>`; `Ext` се дереференцира до извлекувачот:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфејси

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` и `with_tld_level`; го имплементира `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` и `fixed`; кога името е неважечки, враќа `CookieErr::BadDomain`.
- `CookieErr`: неважечко име или домен, или бројот на ознаки на автоматскиот главен домен е помал од 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` и `is_renew`; го имплементира `Extract`.
- `DEVICE_ID_LEN`: должина во бајтови на оригиналниот идентификатор.
