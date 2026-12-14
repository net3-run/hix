[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Английски](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Опростен китайски](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Извличач на удостоверения за повторен опит с капча на [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

След като извикването върне състоянието на капчата, браузърът поставя удостоверението за верификация в заглавката `c` и прави повторен опит. Извличачът декодира тази заглавка до `CaptchaToken`, без ядрото на RPC да трябва да познава това бизнес поле.

## Основни характеристики

- Декодира заглавката `c` като base64url без допълване и отхвърля допълване, нестандартни знаци и ненулеви крайни битове.
- При липса на тази заглавка се извлича празен маркер; ако заглавката съществува, но е празна или невалидна, се връща `State::ArgsInvalid` – двата случая могат да се различават.
- `require` връща `State::Captcha`, когато няма удостоверение; тази състоятелна грешка може да се преобразува в произволен бизнес резултат чрез `?`.
- `CAPTCHA_HEADER` задава името на заглавката, което улеснява използването му в `allow_header` на CORS и при тестване.

## Използване

Следващият пример съответства на `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Примерен дистрибутор
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Бизнес функция: предава удостоверението нататък чрез `?`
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

Генерираният дистрибутор предава удостоверението на бизнес функцията чрез `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

При монтиране на `hio_srv_mw::Cors` използвайте `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, за да разрешите заглавката на повторната заявка.

## Интерфейс

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` и `require`; реализира `Extract`.
- `CAPTCHA_HEADER`: името на заглавката на заявката.
