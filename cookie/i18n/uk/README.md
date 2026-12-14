[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англійська](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Спрощена китайська](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Куковий проміжний шар для пристрою та витягувач `DeviceId` у `[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)`.

Навіть без входу пристрій отримує стабільний випадковий ідентифікатор. Проміжний шар розбирає ідентифікатор до маршрутизації, повторно видає його, якщо дата випуску перевищила інтервал оновлення, і записує результат у властивості запиту для подальшого читання витягувачем.

## Основні особливості

- Використовується лише одна кука `i`: беззаповнення base64url-кодування шістнадцятибайтового ідентифікатора, за яким без розділювача йдуть три байти дати випуску. Значення завжди складається з двадцяти шести символів; префікс ідентифікатора при оновленні не змінюється, завдяки чому крайовий проксі може закріпити пристрій за тим самим бекендом.
- За відсутності або некоректності ідентифікатора його замінюють випадковими байтами. За відсутності або пошкодження дати випуску ідентифікатор зберігають і лише запускають повторну видачу; пошкодження хвостової частини не призводить до втрати ідентифікатора.
- Срок дії куки — чотириста днів; вона має атрибути `HttpOnly`, `Secure`, `Path=/` і `Partitioned`. У межах інтервалу оновлення куку повторно використовують без запису заголовків відповіді.
- Політика домену передбачає автоматичну головну домену, перевірений фіксований домен і режим лише хоста.
- `DeviceId` реалізує `hio_api_core::Extract` і читає ідентифікатор та прапорці через `Ctx::attr`; якщо проміжний шар не підключено, генерується новий ідентифікатор, а куки клієнта не вважаються надійними.

## Використання

Наступний приклад відповідає `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстраційний розподільник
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

Згенерований розподільник передає значення у бізнес-функцію як `Ext<DeviceId>`, при цьому `Ext` розпаковується до витягувача:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Інтерфейси

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` і `with_tld_level`; реалізує `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` і `fixed`; у разі некоректного імені повертає `CookieErr::BadDomain`.
- `CookieErr`: некоректне ім'я або домен, або кількість тегів автоматичної головної домену менша за 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` і `is_renew`; реалізує `Extract`.
- `DEVICE_ID_LEN`: кількість байтів у вихідному ідентифікаторі.
