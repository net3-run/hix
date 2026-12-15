[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англиски](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Опростен кинески](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Извлекувач на акредитиви за повторен обид на капча за [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Откако повикот ќе врати статус на капча, прелистувачот повторно се обидува со акредитивот за верификација во заглавието `c`. Извлекувачот го декодира тоа заглавје во `CaptchaToken`, па на RPC-језгрото не му е потребно да го познава ова деловно поле.

## Основни функции

- Го декодира заглавието `c` како base64url без дополнување, отфрлајќи дополнувања, странски знаци и нула-различни завршни битови.
- Кога заглавието недостига, извлекувањето дава ознака за отсуство; кога заглавието е присутно, но е празно или неправилно форматирано, се враќа `State::ArgsInvalid` — двете случаи можат да се разликуваат.
- `require` враќа `State::Captcha` кога нема акредитив; оваа грешка во статусот може да се претвори во кој било деловен резултат преку `?`.
- `CAPTCHA_HEADER` го дава името на заглавието за употреба со CORS `allow_header` и во тестовите.

## Употреба

Примерите подолу соодветствуваат на `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демо-диспечер
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Деловна функција: пренеси го акредитивот преку `?`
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

Генерираниот диспечер му го предава акредитивот на деловната функција преку `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Кога монтирате `hio_srv_mw::Cors`, користете `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` за да го дозволите заглавието на барањето за повторен обид.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` и `require`; имплементира `Extract`.
- `CAPTCHA_HEADER`: името на заглавието на барањето.
