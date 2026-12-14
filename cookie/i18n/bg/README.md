[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Английски](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Китайски](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Междупрограмата за Cookie на устройства и екстракторът `DeviceId` на [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Устройството получава стабилна случаена идентичност дори без вписване. Междупрограмата разпознава идентичността преди маршрутизацията, преиздава я, когато датата на издаване превиши интервала за подновяване, и записва резултата в атрибутите на заявката, за да бъде прочетен от екстрактора.

## Основни характеристики

- Използва се само един Cookie `i`, със стойност – непълнен base64url код на шестнадесет-байтова идентичност, последван от три-байтова дата на издаване, без разделител. Стойността е винаги двадесет и шест символа; префиксът на идентичността остава непроменен при подновяване и ръбовите прокси използват това, за да фиксират устройство към същия backend.
- Когато идентичността липсва или е невалидна, се замества със случайни байтове. Когато датата на издаване липсва или е повредена, идентичността се запазва, задейства се само преиздаване и повреда в края не води до загуба на идентичността.
- Валидността на Cookie-то е четиристот дни, с `HttpOnly`, `Secure`, `Path=/` и `Partitioned`. При повтарно използване в рамките на интервала за подновяване не се записват заглавки на отговора.
- Домейнната политика поддържа автоматичен основен домейн, валидиран фиксиран домейн и само хост.
- `DeviceId` реализира `hio_api_core::Extract`, прочита идентичност и знаци чрез `Ctx::attr`; при липса на монтирана междупрограма генерира нова идентичност и не се доверява на клиентския Cookie.

## Използване

Следният пример съответства на `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстративен диспечер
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

Генерираният диспечер предава стойността на бизнес функцията чрез `Ext<DeviceId>`, а `Ext` декреферира до екстрактора:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфейс

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` и `with_tld_level`; реализира `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` и `fixed`; при невалидно име връща `CookieErr::BadDomain`.
- `CookieErr`: невалидно име или домейн, или брой на етикетите на автоматичния основен домейн е под 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` и `is_renew`; реализира `Extract`.
- `DEVICE_ID_LEN`: байтова дължина на суровата идентичност.
