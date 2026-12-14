[![crates.io](https://img.shields.io/crates/v/hix_captcha.svg)](https://crates.io/crates/hix_captcha) [![docs.rs](https://img.shields.io/docsrs/hix_captcha)](https://docs.rs/crate/hix_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hix/blob/main/captcha/README.md) [![简体中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hix/blob/main/captcha/i18n/zh/README.md)

# hix_captcha

Captcha retry token extractor for [hix](https://atomgit.com/net3/hix/tree/main/core).

After a call returns the captcha status, the browser retries it with the verification credential in the `c` header. The extractor decodes that header into a `CaptchaToken` without the RPC kernel knowing the business field.

- [Features](#features)
- [Usage](#usage)
- [Interfaces](#interfaces)

## Features

- Reads the `c` header as unpadded base64url and rejects padding, foreign characters and non-zero trailing bits.
- An absent header extracts an empty token; a present but empty or malformed header fails with `State::ArgsInvalid`, so the two cases stay distinguishable.
- `require` returns `State::Captcha` when no token is present, and the status error converts into any business result with `?`.
- `CAPTCHA_HEADER` names the header for CORS `allow_header` and for tests.

## Usage

The following example matches `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hix_captcha::CaptchaToken;
use hix::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Business function: the token is forwarded with `?`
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

The generated dispatcher hands the token to a business function as `Ext<CaptchaToken>`:

```rust
use hix::{Ext, Result};

pub async fn verify(token: Ext<hix_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Mount `hio_srv_mw::Cors` with `.allow_header(hix_captcha::CAPTCHA_HEADER)` so the browser may send the retry header.

## Interfaces

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` and `require`; it implements `Extract`.
- `CAPTCHA_HEADER`: the request header name.
