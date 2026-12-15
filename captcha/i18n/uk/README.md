[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Модуль вилучення облікових даних для повторних запитів CAPTCHA для [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Після того як виклик повертає статус CAPTCHA, браузер повторює запит із обліковими даними верифікації в заголовку `c`. Екстрактор декодує цей заголовок у `CaptchaToken`, тому ядру RPC не потрібна інформація про це бізнесове поле.

## Основні можливості

- Декодує заголовок `c` як base64url без доповнення, відхиляючи доповнення, чужі символи та ненульові кінцеві біти.
- Якщо заголовок відсутній, витягування повертає маркер відсутності; якщо заголовок наявний, але порожній або має некоректний формат, повертається `State::ArgsInvalid` — ці два випадки є розрізнюваними.
- `require` повертає `State::Captcha`, якщо облікові дані відсутні; цю помилку стану можна перетворити на будь-який бізнесовий результат через `?`.
- `CAPTCHA_HEADER` надає назву заголовка для використання з CORS `allow_header` та в тестах.

## Використання

Наведені нижче приклади відповідають `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстраційний диспетчер
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Бізнесова функція: передача облікових даних через `?`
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

Згенерований диспетчер передає облікові дані в бізнесову функцію через `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Під час підключення `hio_srv_mw::Cors` використовуйте `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, щоб дозволити заголовок повторного запиту.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` та `require`; реалізує `Extract`.
- `CAPTCHA_HEADER`: назва заголовка запиту.
