[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Извлачач креденцијала за поновни покушај CAPTCHA-а за [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Када позив врати статус CAPTCHA-а, прегледач поново покушава са верификационим креденцијалом у заглављу `c`. Извлачач декодира то заглавље у `CaptchaToken`, тако да RPC језгро не мора бити упознато са овом пословном променљивом.

## Основне карактеристике

- Декодира заглавље `c` као base64url без пуњења, одбацујући пуњење, стране карактере и не-нули крајње битове.
- Када заглавље не постоји, извлачење даје маркер за непостојање; када заглавље постоји, али је празно или неисправно, враћа `State::ArgsInvalid` — ова два случаја се разликују.
- `require` враћа `State::Captcha` када креденцијал не постоји; ову грешку стања може се претворити у било који пословни резултат преко `?`.
- `CAPTCHA_HEADER` обезбеђује назив заглавља за употребу са CORS `allow_header` и у тестовима.

## Употреба

Примери испод одговарају датотеци `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрациони диспечер
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Пословна функција: проследити креденцијал преко `?`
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

Генерисани диспечер предаје креденцијал пословној функцији преко `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

При монтирању `hio_srv_mw::Cors`, користите `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` да бисте дозволили заглавље захтева за поновни покушај.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` и `require`; реализује `Extract`.
- `CAPTCHA_HEADER`: име заглавља захтева.
