[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware за бисквитки на устройството и извличачът `DeviceId` за [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Устройството получава стабилен произволен идентификатор дори без влог в системата. Middleware-ът разрешава идентификатора преди маршрутизирането, издава го отново, когато датата на издаване надхвърли интервала за подновяване, и записва резултата в атрибутите на заявката, за да бъде прочетен от извличача.

## Основни функции

- Използва се една-единствена бисквитка `i`, чиято стойност е непълненото base64url кодиране на 16-байтовия идентификатор, последван от 3-байтова дата на издаване, без разделител. Стойността винаги е 26 знака; префиксът на идентификатора остава непроменен при подновяване, което позволява на крайните прокси сървъри да свържат устройството със същия бекенд.
- Липсващ или невалиден идентификатор се замества със случайни байтове. При липсваща или повредена дата на издаване идентификаторът се запазва и се задейства само повторно издаване; повреда в края не води до загуба на самоличността.
- Бисквитката има период на валидност 400 дни и съдържа атрибути `HttpOnly`, `Secure`, `Path=/` и `Partitioned`. В рамките на интервала за подновяване се използва повторно, без да се записват заглавки в отговора.
- Политиката за домейн поддържа автоматично eTLD+1, валидиран фиксиран домейн и режим само за хоста.
- `DeviceId` реализира `hio_api_core::Extract` и чете идентификатора и флаговете чрез `Ctx::attr`; когато middleware-ът не е монтиран, се генерира нова самоличност, а предоставените от клиента бисквитки не се доверяват.

## Използване

Следният пример съответства на `examples/cookie.rs`.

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

Генерираният диспечер предава стойността на бизнес функцията чрез `Ext<DeviceId>`; `Ext` деференцира към екстрактора:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` и `with_tld_level`; имплементира `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` и `fixed`; връща `CookieErr::BadDomain`, когато името е невалидно.
- `CookieErr`: възниква, когато името или доменът са невалидни, или автоматичният eTLD+1 съдържа по-малко от 2 етикета.
- `DeviceId`: `bin`, `as_b64`, `is_new` и `is_renew`; имплементира `Extract`.
- `DEVICE_ID_LEN`: дължината в байтове на суровия идентификатор.
