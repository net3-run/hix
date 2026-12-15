[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![иҷозатнома](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Мидлвар кукии дастгоҳ ва экстрактори `DeviceId` барои [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Дастгоҳ ҳатто бе ворид шудан ҳам як ҳувияти тасодуфии устувор мегирад. Мидлвар ҳувиятро пеш аз роҳёбӣ муайян мекунад, вақте ки санаи баровардан аз фосилаи навсозӣ гузашт, онро аз нав бароварда, натиҷаро ба хусусиятҳои дархост менависад, то экстрактор онро хонад.

## Хусусиятҳои асосӣ

- Як кукии `i` истифода мешавад, ки қимати он аз рамзгузории base64url-и бе пурракунии идентификатори 16-байтӣ ва санаи баровардани 3-байтӣ иборат аст, бе ҳеҷ гуна ҷудокунак. Қимат ҳамеша 26 аломат дорад; префикси идентификатор дар ҳангоми навсозӣ тағйир намеёбад, ки ин ба проксиҳои канорӣ имкон медиҳад дастгоҳро ба ҳамон сервери қафо пайваст кунанд.
- Идентификатори нодаркор ё нодуруст бо байтҳои тасодуфӣ иваз карда мешавад. Санаи баровардани нодаркор ё вайроншуда идентификаторро нигоҳ медорад ва танҳо ба аз нав баровардан оғоз мекунад; вайроншавӣ дар қисми охир ҳувиятро гум намекунад.
- Куки 400 рӯз эътибор дорад ва дорои `HttpOnly`, `Secure`, `Path=/` ва `Partitioned` мебошад. Дар дохили фосилаи навсозӣ он бе навиштани сарлавҳаҳои ҷавоб аз нав истифода мешавад.
- Сиёсати домейн аз eTLD+1-и худкор, домейни собити тасдиқшуда ва танҳо ҳост дастгирӣ мекунад.
- `DeviceId` интерфейси `hio_api_core::Extract`-ро иҷро мекунад, идентификатор ва парчамҳоро тавассути `Ctx::attr` мехонад; вақте ки мидлвар насб нашудааст, ҳувияти нав тавлид мешавад ва кукиҳои додашуда аз ҷониби муштарӣ эътимоднок нестанд.

## Истифода

Намунаи зер ба `examples/cookie.rs` мувофиқат мекунад.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispatcher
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

Диспетчери тавлидшуда қиматро тавассути `Ext<DeviceId>` ба функсияи тиҷоратӣ интиқол медиҳад; `Ext` ба экстрактор декоди мешавад:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ва `with_tld_level`; талаботи `hio_srv::Layer`-ро иҷро мекунад.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ва `fixed`; вақте ки ном нодуруст аст, `CookieErr::BadDomain`-ро бармегардонад.
- `CookieErr`: ҳангоми нодуруст будани ном ё домейн ё вақте ки eTLD+1-и худкор камтар аз 2 тамға дорад, ба вуҷуд меояд.
- `DeviceId`: `bin`, `as_b64`, `is_new` ва `is_renew`; талаботи `Extract`-ро иҷро мекунад.
- `DEVICE_ID_LEN`: дарозии байтии идентификатори холис.
