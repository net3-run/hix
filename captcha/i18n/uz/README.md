[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) uchun captcha qayta ishlash krediti ajratuvchisi.

Qo'ng'iroq captcha holatini qaytarganda, brauzer `c` sarlavhasidagi tasdiqlash krediti bilan qayta urinadi. Ajratuvchi ushbu sarlavhani `CaptchaToken` ga dekodlaydi, shuning uchun RPC yadrosi bu biznes maydoni haqida xabardor bo'lishi shart emas.

## Asosiy imkoniyatlar

- `c` sarlavhasini to'ldirilmagan base64url sifatida dekodlaydi, to'ldirishni, tashqi simvollarni va noldan farqli oxirgi bitlarni rad etadi.
- Sarlavha mavjud bo'lmasa, ajratish bo'sh belgini qaytaradi; sarlavha mavjud, lekin bo'sh yoki noto'g'ri formatdagi bo'lsa, `State::ArgsInvalid` qaytariladi — bu ikki holat ajralib ko'rinadi.
- `require` kredit mavjud bo'lmasa `State::Captcha` qaytaradi; ushbu holat xatosi `?` orqali istalgan biznes natijasiga aylantirilishi mumkin.
- `CAPTCHA_HEADER` CORS `allow_header` hamda testlarda ishlash uchun sarlavha nomini ta'minlaydi.

## Ishlatish

Pastdagi misollar `examples/captcha.rs` ga mos keladi.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo disparcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Biznes funksiya: kreditni `?` orqali o'tkazib yuborish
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

Generatsiya qilingan disparcher kreditni `Ext<CaptchaToken>` orqali biznes funksiya ga topshiradi:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`ni ulashda, qayta so'rov boshqaruvchisiga ruxsat berish uchun `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` dan foydalaning.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` va `require`; `Extract`ni amalga oshiradi.
- `CAPTCHA_HEADER`: so'rov boshqaruvchisining nomi.
