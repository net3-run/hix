[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![енглески](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![поједностављени кинески](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) — средњерузни слој за уређајске колачиће и екстрактор `DeviceId`.

Уређај може да добије стабилан насумични идентитет чак и без пријављивања. Средњерузни слој анализира идентитет пре рутирања, поново га шаље када датум издавања пређе рок за обнављање и записује резултат у атрибуте захтева како би га екстрактор могао прочитати.

## Основне карактеристике

- Користи се само један колачић `i`, чија је вредност base64url-енкодовање без подушавања шеснаестобајтног идентификатора, након којег следе три бајта датума издавања, без раздвајача. Вредност је фиксног дужина од двадесет шест знакова; префикс идентификатора остаје непромењен при обнављању, па ивицни прокси на основу тога везује уређај за исти позадински систем.
- Када идентификатор недостаје или је неважећи, замењује се насумичним бајтовима. Када датум издавања недостаје или је оштећен, идентификатор се задржава и покреће се само поновно слање; оштећење завршног дела не доводи до губитка идентитета.
- Колачић важи четири стотине дана и носи ознаке `HttpOnly`, `Secure`, `Path=/` и `Partitioned`. Унутар рока за обнављање поново се користи без додавања у заглавље одговора.
- Политика домена подржава аутоматски главни домен, проверени фиксни домен и само домаћин.
- `DeviceId` реализује `hio_api_core::Extract` и преко `Ctx::attr` чита идентификатор и ознаке; када средњерузни слој није монтиран, генерише се нови идентитет, а колачићи клијента се не сматрају поузданим.

## Коришћење

Следећи пример одговара датотеци `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрациони дистрибутер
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

Генерисани дистрибутер прослеђује вредност пословној функцији преко `Ext<DeviceId>`, при чему се `Ext` дереференцира до екстрактора:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфејси

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` и `with_tld_level`; реализује `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` и `fixed`; када је назив неважећи, враћа `CookieErr::BadDomain`.
- `CookieErr`: неважећи назив или домен, или мање од 2 ознаке аутоматски изведеног главног домена.
- `DeviceId`: `bin`, `as_b64`, `is_new` и `is_renew`; реализује `Extract`.
- `DEVICE_ID_LEN`: број бајтова изворног идентификатора.
