[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ਅੰਗਰੇਜ਼ੀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ਸਰਲੀਕ੍ਰਿਤ ਚੀਨੀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ਦਾ ਕੈਪਚਾ ਮੁੜ-ਕੋਸ਼ਿਸ਼ ਪ੍ਰਮਾਣ-ਪੱਤਰ ਨਿਕਾਸਕ।

ਕਾਲ ਕਰਨ ਤੋਂ ਬਾਅਦ ਜਦੋਂ ਕੈਪਚਾ ਦੀ ਸਥਿਤੀ ਵਾਪਸ ਆਉਂਦੀ ਹੈ, ਬ੍ਰਾਊਜ਼ਰ ਪ੍ਰਮਾਣ-ਪੱਤਰ ਨੂੰ `c` ਹੈਡਰ ਵਿੱਚ ਰੱਖ ਕੇ ਮੁੜ-ਕੋਸ਼ਿਸ਼ ਕਰਦਾ ਹੈ। ਨਿਕਾਸਕ ਇਸ ਹੈਡਰ ਨੂੰ ਡੀਕੋਡ ਕਰਕੇ `CaptchaToken` ਵਿੱਚ ਬਦਲਦਾ ਹੈ; RPC ਕੋਰ ਨੂੰ ਇਸ ਵਪਾਰਕ ਫੀਲਡ ਨੂੰ ਪਛਾਣਨ ਦੀ ਲੋੜ ਨਹੀਂ ਹੈ।

## ਮੁੱਖ ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- `c` ਹੈਡਰ ਨੂੰ ਬਿਨਾਂ ਪੈਡਿੰਗ ਵਾਲੇ base64url ਨਾਲ ਡੀਕੋਡ ਕਰਦਾ ਹੈ, ਪੈਡਿੰਗ, ਬਾਹਰੀ ਕਿਰਦਾਰਾਂ ਤੇ ਗ਼ੈਰ-ਸਿਫ਼ਰ ਅੰਤਿਕ ਬਿੱਟਾਂ ਨੂੰ ਨਕਾਰਦਾ ਹੈ।
- ਜੇ ਇਹ ਹੈਡਰ ਮੌਜੂਦ ਨਾ ਹੋਵੇ, ਤਾਂ ਖਾਲੀ ਮਾਰਕਰ ਨਿਕਾਲਦਾ ਹੈ; ਜੇ ਹੈਡਰ ਮੌਜੂਦ ਹੋਵੇ ਪਰ ਖਾਲੀ ਜਾਂ ਅਮਾਨ ਹੋਵੇ, ਤਾਂ `State::ArgsInvalid` ਵਾਪਸ ਕਰਦਾ ਹੈ—ਇਨ੍ਹਾਂ ਦੋਵਾਂ ਸਥਿਤੀਆਂ ਵਿੱਚ ਫ਼ਰਕ ਕੀਤਾ ਜਾ ਸਕਦਾ ਹੈ।
- ਪ੍ਰਮਾਣ-ਪੱਤਰ ਨਾ ਹੋਣ 'ਤੇ `require` ਦੁਆਰਾ `State::Captcha` ਵਾਪਸ ਕੀਤਾ ਜਾਂਦਾ ਹੈ; ਇਸ ਸਥਿਤੀ ਦੀ ਗ਼ਲਤੀ ਨੂੰ `?` ਰਾਹੀਂ ਕਿਸੇ ਵੀ ਵਪਾਰਕ ਨਤੀਜੇ ਵਿੱਚ ਬਦਲਿਆ ਜਾ ਸਕਦਾ ਹੈ।
- `CAPTCHA_HEADER` ਹੈਡਰ ਦਾ ਨਾਮ ਦਿੰਦਾ ਹੈ, ਜੋ CORS ਦੇ `allow_header` ਅਤੇ ਟੈਸਟਿੰਗ ਲਈ ਸੁਵਿਧਾਜਨਕ ਹੈ।

## ਵਰਤੋਂ

ਹੇਠਾਂ ਦਿੱਤਾ ਉਦਾਹਰਨ `examples/captcha.rs` ਨਾਲ ਮੇਲ ਖਾਂਦਾ ਹੈ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ਡਿਸਟ੍ਰੀਬਿਊਟਰ ਦਾ ਪ੍ਰਦਰਸ਼ਨ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ਵਪਾਰਕ ਫੰਕਸ਼ਨ: `?` ਰਾਹੀਂ ਪ੍ਰਮਾਣ-ਪੱਤਰ ਨੂੰ ਸਿੱਧਾ ਅੱਗੇ ਭੇਜੋ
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

ਤਿਆਰ ਕੀਤਾ ਡਿਸਟ੍ਰੀਬਿਊਟਰ `Ext<CaptchaToken>` ਰਾਹੀਂ ਪ੍ਰਮਾਣ-ਪੱਤਰ ਨੂੰ ਵਪਾਰਕ ਫੰਕਸ਼ਨ ਨੂੰ ਸੌਂਪਦਾ ਹੈ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ਨੂੰ ਮਾਊਂਟ ਕਰਦੇ ਸਮੇਂ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ਦੀ ਵਰਤੋਂ ਕਰਕੇ ਮੁੜ-ਕੋਸ਼ਿਸ਼ ਅਨੁਰੋਧ ਦੇ ਹੈਡਰ ਨੂੰ ਆਗਿਆ ਦਿਓ।

## ਇੰਟਰਫੇਸ

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ਅਤੇ `require`; `Extract` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ।
- `CAPTCHA_HEADER`: ਅਨੁਰੋਧ ਹੈਡਰ ਦਾ ਨਾਮ।
