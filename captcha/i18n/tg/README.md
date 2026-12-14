[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Инглисӣ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Чинии содда](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Гирандаи маълумоти тасдиқии такрории санҷиши капчаи [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Пас аз он ки баргардондан ҳолати капчаро бармегардонад, браузер маълумоти тасдиқиро ба сари `c` ҷой дода, такрор мекунад. Гиранда ин сарро ба `CaptchaToken` декод мекунад ва ядрои RPC лозим нест, ки ин майдони хидматиро шиносад.

## Хусусиятҳои асосӣ

- Сари `c`-ро бо base64url-и бе пуркунӣ декод мекунад ва пуркунӣ, аломатҳои ғайримувофиқ ва битҳои охири ғайрисифрро рад мекунад.
- Ҳангоми набудани ин сар, нишони холӣ гирифта мешавад; агар сар мавҷуд бошад, вале холӣ ё ғайриқонунии бошад, `State::ArgsInvalid` бармегардонад — ин ду ҳолатро метавон фарқ кард.
- `require` ҳангоми набудани маълумоти тасдиқӣ `State::Captcha`-ро бармегардонад; ин хатои ҳолатро метавон бо `?` ба ҳар гуна натиҷаи хидматӣ табдил дод.
- `CAPTCHA_HEADER` номи сарро медиҳад, ки барои `allow_header`-и CORS ва санҷишҳо муфид аст.

## Истифода

Намунаҳои зер ба `examples/captcha.rs` мувофиқанд.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Тақсимкунандаи намунавӣ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Функсияи хидматӣ: бо `?` маълумоти тасдиқиро мустақиман интиқол медиҳад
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

Тақсимкунандаи тавлидшуда маълумоти тасдиқиро бо `Ext<CaptchaToken>` ба функсияи хидматӣ медиҳад:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Ҳангоми насб кардани `hio_srv_mw::Cors` аз `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` истифода баред, то сари дархости такрориро иҷозат диҳед.

## Интерфейс

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ва `require`; инчунин `Extract`-ро амалӣ мекунад.
- `CAPTCHA_HEADER`: номи сари дархост.
