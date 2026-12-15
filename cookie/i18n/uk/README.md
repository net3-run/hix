[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англійська](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Спрощена китайська](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Посередник пристрійових куки та екстрактор `DeviceId` для [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Пристрій отримує стабільний випадковий ідентифікатор навіть без входу в систему. Посередник визначає ідентифікатор до маршрутизації, перевипускає його, коли дата випуску перевищує інтервал оновлення, і записує результат до атрибутів запиту для читання екстрактором.

## Основні функції

- Використовується один куки `i` зі значенням у вигляді незаповненого кодування base64url 16-байтового ідентифікатора, за яким слідує 3-байтова дата випуску, без роздільника. Значення завжди складається з 26 символів; префікс ідентифікатора залишається незмінним під час оновлення, що дозволяє граничним проксі-серверам прив'язувати пристрій до того самого бекенда.
- Відсутній або недійсний ідентифікатор замінюється випадковими байтами. Відсутня або пошкоджена дата випуску зберігає ідентифікатор і лише запускає перевипуск; пошкодження в кінці не призводить до втрати ідентифікатора.
- Куки має 400-денний період дії з параметрами `HttpOnly`, `Secure`, `Path=/` та `Partitioned`. У межах інтервалу оновлення він повторно використовується без запису заголовків відповіді.
- Політика домену підтримує автоматичне визначення eTLD+1, перевірений фіксований домен і режим «тільки хост».
- `DeviceId` реалізує `hio_api_core::Extract`, читаючи ідентифікатор і прапори через `Ctx::attr`; коли посередник не встановлено, створюється новий ідентифікатор, а куки, надані клієнтом, не довіряються.

## Використання

Наступний приклад відповідає `examples/cookie.rs`.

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

Згенерований диспетчер передає значення до бізнес-функції через `Ext<DeviceId>`; `Ext` розпаковується до екстрактора:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` та `with_tld_level`; реалізує `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` та `fixed`; повертає `CookieErr::BadDomain`, коли ім'я некоректне.
- `CookieErr`: виникає, коли ім'я або домен некоректні, або автоматичний eTLD+1 має менше ніж 2 мітки.
- `DeviceId`: `bin`, `as_b64`, `is_new` та `is_renew`; реалізує `Extract`.
- `DEVICE_ID_LEN`: довжина байтів необробленого ідентифікатора.
