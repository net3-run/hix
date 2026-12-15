[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Извличачът на идентификационни данни за повторен опит при капча за [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

След като повикване върне статус на капча, браузърът прави повторен опит с идентификационните данни за верификация в заглавката `c`. Извличачът декодира тази заглавка в `CaptchaToken`, така че RPC ядрото не трябва да познава това бизнес поле.

## Основни функции

- Декодира заглавката `c` като base64url без допълващи знаци, като отхвърля padding, чужди символи и ненулеви крайни битове.
- Когато заглавката липсва, извличането връща маркер за липса; когато заглавката присъства, но е празна или невалидна, се връща `State::ArgsInvalid` — двата случая са разграничими.
- `require` връща `State::Captcha`, когато няма налични идентификационни данни; тази грешка в статуса може да се конвертира във всякакви бизнес резултат чрез `?`.
- `CAPTCHA_HEADER` предоставя името на заглавката за използване с CORS `allow_header` и в тестовете.

## Използване

Примерите по-долу съответстват на `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демо диспечер
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Бизнес функция: предаване на идентификационните данни чрез `?`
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

Генерианият диспечер предава идентификационните данни на бизнес функцията чрез `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Когато монтирате `hio_srv_mw::Cors`, използвайте `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, за да разрешите заглавката на заявката за повторен опит.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` и `require`; реализира `Extract`.
- `CAPTCHA_HEADER`: името на заглавката на заявката.
