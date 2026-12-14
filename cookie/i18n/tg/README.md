[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англисӣ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Чинии содашуда](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Мидлвари кукии дастгоҳӣ ва гирандаи `DeviceId` барои [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Дастгоҳ ҳатто бе воридшавӣ шахсияти тасодуфии устувор мегирад. Мидлвар пеш аз роҳгузаронӣ шахсиятро муайян мекунад, агар санаи содиршуда аз фосилаи навсозӣ гузашта бошад, кукиро аз нав мефиристад ва натиҷаро ба хусусиятҳои дархост менависад, то гиранда онро хонад.

## Хусусиятҳои асосӣ

- Танҳо як кукии `i` истифода мешавад: арзиши он рамзгузории base64url-и бе пуркунии идентификатори шонздаҳбайтагӣ буда, баъдӣ се байт санаи содиршуда бе ягон ҷудокунанда меояд. Арзиш ҳамеша бисту шаш аломат дорад; префикси идентификатор ҳангоми навсозӣ тағйир намеёбад ва проксиҳои канорӣ бо такя ба ин як дастгоҳро ба ҳамон сервери қафо пайванд мекунанд.
- Агар идентификатор набошад ё ғайриқонунии бошад, он бо байтҳои тасодуфӣ иваз карда мешавад. Агар санаи содиршуда набошад ё вайрон шуда бошад, идентификатор нигоҳ дошта шуда, танҳо аз нав фиристодан сар мезанад; вайроншавии охир шахсиятро гум намешавад.
- Муҳлати эътибори куки чорсад рӯз буда, дорои `HttpOnly`, `Secure`, `Path=/` ва `Partitioned` мебошад. Дар дохили фосилаи навсозӣ аз нав истифода шудани он сарлавҳаи ҷавобро навишта намекунанд.
- Сиёсати домейн домейни асосии худкор, домейни собити санҷидашуда ва танҳо хостро дастгирӣ мекунад.
- `DeviceId` интерфейси `hio_api_core::Extract`-ро амалӣ мекунад ва тавассути `Ctx::attr` идентификатор ва аломатҳоро мехонад; агар мидлвар насб нашуда бошад, шахсияти нав тавлид шуда, ба кукии муштарӣ бовар карда намешавад.

## Истифода

Намунаи зерин ба `examples/cookie.rs` мувофиқат мекунад.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дистрибьютори намунавӣ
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

Дистрибьютори тавлидшуда арзишро бо `Ext<DeviceId>` ба функсияи корӣ мерасонад; `Ext` онро ба гиранда бармегардонад:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфейс

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ва `with_tld_level`; интерфейси `hio_srv::Layer`-ро амалӣ мекунад.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ва `fixed`; агар ном ғайриқонунии бошад, `CookieErr::BadDomain`-ро бармегардонад.
- `CookieErr`: ном ё домейн ғайриқонунии бошад, ё шумораи тегҳои домейни асосии худкам аз 2 кам бошад.
- `DeviceId`: `bin`, `as_b64`, `is_new` ва `is_renew`; интерфейси `Extract`-ро амалӣ мекунад.
- `DEVICE_ID_LEN`: дарозии байтии идентификатори аслӣ.
