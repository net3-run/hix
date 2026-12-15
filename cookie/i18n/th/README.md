[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

มิดเดิลแวร์คุกกี้สำหรับอุปกรณ์และตัวสกัด `DeviceId` สำหรับ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)

อุปกรณ์จะได้รับตัวระบุแบบสุ่มที่คงที่แม้ไม่ได้ล็อกอิน มิดเดิลแวร์จะระบุตัวตนก่อนการกำหนดเส้นทาง และออกคุกกี้ใหม่เมื่อวันที่ออกเกินช่วงเวลาที่กำหนดให้ต่ออายุ จากนั้นเขียนผลลัพธ์ลงในแอตทริบิวต์ของคำขอเพื่อให้ตัวสกัดสามารถอ่านได้

## คุณสมบัติหลัก

- ใช้คุกกี้ `i` เพียงตัวเดียว โดยมีค่าเป็นการเข้ารหัส base64url แบบไม่เติมเต็มของตัวระบุขนาด 16 ไบต์ ตามด้วยวันที่ออกขนาด 3 ไบต์ โดยไม่มีตัวคั่น ค่าจะมีความยาว 26 ตัวอักษรเสมอ ส่วนต้นของตัวระบุจะไม่เปลี่ยนแปลงเมื่อต่ออายุ ทำให้พร็อกซีปลายทางสามารถผูกอุปกรณ์เข้ากับแบ็กเอนด์เดียวกันได้
- หากไม่มีตัวระบุหรือตัวระบุไม่ถูกต้อง จะถูกแทนที่ด้วยไบต์แบบสุ่ม หากวันที่ออกไม่มีอยู่หรือเสียหาย จะยังคงรักษาตัวระบุไว้และจะกระตุ้นให้ออกคุกกี้ใหม่เท่านั้น การเสียหายที่ส่วนท้ายจะไม่ทำให้สูญเสียตัวตน
- คุกกี้มีอายุการใช้งาน 400 วัน พร้อมตั้งค่า `HttpOnly`, `Secure`, `Path=/` และ `Partitioned` ภายในช่วงเวลาที่กำหนดให้ต่ออายุ จะมีการนำคุกกี้กลับมาใช้ใหม่โดยไม่ต้องเขียนส่วนหัวของคำตอบ
- นโยบายโดเมนรองรับ eTLD+1 อัตโนมัติ โดเมนคงที่ที่ผ่านการตรวจสอบแล้ว และโฮสต์เพียงอย่างเดียว
- `DeviceId` ใช้งานตาม `hio_api_core::Extract` โดยอ่านตัวระบุและแฟล็กผ่าน `Ctx::attr` หากไม่ได้ติดตั้งมิดเดิลแวร์ จะมีการสร้างตัวตนใหม่และไม่เชื่อถือคุกกี้ที่ไคลเอนต์ส่งมา

## การใช้งาน

ตัวอย่างต่อไปนี้สอดคล้องกับ `examples/cookie.rs`

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ตัวจัดการสาธิต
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

ตัวกระจายการเรียกที่สร้างอัตโนมัติจะส่งค่าไปยังฟังก์ชันธุรกิจผ่าน `Ext<DeviceId>`; `Ext` จะ dereference ไปยังตัวสกัด (extractor):

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: มี `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` และ `with_tld_level`; implement `hio_srv::Layer`.
- `CookieDomain`: มี `AUTO_TLD`, `HOST_ONLY` และ `fixed`; คืนค่า `CookieErr::BadDomain` เมื่อชื่อไม่ถูกต้อง.
- `CookieErr`: จะถูกยกเว้นเมื่อชื่อหรือโดเมนไม่ถูกต้อง หรือ eTLD+1 แบบอัตโนมัติมีจำนวน label น้อยกว่า 2.
- `DeviceId`: มี `bin`, `as_b64`, `is_new` และ `is_renew`; implement `Extract`.
- `DEVICE_ID_LEN`: ความยาวแบบไบต์ของค่าระบุตัวตนแบบ raw.
