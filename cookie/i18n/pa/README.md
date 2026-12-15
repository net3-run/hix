[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ਲਈ ਡਿਵਾਈਸ ਕੂਕੀ ਮਿਡਲਵੇਅਰ ਅਤੇ `DeviceId` ਐਕਸਟਰੈਕਟਰ।

ਡਿਵਾਈਸ ਲੌਗਇਨ ਕੀਤੇ ਬਿਨਾਂ ਵੀ ਇੱਕ ਸਥਿਰ ਯਾਦ੍ਰਿਚਛਿਕ ਪਛਾਣ ਪ੍ਰਾਪਤ ਕਰਦਾ ਹੈ। ਮਿਡਲਵੇਅਰ ਰੂਟਿੰਗ ਤੋਂ ਪਹਿਲਾਂ ਪਛਾਣ ਨੂੰ ਹੱਲ ਕਰਦਾ ਹੈ, ਜਾਰੀ ਕਰਨ ਦੀ ਤਾਰੀਖ ਨਵੀਨੀਕਰਨ ਅੰਤਰਾਲ ਤੋਂ ਅੱਗੇ ਨਿਕਲ ਜਾਣ 'ਤੇ ਇਸਨੂੰ ਮੁੜ ਜਾਰੀ ਕਰਦਾ ਹੈ, ਅਤੇ ਨਤੀਜੇ ਨੂੰ ਰਿਕਵੈਸਟ ਐਟ੍ਰਿਬਿਊਟਾਂ ਵਿੱਚ ਲਿਖਦਾ ਹੈ ਤਾਂ ਜੋ ਐਕਸਟਰੈਕਟਰ ਇਸਨੂੰ ਪੜ੍ਹ ਸਕੇ।

## ਮੁੱਖ ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- ਇੱਕੋ `i` ਕੂਕੀ ਵਰਤੀ ਜਾਂਦੀ ਹੈ, ਜਿਸਦਾ ਮੁੱਲ 16-ਬਾਈਟ ਪਛਾਣਕਰਤਾ ਦੀ ਅਣ-ਪੈਡ ਕੀਤੀ base64url ਐਨਕੋਡਿੰਗ ਅਤੇ 3-ਬਾਈਟ ਜਾਰੀ ਕਰਨ ਦੀ ਤਾਰੀਖ ਦਾ ਸੰਯੋਜਨ ਹੁੰਦਾ ਹੈ, ਬਿਨਾਂ ਕਿਸੇ ਵੱਖਕਾਰਕ ਦੇ। ਮੁੱਲ ਹਮੇਸ਼ਾ 26 ਅੱਖਰਾਂ ਦਾ ਹੁੰਦਾ ਹੈ; ਨਵੀਨੀਕਰਨ ਵੇਲੇ ਪਛਾਣਕਰਤਾ ਦਾ ਪ੍ਰੀਫਿਕਸ ਬਦਲਦਾ ਨਹੀਂ, ਜਿਸ ਨਾਲ ਐਜ ਪ੍ਰੌਕਸੀਆਂ ਕਿਸੇ ਡਿਵਾਈਸ ਨੂੰ ਉਸੇ ਬੈਕਐਂਡ ਨਾਲ ਪਿਨ ਕਰ ਸਕਦੀਆਂ ਹਨ।
- ਗੁੰਮ ਜਾਂ ਅਮਾਨ ਪਛਾਣਕਰਤਾ ਨੂੰ ਯਾਦ੍ਰਿਚਛਿਕ ਬਾਈਟਾਂ ਨਾਲ ਬਦਲਿਆ ਜਾਂਦਾ ਹੈ। ਗੁੰਮ ਜਾਂ ਖਰਾਬ ਜਾਰੀ ਕਰਨ ਦੀ ਤਾਰੀਖ ਪਛਾਣਕਰਤਾ ਨੂੰ ਸੁਰੱਖਿਅਤ ਰੱਖਦੀ ਹੈ ਅਤੇ ਕੇਵਲ ਮੁੜ-ਜਾਰੀ ਕਰਨ ਨੂੰ ਪ੍ਰੇਰਿਤ ਕਰਦੀ ਹੈ; ਅਖੀਰਲੇ ਹਿੱਸੇ ਵਿੱਚ ਖਰਾਬੀ ਨਾਲ ਪਛਾਣ ਗੁੰਮ ਨਹੀਂ ਹੁੰਦੀ।
- ਕੂਕੀ ਦੀ ਵੈਧਤਾ 400 ਦਿਨਾਂ ਹੈ ਅਤੇ ਇਸ ਵਿੱਚ `HttpOnly`, `Secure`, `Path=/`, ਅਤੇ `Partitioned` ਸ਼ਾਮਲ ਹਨ। ਨਵੀਨੀਕਰਨ ਅੰਤਰਾਲ ਦੇ ਅੰਦਰ ਇਸਨੂੰ ਰਿਸਪਾਂਸ ਹੈਡਰ ਲਿਖੇ ਬਿਨਾਂ ਮੁੜ ਵਰਤਿਆ ਜਾਂਦਾ ਹੈ।
- ਡੋਮੇਨ ਨੀਤੀ ਆਟੋਮੈਟਿਕ eTLD+1, ਪ੍ਰਮਾਣਿਤ ਸਥਿਰ ਡੋਮੇਨ, ਅਤੇ ਕੇਵਲ-ਹੋਸਟ ਵਿਕਲਪਾਂ ਦਾ ਸਮਰਥਨ ਕਰਦੀ ਹੈ।
- `DeviceId`, `hio_api_core::Extract` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ ਅਤੇ `Ctx::attr` ਰਾਹੀਂ ਪਛਾਣਕਰਤਾ ਤੇ ਫਲੈਗ ਪੜ੍ਹਦਾ ਹੈ; ਜਦੋਂ ਮਿਡਲਵੇਅਰ ਮਾਊਂਟ ਨਹੀਂ ਹੁੰਦਾ, ਤਾਂ ਇੱਕ ਨਵੀਂ ਪਛਾਣ ਬਣਾਈ ਜਾਂਦੀ ਹੈ ਅਤੇ ਕਲਾਇੰਟ ਵੱਲੋਂ ਦਿੱਤੀਆਂ ਕੂਕੀਆਂ 'ਤੇ ਭਰੋਸਾ ਨਹੀਂ ਕੀਤਾ ਜਾਂਦਾ।

## ਵਰਤੋਂ

ਹੇਠਲਾ ਉਦਾਹਰਨ `examples/cookie.rs` ਨਾਲ ਮੇਲ ਖਾਂਦਾ ਹੈ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ਡੈਮੋ ਡਿਸਪੈਚਰ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  ਐਸਿੰਕ ਫੰਕਸ਼ਨ ਕਾਲ (&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    ਮੈਚ ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

ਜਨਰੇਟ ਕੀਤਾ ਡਿਸਪੈਚਰ ਮੁੱਲ ਨੂੰ `Ext<DeviceId>` ਰਾਹੀਂ ਬਿਜ਼ਨਸ ਫੰਕਸ਼ਨ ਤੱਕ ਪਹੁੰਚਾਉਂਦਾ ਹੈ; `Ext` ਡੀਰੈਫਰੈਂਸ ਹੋ ਕੇ ਐਕਸਟਰੈਕਟਰ ਬਣ ਜਾਂਦਾ ਹੈ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, ਅਤੇ `with_tld_level`; `hio_srv::Layer` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, ਅਤੇ `fixed`; ਜਦੋਂ ਨਾਮ ਅਮਾਨ ਹੋਵੇ ਤਾਂ `CookieErr::BadDomain` ਵਾਪਸ ਕਰਦਾ ਹੈ।
- `CookieErr`: ਜਦੋਂ ਨਾਮ ਜਾਂ ਡੋਮੇਨ ਅਮਾਨ ਹੋਵੇ, ਜਾਂ ਆਟੋਮੈਟਿਕ eTLD+1 ਵਿੱਚ 2 ਤੋਂ ਘੱਟ ਲੇਬਲ ਹੋਣ, ਤਾਂ ਉੱਠਦਾ ਹੈ।
- `DeviceId`: `bin`, `as_b64`, `is_new`, ਅਤੇ `is_renew`; `Extract` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ।
- `DEVICE_ID_LEN`: ਕੱਚੇ ਆਈਡੈਂਟੀਫਾਇਰ ਦੀ ਬਾਈਟ ਲੰਬਾਈ।
