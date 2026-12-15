# hio_api_core

สร้างขึ้นบน hio single-core runtime และ streaming batch RPC kernel จาก [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), บน [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

คำขอ PUT เดียวจะนำ batch ของ calls ที่เข้ารหัสด้วย icode มาด้วย เซิร์ฟเวอร์จะดำเนินการ subcalls ทุกตัวแบบพร้อมกันบน core ที่ยอมรับการเชื่อมต่อ และเขียนผลลัพธ์ลงไปใน response stream ที่ใช้ explicit framing ตามลำดับที่เสร็จสมบูรณ์; calls แต่ละตัวสามารถ push ข้อมูลอย่างต่อเนื่องได้ด้วย เมื่อ batch มี calls ที่เขียน response headers, headers จะถูกเก็บไว้จนกว่า call สุดท้ายที่เขียน headers จะเสร็จ แล้วจึงส่งรวมกัน

## ฟีเจอร์หลัก

- request body เป็น `CallLi`; รายการแบบ parallel จะระบุ call sequence number, function ID และ input arguments ที่เข้ารหัสด้วย icode ตามลำดับ; ระหว่างถอดรหัส ตรวจสอบว่าความยาวสอดคล้องกัน, call sequence numbers ไม่ใช่ศูนย์และไม่ซ้ำกัน, และจำนวน batch กับขีดจำกัดจำนวนไบต์ถูกลำดับ; request body ที่เกินขีดจำกัดจะถูกปฏิเสธก่อนที่ columnar decoding จะจัดสรรหน่วยความจำ
- response stream ใช้ explicit framing ภายใน HTTP chunked body: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; call sequence numbers เริ่มต้นที่ 1 โดย 0 สำรองไว้สำหรับ protocol errors ระดับ batch; การ parse ไม่ได้ขึ้นกับขอบเขต packet ของ transport-layer; variable-length integers ใช้ LEB128 แบบ compact และ encodings ที่ไม่ใช่แบบ minimal ซึ่งเกินความกว้างของจำนวนเต็มหรือใช้ redundant bytes จะถูกปฏิเสธเป็น protocol errors
- Frame parsing ยืม response buffer โดยตรงโดยไม่ copy payloads ทำให้ callers สามารถอ่าน frames ตามลำดับที่เข้ามาได้ เมื่อถอดรหัสล้มเหลว cursor ของ caller จะไม่เลื่อนไปข้างหน้า
- Status codes ครอบคลุม success, streaming entry, stream end, business error, verification code, unauthenticated, unauthorized, rate-limited, function not found, invalid input, batch limit exceeded, internal error และ middleware error
- error model แยก framework status ออกจาก strongly typed business errors; business errors สามารถ auto-convert ด้วย `?`; status codes สามารถส่งกลับแบบเปล่าหรือมี encoded payload ต่อท้าย; status ที่ return โดย extractors สามารถแปลงเป็น business error type ใดก็ได้
- การเรียกใช้ย่อยพร้อมกันภายในแบตช์เดียวกันจะแชร์บริบทของคำขอไว้ด้วยกัน ตัวดึงข้อมูลแบบกำหนดเองจะถูกแคชตามประเภท: เมื่อมีการเรียกใช้ย่อยหลายรายการดึงข้อมูลประเภทเดียวกันพร้อมกัน `from_ctx` จะทำงานเพียงครั้งเดียว ส่วนรายการที่เหลือจะรอเพื่อนำผลลัพธ์กลับมาใช้ใหม่ ในทำนองเดียวกัน ข้อผิดพลาดก็ถูกแชร์ด้วย หากงานดึงข้อมูลถูกยกเลิก ผู้ที่กำลังรอจะได้รับข้อผิดพลาดแทนที่จะค้างอยู่ตลอดไป
- `Ctx::attr` เปิดให้เข้าถึงแอตทริบิวต์ของคำขอที่ถูกติดตั้งโดยมิดเดิลแวร์ ดังนั้นการติดตั้ง `Extract` จากภายนอกจึงสามารถอ่านค่าเหล่านี้ได้โดยที่เคอร์เนลไม่จำเป็นต้องรับรู้ถึงฟิลด์ทางธุรกิจใด ๆ คุกกี้ของอุปกรณ์ รหัสยืนยัน และ IP ของไคลเอนต์ที่เชื่อถือได้จะถูกจัดหาโดย [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) และ [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) ตามลำดับ
- จุดกั้นของการเขียนเฮดเดอร์จะถูกระบุในขณะคอมไพล์ผ่านซิกเนเจอร์: หากแบตช์ไม่มีการเรียกใช้ที่เขียนเฮดเดอร์เลย เฮดเดอร์ของคำตอบจะถูกส่งทันที แต่หากมี การเรียกใช้ย่อยทั้งหมดจะถูกรันพร้อมกันก่อน จากนั้นเฟรมผลลัพธ์จากการเรียกใช้ทั่วไปจะถูกระงับไว้ และเมื่อการเรียกใช้ที่เขียนเฮดเดอร์รายการสุดท้ายเสร็จสิ้น เฮดเดอร์จะถูกรวมและปล่อยออกมาในคราวเดียว จุดกั้นนี้จะถูกปิดเมื่อผู้ส่งการเรียกใช้ทำการ `Drop` ดังนั้นเฮดเดอร์ยังคงถูกปล่อยออกมาแม้ว่าการเรียกใช้ที่เขียนเฮดเดอร์จะเกิดแพนิคหรือถูกยกเลิกก็ตาม
- การเรียกใช้จะถูกปิดหลังเฟรมสิ้นสุดของมัน การส่งซ้ำภายหลังจะถูกละเว้น
- อินเทอร์เฟซสตรีมมิ่งฝั่งเซิร์ฟเวอร์จะส่งเอนทรีอย่างต่อเนื่องผ่าน `StreamTx`; เมื่อไคลเอนต์ตัดการเชื่อมต่อและทำให้ช่องสัญญาณพื้นฐานปิดลง การส่งจะคืนค่าข้อผิดพลาดทันที ซึ่งช่วยให้งานทางธุรกิจสามารถสิ้นสุดลงได้
- สถานะทั้งหมดใช้ `Rc`, `Cell` และ `RefCell` โดยไม่มีการนำล็อกข้ามคอร์ การดำเนินการแบบอะตอมมิก หรือฟิวเจอร์แบบกล่องเข้ามาใช้

## การใช้งาน

ตัวอย่างด้านล่างนี้สอดคล้องกับ `examples/rpc.rs`

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// สาธิตตัวจัดการคำสั่ง
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// ดึงข้อมูลผู้ใช้ที่ล็อกอินแล้วหนึ่งครั้งต่อชุดข้อมูล
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// แสดงข้อผิดพลาดทางธุรกิจ
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// ฟังก์ชันทางธุรกิจ: `?` ส่งต่อสถานะของตัวสกัดไปยัง `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// ส่งคืนพารามิเตอร์ UTF-8
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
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

`Extract::from_ctx` ส่งคืน `Result` ของ crate; `Ctx::extract` ส่งคืน `StatusErr` การแปลงทั้งสองแบบช่วยให้ฟังก์ชันทางธุรกิจสามารถใช้ `?` เพื่อส่งต่อข้อผิดพลาดได้โดยตรง ไม่ว่าจะส่งคืน `Result<T>` หรือ `Result<T, BizErr>` ก็ตาม

## อินเทอร์เฟซ

- `RpcHandler`: `writes_head` และ `call`; โค้ดที่สร้างขึ้นจะดำเนินการจัดส่งสำหรับแต่ละกลุ่มฟังก์ชัน
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; ดำเนินการ `Handler` และสามารถติดตั้งโดยตรงบน `Router::put` พร้อมกับเลเยอร์มิดเดิลแวร์เพิ่มเติมที่ซ้อนกัน
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`
- `Extract` และ `Ext`: สัญญาสำหรับตัวสกัดที่กำหนดเองและประเภทห่อหุ้มสำหรับฟังก์ชันทางธุรกิจ
- `SetHeader`: เพิ่มส่วนหัวของคำตอบและเขียนทับรหัสสถานะ `SetCookie`: เพิ่มคุกกี้
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`
- `StreamTx`: `send` ซึ่งส่งเฟรม `StreamItem`
- `State`, `ApiErr`, `StatusErr`, `Result`: รหัสสถานะ, ตัวบรรทุกข้อผิดพลาด, สถานะของตัวสกัด และชื่อเล่นของผลลัพธ์
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` และ `decode_frame_li`: การเข้ารหัส/ถอดรหัสเฟรมของคำตอบ โดยที่ `FrameRef` ยืมบัฟเฟอร์ต้นทางโดยไม่มีการคัดลอก
- `CallLi` และ `RpcCfg`: ชุดคำขอที่มีขีดจำกัดด้านจำนวนการเรียก, ความยาว และขนาดของร่างคำขอ
