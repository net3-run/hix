[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англиски](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Поедноставен кинески](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Извлекувач на овластувања за повторен обид со капча на [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Откако повикувањето ќе ја врати состојбата на капчата, прелистувачот повторно го испраќа барањето со овластувањето за потврдување во заглавјето `c`. Извлекувачот го декодира тоа заглавје во `CaptchaToken`, па јадрото на RPC не мора да го познава ова деловно поле.

## Основни карактеристики

- Го декодира заглавјето `c` како base64url без дополнување и ги одбива дополнувањата, несовпаѓачките знаци и ненулестите завршни битови.
- Кога заглавјето недостига, се извлекува празен ознак; кога заглавјето постои, но е празно или неважечко, се враќа `State::ArgsInvalid`, па двете случаи можат да се разликуваат.
- Кога нема овластување, `require` враќа `State::Captcha`; оваа грешка во состојба може да се претвори во кој било деловен резултат со `?`.
- `CAPTCHA_HEADER` го задава името на заглавјето, што олеснува користење во `allow_header` за CORS и при тестирање.

## Употреба

Следниов пример одговара на `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрациски дистрибутер
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Деловна функција: проследување на овластувањето со `?`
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

Генерираниот дистрибутер им ги предава овластувањата на деловните функции преку `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

При монтирање на `hio_srv_mw::Cors`, користете `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` за да го дозволите заглавјето за повторни обиди.

## Интерфејс

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` и `require`; го имплементира `Extract`.
- `CAPTCHA_HEADER`: името на заглавјето во барањето.
