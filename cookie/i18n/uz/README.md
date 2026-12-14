[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Soddalashtirilgan xitoy tili](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ning qurilmalar uchun Cookie vosita qatlami va `DeviceId` ekstraktori.

Qurilma kirish qilmasdan ham barqaror tasodifiy identifikatorga ega bo'lishi mumkin. Vosita qatlami identifikatorni yo'nlantirishdan oldin tahlil qiladi, chiqarilgan sana yangilash oralig'idan oshgan taqdirda uni qayta yuboradi va natijani so'rov xususiyatlariga yozadi, ekstraktor o'qishi uchun.

## Asosiy xususiyatlar

- Faqat bitta `i` Cookie ishlatiladi; qiymat o'n olti baytli identifikatorning to'ldirilmagan base64url kodlanishi bo'lib, undan keyin uch baytli chiqarilgan sana keltiriladi, ajratgichsiz. Qiymat doim yigirma olti belgidan iborat; identifikator prefiksi yangilanishda o'zgarmaydi, chekka proksi shunga aslanib qurilmani bir xil orqa tizimga mahkamlaydi.
- Identifikator mavjud bo'lmasa yoki nojo'ya bo'lsa, tasodifiy baytlar bilan almashtiriladi. Chiqarilgan sana mavjud bo'lmasa yoki buzilgan bo'lsa, identifikator saqlanib qoladi va faqat qayta yuborish ishga tushiriladi; oxirgi qismning buzilishi identifikatorni yo'qotmaydi.
- Cookie'ning amal qilish muddati to'rt yuz kun; `HttpOnly`, `Secure`, `Path=/` va `Partitioned` belgilari bilan beriladi. Yangilash oralig'i ichida qayta ishlatilganda javob boshliqlariga yozilmaydi.
- Domen strategiyasi avtomatik asosiy domen, tekshirilgan qat'iy domen va faqat mezbon nomli rejimlarni qo'llab-quvvatlaydi.
- `DeviceId` `hio_api_core::Extract` interfeysini amalga oshiradi va `Ctx::attr` orqali identifikator hamda bayroqlarni o'qiydi; vosita qatlami ulanmagan bo'lsa, yangi identifikator yaratiladi va mijoz Cookie'iga ishonilmaydi.

## Ishlatish

Quyidagi misol `examples/cookie.rs` fayliga mos keladi.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Taqsimlovchini namoyish etish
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

Yaratilgan taqsimlovchi qiymatni `Ext<DeviceId>` orqali biznes funksiyasiga topshiradi; `Ext` uni ekstraktorga dereferensiyalaydi:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfeyslar

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` va `with_tld_level`; `hio_srv::Layer` interfeysini amalga oshiradi.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` va `fixed`; nom nojo'ya bo'lsa, `CookieErr::BadDomain` qaytaradi.
- `CookieErr`: nom yoki domen nojo'ya bo'lishi, yoki avtomatik asosiy domening belgilar soni 2 dan kam bo'lishi.
- `DeviceId`: `bin`, `as_b64`, `is_new` va `is_renew`; `Extract` interfeysini amalga oshiradi.
- `DEVICE_ID_LEN`: asl identifikatorning bayt uzunligi.
