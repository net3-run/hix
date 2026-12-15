[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ийн төхөөрөмжийн кукийн дундын програм болон `DeviceId` татан авагч.

Төхөөрөмж нэвтэрч ороогүй ч тогтвортой санамсаргүй таних тэмдэг эзэн болдог. Дундын програм нь замчилгааны өмнө таних тэмдгийг тодорхойлж, гаргасан огноо шинэчлэлтийн хугацааг давсан үед дахин гаргаж, үр дүнг татан авагч унших боломжтойгоор хүсэлтийн шинж чанаруудад бичнэ.

## Гол онцлогууд

- Нэг л `i` куки ашигладаг бөгөөд утга нь 16 байтын таних тэмдэг дараа нь 3 байтын гаргасан огноо, хооронд нь зааг тэмдэггүйгээр нөхөлтгүй base64url кодлолтой. Утга нь үргэлж 26 тэмдэгтэй байдаг; шинэчлэлтийн үед таних тэмдгийн урд хэсэг өөрчлөгдөхгүй тул захын проксиуд төхөөрөмжийг ижил арын системд тогтоолж чадна.
- Таних тэмдэг алга эсвэл хүчингүй бол санамсаргүй байтаар орлуулна. Гаргасан огноо алга эсвэл гэмтсэн бол таних тэмдгийг хадгалж, зөвхөн дахин гаргах үйлдлийг өдөөнө; эцсийн хэсэг гэмтсэн ч таних тэмдэг алдагдахгүй.
- Куки нь 400 хоногийн хүчинтэй бөгөөд `HttpOnly`, `Secure`, `Path=/`, `Partitioned` шинж чанаруудтай. Шинэчлэлтийн хугацааны дотор хариуны толгой бичихгүйгээр дахин ашиглагдана.
- Домены бодлого нь автомат eTLD+1, баталгаажсан тогтмол домен, зөвхөн хостын домен гэсэн гурван хувилбарыг дэмждэг.
- `DeviceId` нь `hio_api_core::Extract`-ийг хэрэгжүүлж, `Ctx::attr` ашиглан таних тэмдэг болон тугуудыг уншина; дундын програм суудагүй байвал шинэ таних тэмдэг үүсгэж, клиентээс ирсэн кукид итгэхгүй.

## Ашиглалт

Дараах жишээ нь `examples/cookie.rs` файлтэй тохирно.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Жишээ диспетчер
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

Үүсгэсэн диспетчер нь утгыг `Ext<DeviceId>`-ээр дамжуулж бизнесийн функцд шилжүүлнэ; `Ext` нь экстрактор руу dereference хийнэ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, болон `with_tld_level`; `hio_srv::Layer`-ийг хэрэгжүүлнэ.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, болон `fixed`; нэр нь хүчин төгөлдөр биш бол `CookieErr::BadDomain` буцаана.
- `CookieErr`: нэр эсвэл домэйн хүчин төгөлдөр биш, эсвэл автомат eTLD+1 нь 2-оос цөөн label-тай үед үүснэ.
- `DeviceId`: `bin`, `as_b64`, `is_new`, болон `is_renew`; `Extract`-ийг хэрэгжүүлнэ.
- `DEVICE_ID_LEN`: түүхий идентификаторын байтын урт.
