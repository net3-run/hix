[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![ліцэнзія](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англійская](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Спрощаная кітайская](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Мідлвэр кукаў прылад і экстрактар `DeviceId` для [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Прылада атрымлівае стабільны выпадковы ідэнтыфікатар нават без уваходу. Мідлвэр вызначае ідэнтыфікатар перад маршрутызацыяй, пераэмітае яго, калі дата выдачы перавышае інтэрвал абнаўлення, і запісвае вынік у атрыбуты запыту для чытання экстрактарам.

## Асноўныя магчымасці

- Выкарыстоўваецца адна кука `i`, значэнне якой — незапаўненае base64url-кадаванне 16-байтовага ідэнтыфікатара, за якім ідзе 3-байтовая дата выдачы, без раздзяляльніка. Значэнне заўсёды складае 26 сімвалаў; прэфікс ідэнтыфікатара застаецца нязменным пры абнаўленні, што дазваляе крайнім проксі-серверам прывязваць прыладу да таго ж бэкэнда.
- Адсутны або няспраўны ідэнтыфікатар замяняецца выпадковымі байтамі. Адсутная або пашкоджаная дата выдачы захоўвае ідэнтыфікатар і выклікае толькі пераэмісію; пашкоджанне ў канцы не прыводзіць да страты ідэнтычнасці.
- Кукa мае тэрмін дзеяння 400 дзён з сцягамі `HttpOnly`, `Secure`, `Path=/` і `Partitioned`. У межах інтэрвалу абнаўлення яна паўторна выкарыстоўваецца без запісу загаловак адказу.
- Палітыка даменаў падтрымлівае аўтаматычнае eTLD+1, правераны фіксаваны дамен і толькі хост.
- `DeviceId` рэалізуе `hio_api_core::Extract`, чытаючы ідэнтыфікатар і сцягі праз `Ctx::attr`; калі мідлвэр не падключаны, генеруецца новы ідэнтыфікатар, а кукі, перададзеныя кліентам, не лічацца надзейнымі.

## Выкарыстанне

Наступны прыклад адпавядае `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дэманстрацыйны дыспетчар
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

Сгенераваны дыспатчер перадае значэнне бізнес-функцыі праз `Ext<DeviceId>`; `Ext` раскрываецца да экстрактара:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` і `with_tld_level`; рэалізуе `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` і `fixed`; вяртае `CookieErr::BadDomain`, калі назва няправільная.
- `CookieErr`: узнікае, калі назва або дамен няправільныя, або аўтаматычны eTLD+1 мае менш за 2 меткі.
- `DeviceId`: `bin`, `as_b64`, `is_new` і `is_renew`; рэалізуе `Extract`.
- `DEVICE_ID_LEN`: даўжыня ў байтах сыравога ідэнтыфікатара.
