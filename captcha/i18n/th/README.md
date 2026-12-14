[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ภาษาจีนตัวย่อ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

ตัวดึงข้อมูลรับรองการลองใหม่สำหรับ CAPTCHA ของ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)

หลังจากการเรียกใช้คืนค่าสถานะ CAPTCHA แล้ว เบราว์เซอร์จะใส่ข้อมูลรับรองการยืนยันลงในเฮดเดอร์ `c` เพื่อลองใหม่อีกครั้ง ตัวดึงข้อมูลจะถอดรหัสเฮดเดอร์ดังกล่าวเป็น `CaptchaToken` ทำให้เคอร์เนล RPC ไม่จำเป็นต้องรู้จักฟิลด์ทางธุรกิจนี้

## คุณสมบัติหลัก

- ถอดรหัสเฮดเดอร์ `c` ด้วย base64url แบบไม่มี padding โดยจะปฏิเสธ padding อักขระที่นอกเหนือจากชุด และบิตท้ายที่ไม่เป็นศูนย์
- เมื่อไม่มีเฮดเดอร์ดังกล่าว การดึงค่าจะคืนค่าเป็นเครื่องหมายว่าง; เมื่อเฮดเดอร์มีอยู่แต่ค่าว่างหรือไม่ถูกต้อง จะคืนค่า `State::ArgsInvalid` ซึ่งแยกความแตกต่างระหว่างสองกรณีนี้ได้
- `require` จะคืนค่า `State::Captcha` เมื่อไม่มีข้อมูลรับรอง และสถานะข้อผิดพลาดนี้สามารถแปลงไปเป็นผลลัพธ์ทางธุรกิจใดก็ได้โดยใช้ `?`
- `CAPTCHA_HEADER` ระบุชื่อเฮดเดอร์ ซึ่งสะดวกสำหรับการใช้งานร่วมกับ `allow_header` ของ CORS และการทดสอบ

## การใช้งาน

ตัวอย่างต่อไปนี้สอดคล้องกับ `examples/captcha.rs`

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ตัวกระจายคำสั่งสำหรับสาธิต
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ฟังก์ชันทางธุรกิจ: ส่งผ่านข้อมูลรับรองโดยใช้ `?`
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

ตัวกระจายคำสั่งที่สร้างขึ้นมาจะส่งข้อมูลรับรองไปยังฟังก์ชันทางธุรกิจในรูปแบบ `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

เมื่อติดตั้ง `hio_srv_mw::Cors` ให้ใช้ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` เพื่ออนุญาตเฮดเดอร์สำหรับคำขอที่ลองใหม่

## อินเทอร์เฟซ

- `CaptchaToken`: มีเมธอด `from_head`, `none`, `as_ref`, `is_some` และ `require`; implement trait `Extract`
- `CAPTCHA_HEADER`: ชื่อเฮดเดอร์ของคำขอ
