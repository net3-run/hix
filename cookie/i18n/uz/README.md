[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Qurilma kuki middlewareʼi va `DeviceId` ekstraktori [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) uchun.

Qurilma tizimga kirmasdan ham barqaror tasodifiy identifikatsiya oladi. Middleware identifikatsiyani yoʻnaltirishdan oldin aniqlaydi, chiqarilish sanasi yangilash oraligʻidan oshganda uni qayta chiqaradi va natijani ekstraktor oʻqishi uchun soʻrov atributlariga yozadi.

## Asosiy imkoniyatlar

- Bitta `i` kuki ishlatiladi, uning qiymati 16 baytli identifikatorning boʻshliksiz base64url kodlashidan keyin 3 baytli chiqarilish sanasi boʻlib, ajratuvchi belgisiz keladi. Qiymat doimiy 26 belgidan iborat; yangilashda identifikator prefiksi oʻzgarmaydi, bu chegara proksilari qurilmani bir xil backendga bogʻlab qolishiga imkon beradi.
- Yoʻq yoki notoʻgʻri identifikator tasodifiy baytlar bilan almashtiriladi. Yoʻq yoki buzilgan chiqarilish sanasi identifikatorni saqlab qoladi va faqat qayta chiqarishni yoqadi; oxiridagi buzilish identifikatsiyani yoʻqotmaydi.
- Kuki 400 kunlik amal qilish muddatiga ega boʻlib, `HttpOnly`, `Secure`, `Path=/` va `Partitioned` atributlariga ega. Yangilash oraligʻi ichida u javob sarlavhalarini yozmasdan qayta ishlatiladi.
- Domen siyosati avtomatik eTLD+1, tasdiqlangan doimiy domen va faqat host rejimini qoʻllab-quvvatlaydi.
- `DeviceId` `hio_api_core::Extract` ni amalga oshiradi, identifikator va belgilarni `Ctx::attr` orqali oʻqiydi; middleware oʻrnatilmagan boʻlsa, yangi identifikatsiya yaratiladi va mijoz tomonidan berilgan kukiʻlarga ishonilmaydi.

## Ishlatish

Quyidagi misol `examples/cookie.rs` ga mos keladi.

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

Yaratilgan dispatcher qiymatni biznes funksiyasiga `Ext<DeviceId>` orqali uzatadi; `Ext` ekstraktorga dereferensiyalanadi:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, and `with_tld_level`; `hio_srv::Layer`ni amalga oshiradi.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, and `fixed`; nom bekor bo‘lganda `CookieErr::BadDomain`ni qaytaradi.
- `CookieErr`: nom yoki domen bekor bo‘lganda, yoki avtomatik eTLD+1 2 ta belgidan kam bo‘lganda yuzaga keladi.
- `DeviceId`: `bin`, `as_b64`, `is_new`, and `is_renew`; `Extract`ni amalga oshiradi.
- `DEVICE_ID_LEN`: xom identifikatorning bayt uzunligi.
