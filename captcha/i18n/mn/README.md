[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-д зориулсан капчагийн дахин оролдох баталгаажуулалтын мэдээллийг сорогч.

Дуудлага капчагийн статус буцаасны дараа браузер `c` толгойн мэдээлэл дэх баталгаажуулалтын мэдээлэл ашиглан дахин оролдоно. Сорогч тухайн толгойн мэдээллийг `CaptchaToken` болгон тайлбарладаг тул RPC-ийн цөмийн тухай бизнесийн талбарын талаар мэдэх шаардлагагүй.

## Үндсэн онцлогууд

- `c` толгойн мэдээллийг нөхөөсгүй base64url хэлбэрээр тайлбарлаж, нөхөөс, харьяа бус тэмдэгт болон тэгээс өөр сүүлчийн битүүдийг татгалзана.
- Толгойн мэдээлэл байхгүй бол сорох үйлдэл none тэмдэг буцаана; толгойн мэдээлэл байгаа ч хоосон эсвэл буруу хэлбэртэй бол `State::ArgsInvalid` буцаана — эдгээр хоёр тохиолдлыг ялган таньж болно.
- Баталгаажуулалтын мэдээлэл байхгүй үед `require` нь `State::Captcha` буцаана; энэ статусын алдааг `?` ашиглан аливаа бизнесийн үр дүн болгон хувиргаж болно.
- `CAPTCHA_HEADER` нь CORS-ийн `allow_header` болон тестүүдэд ашиглах толгойн нэрийг өгнө.

## Ашиглалт

Доорх жишээнүүд `examples/captcha.rs`-тэй харгалзана.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Жишээ диспетчер
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Бизнесийн функц: баталгаажуулалтын мэдээллийг `?` ашиглан дамжуулна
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

Үүсгэсэн диспетчер баталгаажуулалтын мэдээллийг `Ext<CaptchaToken>` ашиглан бизнесийн функцэд хүлээлгэн өгнө:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`-ыг холбохдоо дахин хүсэлтийн толгойг зөвшөөрөхөд `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`-ийг ашиглана уу.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` болон `require`; `Extract`-ийг хэрэгжүүлнэ.
- `CAPTCHA_HEADER`: хүсэлтийн толгойн нэр.
