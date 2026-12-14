[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Хятад хэл](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) -ийн баталгаажуулалтын код дахин оролдох үеийн итгэлцлийг гарган авагч.

Дуудлага баталгаажуулалтын кодын төлөвийг буцааж өгсөний дараа хөтөч баталгаажуулалтын итгэлцлийг `c` толгойд хийж дахин оролдоно. Гарган авагч уг толгойг `CaptchaToken` болгон тайлбарлах тул RPC цөм нь уг бизнесийн талбарыг мэдэж байх шаардлагагүй.

## Үндсэн онцлогууд

- `c` толгойг нөхцөлгүй base64url-аар тайлбарлаж, нөхцөл, зөрүүтэй тэмдэгт болон тэг бус төгсгөлийн битийг татгалзана.
- Уг толгой алга байвал хоосон тэмдэгт гаргана; толгой байгаа ч хоосон эсвэл буруу бол `State::ArgsInvalid` буцаана. Хоёр тохиолдлыг ялгах боломжтой.
- Итгэлцэл байхгүй үед `require` нь `State::Captcha` буцаана. Энэ төлөвийн алдааг `?` ашиглан аль ч бизнесийн үр дүнд хувиргаж болно.
- `CAPTCHA_HEADER` нь толгойн нэрийг тодорхойлдог тул CORS-ийн `allow_header` болон тестийн хэрэглээнд хялбарчилна.

## Хэрэглэх

Доорх жишээ нь `examples/captcha.rs`-тай харгалзана.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Тархаагчийн жишээ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Бизнесийн функц: `?` ашиглан итгэлцлийг шууд дамжуулна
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

Үүсгэсэн тархаагч `Ext<CaptchaToken>` хэлбэрээр итгэлцлийг бизнесийн функцэд дамжуулна:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`-ийг холбохдоо `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ашиглан дахин оролтын хүсэлтийн толгойг зөвшөөрнө.

## Интерфейс

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` болон `require`; `Extract`-ийг хэрэгжүүлнэ.
- `CAPTCHA_HEADER`: хүсэлтийн толгойн нэр.
