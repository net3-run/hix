[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англис](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Жөнөкөй кытай](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) үчүн капча кайра аракеттенүү далилин алып чыгуучу курал.

Капча абалы кайтарылгандан кийин браузер текшерүү далилин `c` баштыгына салып кайра аракеттенет. Алып чыгуучу бул баштыкты `CaptchaToken` форматына чечмелейт; RPC өзөгүнө бул иш чөйрөсүнө таандык талааны таанып билүүнүн кереги жок.

## Негизги өзгөчөлүктөр

- `c` баштыгын толтуруусуз base64url аркылуу чечмелейт; толтурууну, башка белгилерди жана нөлдөн айырмалуу акыркы биттерди кабыл албайт.
- Бул баштык жок болсо, бош белги катары алынат; баштык бар, бирок бош же жараксыз болсо, `State::ArgsInvalid` кайтарылат — эки учурду айырмалоого болот.
- `require` далил жок болгондо `State::Captcha` кайтарат; мындай ката абалын `?` аркылуу каалагандай иш чөйрөсүнүн натыйжасына айландырууга болот.
- `CAPTCHA_HEADER` баштыктын атын берет, бул CORS үчүн `allow_header` жана тестирлөөдө ыңгайлуу.

## Колдонуу

Төмөнкү мисал `examples/captcha.rs` файлына туура келет.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дистрибьюторду көрсөтүү
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Иш чөйрөсүнүн функциясы: далилди `?` аркылуу өткөрүү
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

Жасалган дистрибьютор далилди `Ext<CaptchaToken>` аркылуу иш чөйрөсүнүн функциясына өткөрөт:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` орноткондо, кайра аракеттенүү суроолорунун баштыгын өткөрүү үчүн `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` колдонуңуз.

## Интерфейс

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` жана `require`; `Extract` ишке ашырылат.
- `CAPTCHA_HEADER`: суроо баштыгынын аты.
