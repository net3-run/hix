[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![лицензия](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Инглиз](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Гадилләштерелгән кытай](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Җайланма кукисе уртачылчыгы һәм [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) өчен `DeviceId` экстракторы.

Җайланма керү дәвастында да тотарлык очраклы шәхеслек ала. Уртачылчык юнәлеш бирү алдыннан шәхеслекне ачыклый, чыгару датасы яңарту аралыгын узса аны яңадан чыгара, һәм нәтиҗәне экстрактор укыя торган сорау атрибутларына яза.

## Төп үзенчәлекләр

- Бер генә `i` кукисе кулланыла: аның кыйммәте 16 байтлы идентификаторның туландырылмаган base64url кодлауына һәм аны тизән 3 байтлы чыгару датасы өстәлгәннән тора, аергычсыз. Кыйммәт һәрвакыт 26 символдан тора; яңартуда идентификатор префиксы үзгәрми, шуңа күрә чит проксилар җайланманы бер үк бэкендка бәйләп тота ала.
- Юк яки дөрес булмаган идентификатор очраклы байтлар белән алыштырыла. Юк яки бозылган чыгару датасы идентификаторны саклый һәм бары тик яңадан чыгаруны башлата; ахыргы өлештәге бозылу шәхеслекне югалтмый.
- Кукинең 400 көнлек гамәлдәлек чоры бар, `HttpOnly`, `Secure`, `Path=/` һәм `Partitioned` билгеләре белән. Яңарту аралыгы эчендә ул җавап башлыкларын язмыйча кабат кулланыла.
- Домен сәясәте автоматик eTLD+1, тикшерелгән беркетелгән домен һәм хост-гына режимын хуплый.
- `DeviceId` `hio_api_core::Extract` гамәлгә ашыра, идентификаторны һәм флагларны `Ctx::attr` аша укый; уртачылчык урнаштырылмаганда яңа шәхеслек генерацияләнә, ә клиент тәкъдим иткән кукиләргә ышанылмый.

## Куллану

Түбәндәге мисал `examples/cookie.rs` файлына туры килә.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрация диспетчеры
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

Тудырылган диспетчер кыйммәтне бизнес-функциягә `Ext<DeviceId>` аша тапшыра; `Ext` типының кыйммәте экстракторга дәрәҗәләнә:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, and `with_tld_level`; `hio_srv::Layer` классына әгъза була.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` һәм `fixed`; исем дөрес булмаганда `CookieErr::BadDomain` кайтара.
- `CookieErr`: исем яки домен дөрес булмаганда, яки автоматик eTLD+1 2дән аз билгегә ия булганда күтәрелә.
- `DeviceId`: `bin`, `as_b64`, `is_new`, and `is_renew`; `Extract` классына әгъза була.
- `DEVICE_ID_LEN`: тупланган идентификаторның байтлар саны.
