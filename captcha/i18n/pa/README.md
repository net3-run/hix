[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ਲਈ ਕੈਪਚਾ ਮੁੜ-ਪ੍ਰਯਾਸ ਕ੍ਰੈਡੈਂਸ਼ੀਅਲ ਐਕਸਟਰੈਕਟਰ।

ਜਦੋਂ ਕਿਸੇ ਕਾਲ ਤੋਂ ਕੈਪਚਾ ਸਥਿਤੀ ਵਾਪਸ ਆਉਂਦੀ ਹੈ, ਤਾਂ ਬ੍ਰਾਊਜ਼ਰ `c` ਹੈਡਰ ਵਿੱਚ ਮੌਜੂਦ ਸੰਪੂਰਨਤਾ ਕ੍ਰੈਡੈਂਸ਼ੀਅਲ ਨਾਲ ਮੁੜ-ਪ੍ਰਯਾਸ ਕਰਦਾ ਹੈ। ਇਹ ਐਕਸਟਰੈਕਟਰ ਉਸ ਹੈਡਰ ਨੂੰ ਡੀਕੋਡ ਕਰਕੇ ਇੱਕ `CaptchaToken` ਵਿੱਚ ਬਦਲਦਾ ਹੈ, ਇਸ ਲਈ RPC ਕਰਨਲ ਨੂੰ ਇਸ ਵਪਾਰਕ ਫੀਲਡ ਬਾਰੇ ਜਾਣਕਾਰੀ ਰੱਖਣ ਦੀ ਲੋੜ ਨਹੀਂ ਹੁੰਦੀ।

## ਮੁੱਖ ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- `c` ਹੈਡਰ ਨੂੰ ਬਿਨਾਂ ਪੈਡਿੰਗ ਵਾਲੇ base64url ਵਜੋਂ ਡੀਕੋਡ ਕਰਦਾ ਹੈ ਅਤੇ ਪੈਡਿੰਗ, ਅਜਨਬੀ ਅੱਖਰਾਂ ਤੇ ਗੈਰ-ਸਿਫ਼ਰ ਆਖਰੀ ਬਿੱਟਾਂ ਨੂੰ ਅਸਵੀਕਾਰ ਕਰਦਾ ਹੈ।
- ਜਦੋਂ ਹੈਡਰ ਮੌਜੂਦ ਨਾ ਹੋਵੇ, ਤਾਂ ਐਕਸਟਰੈਕਸ਼ਨ ਇੱਕ none ਮਾਰਕਰ ਦਿੰਦਾ ਹੈ; ਜਦੋਂ ਹੈਡਰ ਮੌਜੂਦ ਹੋਵੇ ਪਰ ਖਾਲੀ ਜਾਂ ਗਲਤ ਢੰਗ ਨਾਲ ਬਣਿਆ ਹੋਵੇ, ਤਾਂ ਇਹ `State::ArgsInvalid` ਵਾਪਸ ਕਰਦਾ ਹੈ — ਇਹ ਦੋਵੇਂ ਸਥਿਤੀਆਂ ਵੱਖਰੀਆਂ ਪਛਾਣੀਆਂ ਜਾ ਸਕਦੀਆਂ ਹਨ।
- `require` ਉਦੋਂ `State::Captcha` ਵਾਪਸ ਕਰਦਾ ਹੈ ਜਦੋਂ ਕੋਈ ਕ੍ਰੈਡੈਂਸ਼ੀਅਲ ਮੌਜੂਦ ਨਾ ਹੋਵੇ; ਇਸ ਸਥਿਤੀ-ਤਰੁੱਟੀ ਨੂੰ `?` ਰਾਹੀਂ ਕਿਸੇ ਵੀ ਵਪਾਰਕ ਨਤੀਜੇ ਵਿੱਚ ਬਦਲਿਆ ਜਾ ਸਕਦਾ ਹੈ।
- `CAPTCHA_HEADER` CORS `allow_header` ਅਤੇ ਟੈਸਟਾਂ ਵਿੱਚ ਵਰਤਣ ਲਈ ਹੈਡਰ ਦਾ ਨਾਮ ਪ੍ਰਦਾਨ ਕਰਦਾ ਹੈ।

## ਵਰਤੋਂ

ਹੇਠਾਂ ਦਿੱਤੇ ਉਦਾਹਰਨ `examples/captcha.rs` ਨਾਲ ਮੇਲ ਖਾਂਦੇ ਹਨ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ਡੈਮੋ ਡਿਸਪੈਚਰ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ਵਪਾਰਕ ਫੰਕਸ਼ਨ: `?` ਰਾਹੀਂ ਕ੍ਰੈਡੈਂਸ਼ੀਅਲ ਨੂੰ ਅੱਗੇ ਪਾਸ ਕਰੋ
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

ਜਨਰੇਟ ਕੀਤਾ ਡਿਸਪੈਚਰ `Ext<CaptchaToken>` ਰਾਹੀਂ ਕ੍ਰੈਡੈਂਸ਼ੀਅਲ ਨੂੰ ਵਪਾਰਕ ਫੰਕਸ਼ਨ ਤੱਕ ਪਹੁੰਚਾਉਂਦਾ ਹੈ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ਨੂੰ ਮਾਊਂਟ ਕਰਦੇ ਸਮੇਂ, ਰੀਟ੍ਰਾਈ ਆਗਿਆ ਵਾਲੇ ਰੀਕਵੈਸਟ ਹੈਡਰ ਨੂੰ ਚਾਲੂ ਕਰਨ ਲਈ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ਦੀ ਵਰਤੋਂ ਕਰੋ।

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, ਅਤੇ `require`; `Extract` ਲਾਗੂ ਕਰਦਾ ਹੈ।
- `CAPTCHA_HEADER`: ਰੀਕਵੈਸਟ ਹੈਡਰ ਦਾ ਨਾਮ।
