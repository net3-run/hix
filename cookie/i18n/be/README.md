[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Беларуская](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) — пасрэднік для Cookie прылад і экстрактар `DeviceId`.

Нават без уваходу прылада атрымлівае стабільны выпадковы ідэнтыфікатар. Пасрэднік вызначае ідэнтыфікатар да маршрутызацыі, калі дата выдачы перавысіла інтэрвал абнаўлення — перавыдае яго і запісвае вынік у атрыбуты запыту для чытання экстрактарам.

## Асноўныя асаблівасці

- Выкарыстоўваецца толькі адзін Cookie `i`, значэнне якога — base64url-кадаванне шаснаццаці байтаў ідэнтыфікатара без дапаўнення, за якім ідуць тры байты даты выдачы, без раздзяляльнікаў. Значэнне заўсёды складае дваццаць шэсць сімвалаў; прэфікс ідэнтыфікатара пры абнаўленні не змяняецца, і крайні проксі прымацоўвае прыладу да таго ж бэкэнда.
- Пры адсутнасці ці несапраўднасці ідэнтыфікатара ён замяняецца выпадковымі байтамі. Пры адсутнасці ці пашкоджанні даты выдачы ідэнтыфікатар захоўваецца, выклікаецца толькі перавыдача; пашкоджанне канца не прыводзіць да страты ідэнтыфікатара.
- Тэрмін дзеяння Cookie — чатырыста дзён, з сцягамі `HttpOnly`, `Secure`, `Path=/` і `Partitioned`. У межах інтэрвалу абнаўлення Cookie перавыкарыстоўваецца без запісу ў загаловак адказу.
- Палітыка даменаў падтрымлівае аўтаматычны вышэйшы дамен, правераны фіксаваны дамен і рэжым толькі хоста.
- `DeviceId` рэалізуе `hio_api_core::Extract` і праз `Ctx::attr` чытае ідэнтыфікатар і сцягі; калі пасрэднік не падключаны — генеруецца новы ідэнтыфікатар, а Cookie ад кліента не лічыцца надзейным.

## Выкарыстанне

Наступны прыклад адпавядае `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дэманстрацыйны дыстрыб'ютар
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

Згенераваны дыстрыб'ютар перадае значэнне ў функцыю праз `Ext<DeviceId>`, прычым `Ext` дэрэферэнсуецца да экстрактара:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Інтарфейсы

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` і `with_tld_level`; рэалізуе `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` і `fixed`; пры несапраўднай назве вяртае `CookieErr::BadDomain`.
- `CookieErr`: несапраўдная назва або дамен, або колькасць узроўняў аўтаматычнага вышэйшага дамена меншая за 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` і `is_renew`; рэалізуе `Extract`.
- `DEVICE_ID_LEN`: колькасць байтаў зыходнага ідэнтыфікатара.
