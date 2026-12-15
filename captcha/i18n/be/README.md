[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![ліцэнзія](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Экстрактар даных для паўторнай спробы капчы для [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Пасля таго як выклік вяртае статус капчы, браўзер спрабуе зноў, выкарыстоўваючы даныя для праверкі з загалоўка `c`. Экстрактар дэкодуе гэты загалавак у `CaptchaToken`, таму ядру RPC не трэба ведаць пра гэтую галіновую логіку.

## Асноўныя магчымасці

- Дэкодуе загалавак `c` як base64url без дапаўненняў, адхіляючы дапаўненні, незнаёмыя сімвалы і ненулявыя канцоўковыя біты.
- Калі загалавак адсутнічае, экстракцыя вяртае маркер адсутнасці; калі загалавак прысутнічае, але пусты або мае няправільны фармат, вяртаецца `State::ArgsInvalid` — гэтыя два выпадкі можна адрозніць.
- `require` вяртае `State::Captcha`, калі даныя для праверкі адсутнічаюць; гэтую памылку можна пераўтварыць у любы галіновы вынік з дапамогай `?`.
- `CAPTCHA_HEADER` задае імя загалоўка для выкарыстання з CORS `allow_header` і ў тэстах.

## Выкарыстанне

Прыведзеныя ніжэй прыклады адпавядаюць `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дэманстрацыйны дыспетчар
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Галіновая функцыя: перадае даныя праз `?`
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

Згенераваны дыспетчар перадае даныя для праверкі галіновай функцыі праз `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Пры мацаванні `hio_srv_mw::Cors` выкарыстоўвайце `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, каб дазволіць загаловак паўторнага запыту.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` і `require`; рэалізуе `Extract`.
- `CAPTCHA_HEADER`: назва загаловка запыту.
