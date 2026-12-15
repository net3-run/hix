[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) үчүн CAPTCHA кайталоо дипломатын алуу куралы.

Кайрылуу CAPTCHA абалын кайтаргандан кийин, браузер `c` башындагы текшерүү дипломаты менен кайра аракет кылат. Алуучу бул башты `CaptchaToken` форматына чечмелейт, ошондуктан RPC өзөгү бул бизнес талаасы жөнүндө билбей калат.

## Негизги мүмкүнчүлүктөр

- `c` башын толтурулбаган base64url катары чечмелейт; толтурууну, чет белгилерди жана нөлдөн айырмалуу акыркы биттерди четтетет.
- Баш жок болсо, алуу `none` белгисин берет; баш бар, бирок бош же туура эмес болсо, `State::ArgsInvalid` кайтарат — эки учурду айырмалоого болот.
- `require` дипломат жок болсо `State::Captcha` абалын кайтарат; бул абалдагы ката `?` аркылуу каалаган бизнес натыйжасына айландырылышы мүмкүн.
- `CAPTCHA_HEADER` CORS `allow_header` жана тесттерде колдонуу үчүн баштын атын берет.

## Колдонуу

Төмөнкү мисалдар `examples/captcha.rs` файлына туура келет.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрациялык диспетчер
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Бизнес функция: дипломатты `?` аркылуу өткөрүү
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

Жасалган диспетчер дипломатты `Ext<CaptchaToken>` аркылуу бизнес функциясына өткөрөт:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` орноткондо, кайталоо суроосунун башын уруксаттоо үчүн `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` колдонуңуз.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` жана `require`; `Extract` аткарат.
- `CAPTCHA_HEADER`: суроо башынын ысмы.
