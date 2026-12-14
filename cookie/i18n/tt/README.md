[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Инглиз](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Гадиләштерелгән үзбәк](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) өчен җайланма Cookie-ларының арадаш программасы һәм `DeviceId` чыгаргычы.

Җайланма кереп кермичә дә тотрыклы очраклы шәхес ала ала. Арадаш программа шәхесне маршрутлаштыру алдыннан аңлап ала, чыгару көне яңарту аралыгыннан узганда аны яңадан җибәрә һәм нәтиҗәне чыгаргыч укый алсын өчен сорау атрибутларына яза.

## Төп үзенчәлекләр

- Бары тик бер `i` Cookie кулланыла: аның кыйммәте — ун алты байтлы идентификаторның тулыландырусыз base64url кодлавы, аннан соң өч байтлы чыгару көне килә, аергычлар юк. Кыйммәт һәрвакыт егерме алты билгедән тора; яңарту вакытында идентификатор префиксы үзгәрми, шуңа күрә читләштергеч бер җайланманы бер үк арткы серверга бәйләп тора.
- Идентификатор булмаса яки яраксыз булса, ул очраклы байтлар белән алыштырыла. Чыгару көне булмаса яки бозылган булса, идентификатор саклана һәм бары тик яңадан җибәрү генә башлана; ахыргы өлешнең бозылуы шәхесне югалтмый.
- Cookie-ның гамәлдә булу вакыты — дүрт йөз көн; анда `HttpOnly`, `Secure`, `Path=/` һәм `Partitioned` билгеләре бар. Яңарту аралыгы эчендә кабат кулланылганда җавап башлыкларына язылмый.
- Домен стратегиясе автоматик төп доменны, тикшерелгән тотрыклы доменны һәм бары тик хостны кулларга ярдәм итә.
- `DeviceId` `hio_api_core::Extract` интерфейсын тормышка ашыра һәм `Ctx::attr` аша идентификатор белән билгеләрне укый; арадаш программа тоташтырылмаганда яңа шәхес генерацияләнә, клиент Cookie-ларына ышанылмый.

## Куллану

Түбәндәге мисал `examples/cookie.rs` файлына туры килә.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дистрибуцияләүчене күрсәтү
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

Генерацияләнгән дистрибуцияләүче кыйммәтне `Ext<DeviceId>` аша бизнес-функциягә тапшыра, ә `Ext` аны чыгаргычка аңыра:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфейслар

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` һәм `with_tld_level`; `hio_srv::Layer` интерфейсын тормышка ашыра.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` һәм `fixed`; исем яраксыз булса, `CookieErr::BadDomain` кайтара.
- `CookieErr`: исем яки домен яраксыз, яки автоматик төп домендагы билгеләр саны 2дән ким.
- `DeviceId`: `bin`, `as_b64`, `is_new` һәм `is_renew`; `Extract` интерфейсын тормышка ашыра.
- `DEVICE_ID_LEN`: оригиналь идентификаторның байтлардагы озынлыгы.
