[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![лицензия](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Английский](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Упрощённый китайский](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware для куки устройства и извлекатель `DeviceId` для [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Устройство получает стабильный случайный идентификатор даже без входа в систему. Middleware разрешает идентификатор перед маршрутизацией, повторно выдаёт его, если дата выдачи превысила интервал обновления, и записывает результат в атрибуты запроса для чтения извлекателем.

## Основные возможности

- Используется единственная кука `i`, значение которой представляет собой base64url-кодирование без дополнения 16-байтового идентификатора, за которым следует 3-байтовая дата выдачи, без разделителя. Значение всегда состоит из 26 символов; префикс идентификатора при обновлении не меняется, что позволяет прокси-серверам на границе сети закреплять устройство за одним и тем же бэкендом.
- Отсутствующий или некорректный идентификатор заменяется случайными байтами. Отсутствие или повреждение даты выдачи сохраняет идентификатор и вызывает лишь повторную выдачу; повреждение в конце не приводит к потере идентификатора.
- Срок действия куки составляет 400 дней, с атрибутами `HttpOnly`, `Secure`, `Path=/` и `Partitioned`. В пределах интервала обновления кука переиспользуется без записи заголовков ответа.
- Политика доменов поддерживает автоматическое определение eTLD+1, проверенный фиксированный домен и режим только для хоста.
- `DeviceId` реализует `hio_api_core::Extract`, считывая идентификатор и флаги через `Ctx::attr`; если middleware не подключён, генерируется новый идентификатор, а куки, переданные клиентом, не доверяются.

## Использование

Приведённый ниже пример соответствует `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демо-диспетчер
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

Сгенерированный диспетчер передаёт значение в бизнес-функцию через `Ext<DeviceId>`; `Ext` разыменовывается в экстрактор:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` и `with_tld_level`; реализует `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` и `fixed`; возвращает `CookieErr::BadDomain`, если имя некорректно.
- `CookieErr`: возникает, если имя или домен некорректны, либо автоматический eTLD+1 содержит менее 2 меток.
- `DeviceId`: `bin`, `as_b64`, `is_new` и `is_renew`; реализует `Extract`.
- `DEVICE_ID_LEN`: длина идентификатора в байтах.
