[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Английский](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Китайский (упрощённый)](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware для Cookie устройств в [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) и извлечение `DeviceId`.

Даже без входа в систему устройство получает стабильный случайный идентификатор. Middleware разбирает его до маршрутизации и при превышении интервала продления отправляет Cookie повторно; результат записывается в атрибуты запроса для чтения извлечением.

## Основные особенности

- Используется только один Cookie `i`: значение — unpadded base64url 16-байтного идентификатора, за которым следуют 3 байта даты выдачи без разделителя. Длина значения фиксирована — 26 символов. Префикс идентификатора при продлении не меняется, и пограничный прокси привязывает устройство к одному бэкенду.
- При отсутствии или некорректности идентификатора он заменяется случайными байтами. При отсутствии или повреждении даты выдачи идентификатор сохраняется и инициируется только повторная отправка; повреждение хвоста не приводит к потере идентичности.
- Срок действия Cookie — 400 дней, флаги `HttpOnly`, `Secure`, `Path=/`, `Partitioned`. В пределах интервала продления Cookie переиспользуется без записи в заголовки ответа.
- Политика доменов поддерживает автоматическое определение основного домена, проверенный фиксированный домен и режим только хоста.
- `DeviceId` реализует `hio_api_core::Extract` и считывает идентификатор и флаги через `Ctx::attr`; если middleware не подключён, генерируется новый идентификатор, а Cookie от клиента не доверяется.

## Использование

Приведённый ниже пример соответствует файлу `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрационный диспетчер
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

Сгенерированный диспетчер передаёт значение бизнес-функции через `Ext<DeviceId>`; `Ext` разыменовывается до извлечения:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфейс

- `CookieI`: методы `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` и `with_tld_level`; реализует `hio_srv::Layer`.
- `CookieDomain`: варианты `AUTO_TLD`, `HOST_ONLY` и `fixed`; при некорректном имени возвращается `CookieErr::BadDomain`.
- `CookieErr`: некорректное имя или домен, либо число меток при автоматическом определении основного домена меньше 2.
- `DeviceId`: методы `bin`, `as_b64`, `is_new` и `is_renew`; реализует `Extract`.
- `DEVICE_ID_LEN`: длина исходного идентификатора в байтах.
