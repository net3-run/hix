[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

ตัวสกัดข้อมูลรับรองเพื่อลองใหม่สำหรับแคปช่าของ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)

หลังจากที่การเรียกคืนค่าสถานะแคปช่า เบราว์เซอร์จะลองใหม่อีกครั้งโดยใช้ข้อมูลรับรองการยืนยันที่อยู่ในส่วนหัว `c` ตัวสกัดข้อมูลจะถอดรหัสส่วนหัวนั้นให้เป็น `CaptchaToken` ทำให้เคอร์เนลของ RPC ไม่จำเป็นต้องรับรู้ถึงฟิลด์ทางธุรกิจนี้

## คุณสมบัติหลัก

- ถอดรหัสส่วนหัว `c` ในรูปแบบ base64url ที่ไม่มีการเติมเต็ม โดยจะปฏิเสธการเติมเต็ม อักขระที่ไม่ได้เป็นส่วนหนึ่งของอักขระชุด และบิตส่วนท้ายที่ไม่ใช่ศูนย์
- เมื่อไม่มีส่วนหัว การสกัดข้อมูลจะคืนค่าตัวบ่งชี้ none; เมื่อมีส่วนหัวแต่ว่างเปล่าหรือมีรูปแบบไม่ถูกต้อง จะคืนค่า `State::ArgsInvalid` — ทั้งสองกรณีนี้สามารถแยกแยะออกจากกันได้
- `require` จะคืนค่า `State::Captcha` เมื่อไม่มีข้อมูลรับรองอยู่; ข้อผิดพลาดสถานะนี้สามารถแปลงเป็นผลลัพธ์ทางธุรกิจใดก็ได้ผ่าน `?`
- `CAPTCHA_HEADER` ให้ชื่อส่วนหัวสำหรับใช้กับ `allow_header` ของ CORS และในการทดสอบ

## การใช้งาน

ตัวอย่างด้านล่างนี้สอดคล้องกับ `examples/captcha.rs`

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ตัวจัดการตัวอย่าง
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ฟังก์ชันทางธุรกิจ: ส่งต่อข้อมูลรับรองผ่าน `?`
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

ตัวจัดการที่สร้างขึ้นจะส่งต่อข้อมูลรับรองไปยังฟังก์ชันทางธุรกิจผ่าน `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

เมื่อติดตั้ง `hio_srv_mw::Cors` ให้ใช้ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` เพื่ออนุญาตให้ header ของคำขอซ้ำผ่านได้

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, และ `require`; implement `Extract`
- `CAPTCHA_HEADER`: ชื่อของ header คำขอ
