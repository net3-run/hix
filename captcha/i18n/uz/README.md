[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Sodda xitoycha](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) uchun tasdiqlash kodi qayta yuborish ma'lumotnomasini ajratib oluvchi.

Chaqiruv tasdiqlash kodi holatini qaytargach, brauzer tasdiqlash ma'lumotnomasini `c` sarlavhasiga joylab so'rovni qayta yuboradi. Ajratib oluvchi ushbu sarlavhani `CaptchaToken` ko'rinishiga dekodlaydi, RPC yadrosi esa ushbu biznes maydonini bilishi shart emas.

## Asosiy xususiyatlar

- `c` sarlavhasini qo'smas base64url usulida dekodlaydi; qo'shma belgilar, boshqa belgilar va noldan farqli so'nggi bitlarni rad etadi.
- Ushbu sarlavha mavjud bo'lmasa, ajratib olinadigan qiymat bo'sh belgi bo'ladi; sarlavha mavjud bo'lsa-yu bo'sh yoki no'g'ir bo'lsa, `State::ArgsInvalid` qaytariladi. Bu ikki holatni bir-biridan farqlash mumkin.
- `require` ma'lumotnoma mavjud bo'lmasa, `State::Captcha` qaytaradi; ushbu xatolik holatini `?` orqali istalgan biznes natijasiga aylantirish mumkin.
- `CAPTCHA_HEADER` sarlavha nomini ko'rsatadi, bu CORS uchun `allow_header` va sinovlarda foydalanishni osonlashtiradi.

## Foydalanish

Quyidagi misol `examples/captcha.rs` ga mos keladi.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Tarqatuvchini namoyish etish
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Biznes funksiyasi: ma'lumotnomani `?` orqali uzatish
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

Yaratilgan tarqatuvchi ma'lumotnomani `Ext<CaptchaToken>` orqali biznes funksiyasiga topshiradi:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ni ulashda `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` orqali qayta so'rov sarlavhasiga ruxsat beriladi.

## Interfeys

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` va `require`; `Extract` ni amalga oshiradi.
- `CAPTCHA_HEADER`: so'rov sarlavhasi nomi.
