[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Хялбарчилсан хятад хэл](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ийн төхөөрөмжийн Cookie дунд зурвас болон `DeviceId` гарган авагч.

Төхөөрөмж нэвтэрч ороогүй ч тогтвортой санамсаргүй таних тэмдэгтэй болно. Дунд зурвас нь маршрутаас өмнө таних тэмдгийг задлан авч, гаргасан огноо шинэчлэлтийн завсар хугацааг давсан тохиолдолд дахин илгээж, үр дүнг нь хүсэлтийн шинж чанартаа бичиж, гарган авагч унших боломжийг олгоно.

## Гол онцлогууд

- Зөвхөн нэг `i` Cookie ашиглах. Үнэ нь арван зургаан байт таних тэмдгийн нэмэлтгүй base64url кодоор, дараа нь гурван байт гаргасан огноогоор бүрдэнэ; ялгагчгүй. Үнэ нь тогтмол хорин зургаан тэмдэгтэй. Шинэчлэлтийн үед таних тэмдгийн урд хэсэг хэвээр үлддэг тул захын прокси нь нэг төхөөрөмжийг ижил арын системд тогтоон холбоно.
- Таних тэмдэг байхгүй эсвэл хууль бус бол санамсаргүй байтаар орлуулна. Гаргасан огноо байхгүй эсвэл гэмтсэн бол таних тэмдгийг хэвээр үлдээж, зөвхөн дахин илгээлтийг үүсгэнэ. Сүүл хэсгийн гэмтэл нь таних тэмдгийг алдуулахгүй.
- Cookie-ийн хүчинтэй хугацаа дөрвөн зуун өдөр бөгөөд `HttpOnly`, `Secure`, `Path=/`, `Partitioned` шинжүүдтэй. Шинэчлэлтийн завсар хугацааны дотор дахин ашиглахад хариутын толбод бичдэггүй.
- Домен нэрийн бодлого нь автомат гол домен, шалгалтын дараах тогтмол домен болон зөвхөн хост горимыг дэмжинэ.
- `DeviceId` нь `hio_api_core::Extract`-ийг хэрэгжүүлж, `Ctx::attr`-аар таних тэмдэг болон тэмдэглэгээг уншдаг; дунд зурвас холбоогүй бол шинэ таних тэмдэг үүсгэнэ, клиентийн Cookie-д итгэдэггүй.

## Ашиглах

Доорх жишээ нь `examples/cookie.rs`-тэй харгалзана.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Тархуулагчийн үзүүлэн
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

Үүсгэсэн тархуулагч нь `Ext<DeviceId>`-ээр үнэгийг бизнесийн функцэд дамжуулна. `Ext` нь гарган авагч руу задалж холбогдоно:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Интерфейс

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` болон `with_tld_level`; `hio_srv::Layer`-ийг хэрэгжүүлнэ.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` болон `fixed`; нэр нь хууль бус бол `CookieErr::BadDomain` буцаана.
- `CookieErr`: нэр эсвэл домен нэр хууль бус, эсхүл автомат гол домены тэмдэглэгээний тоо 2-оос бага.
- `DeviceId`: `bin`, `as_b64`, `is_new` болон `is_renew`; `Extract`-ийг хэрэгжүүлнэ.
- `DEVICE_ID_LEN`: Эх таних тэмдгийн байтны урт.
