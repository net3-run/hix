[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ภาษาจีนตัวย่อ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

มิดเดิลแวร์ Cookie ของอุปกรณ์และตัวดึงข้อมูล `DeviceId` ใน [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)

อุปกรณ์สามารถรับตัวตนสุ่มที่คงที่ได้โดยไม่ต้องล็อกอิน มิดเดิลแวร์จะแยกแยะตัวตนก่อนการกำหนดเส้นทาง และจะส่งใหม่เมื่อวันที่ออกเกินช่วงเวลาต่ออายุ จากนั้นจะเขียนผลลัพธ์ลงในแอตทริบิวต์ของคำขอเพื่อให้ตัวดึงข้อมูลอ่านได้

## คุณสมบัติหลัก

- ใช้เพียง Cookie `i` เดียว ค่าเป็นการเข้ารหัส base64url ที่ไม่มีการเติมข้อมูลของตัวระบุขนาดสิบหกไบต์ ตามด้วยวันที่ออกขนาดสามไบต์ โดยไม่มีตัวคั่น ค่ามีระยะทางคงที่ยี่สิบหกตัวอักษร คำนำหน้าตัวระบุจะคงที่เมื่อต่ออายุ ซึ่งพร็อกซีที่ขอบจะใช้เพื่อผูกอุปกรณ์ให้อยู่กับแบ็กเอนด์เดียวกัน
- หากตัวระบุขาดหายไปหรือไม่ถูกต้อง จะแทนที่ด้วยไบต์สุ่ม หากวันที่ออกขาดหายไปหรือเสียหาย จะยังคงตัวระบุไว้และกระตุ้นเพียงการส่งใหม่ ความเสียหายที่ส่วนท้ายจะไม่ทำให้สูญเสียตัวตน
- Cookie มีอายุสี่ร้อยวัน พร้อม `HttpOnly`, `Secure`, `Path=/` และ `Partitioned` หากใช้ซ้ำภายในช่วงเวลาต่ออายุจะไม่เขียนส่วนหัวของคำตอบ
- นโยบายโดเมนรองรับโดเมนหลักอัตโนมัติ โดเมนคงที่ที่ผ่านการตรวจสอบแล้ว และเฉพาะโฮสต์
- `DeviceId` ใช้งาน `hio_api_core::Extract` โดยอ่านตัวระบุและแฟล็กผ่าน `Ctx::attr` หากไม่ได้ติดตั้งมิดเดิลแวร์จะสร้างตัวตนใหม่ และไม่เชื่อถือ Cookie ของไคลเอนต์

## การใช้งาน

ตัวอย่างต่อไปนี้สอดคล้องกับ `examples/cookie.rs`

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ตัวกระจายคำขอสาธิต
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

ตัวกระจายคำขอที่สร้างขึ้นจะส่งค่าไปยังฟังก์ชันธุรกิจผ่าน `Ext<DeviceId>` โดย `Ext` จะอ้างอิงถึงตัวดึงข้อมูล:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## อินเทอร์เฟซ

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` และ `with_tld_level`; ใช้งาน `hio_srv::Layer`
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` และ `fixed`; หากชื่อไม่ถูกต้องจะคืน `CookieErr::BadDomain`
- `CookieErr`: ชื่อหรือโดเมนไม่ถูกต้อง หรือจำนวนแท็กของโดเมนหลักอัตโนมัติน้อยกว่า 2
- `DeviceId`: `bin`, `as_b64`, `is_new` และ `is_renew`; ใช้งาน `Extract`
- `DEVICE_ID_LEN`: ความยาวในหน่วยไบต์ของตัวระบุดั้งเดิม
