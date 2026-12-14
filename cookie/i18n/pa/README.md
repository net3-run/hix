[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ਅੰਗਰੇਜ਼ੀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ਸਰਲ ਚੀਨੀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ਦਾ ਡਿਵਾਈਸ Cookie ਮਿਡਲਵੇਅਰ ਅਤੇ `DeviceId` ਐਕਸਟਰੈਕਟਰ।

ਡਿਵਾਈਸ ਲੌਗਇਨ ਕੀਤੇ ਬਿਨਾਂ ਵੀ ਇੱਕ ਸਥਿਰ ਯਾਦ੍ਰਿਚਛਿਕ ਪਛਾਣ ਪ੍ਰਾਪਤ ਕਰ ਸਕਦਾ ਹੈ। ਮਿਡਲਵੇਅਰ ਰੂਟਿੰਗ ਤੋਂ ਪਹਿਲਾਂ ਪਛਾਣ ਵਿਸ਼ਲੇਸ਼ਣ ਕਰਦਾ ਹੈ, ਜੇ ਜਾਰੀ ਕਰਨ ਦੀ ਮਿਤੀ ਨਵੀਨੀਕਰਨ ਅੰਤਰਾਲ ਤੋਂ ਅੱਗੇ ਹੋਵੇ ਤਾਂ ਇਸਨੂੰ ਮੁੜ ਭੇਜਦਾ ਹੈ, ਅਤੇ ਨਤੀਜੇ ਨੂੰ ਰਿਕਵੇਸਟ ਐਟ੍ਰਿਬਿਊਟਾਂ ਵਿੱਚ ਲਿਖਦਾ ਹੈ, ਤਾਂ ਜੋ ਐਕਸਟਰੈਕਟਰ ਇਸਨੂੰ ਪੜ੍ਹ ਸਕੇ।

## ਮੁੱਖ ਵਿਸ਼ੇਸ਼ਤਾਵਾਂ

- ਸਿਰਫ਼ ਇੱਕ `i` Cookie ਵਰਤਦਾ ਹੈ, ਜਿਸਦਾ ਮੁੱਲ ਸੋਲ੍ਹਾਂ ਬਾਈਟ ਪਛਾਣਕਰਤਾ ਦਾ ਬਿਨਾਂ ਪੈਡਿੰਗ ਵਾਲਾ base64url-ਕੋਡਿਤ ਰੂਪ ਹੁੰਦਾ ਹੈ, ਜਿਸਦੇ ਬਾਅਦ ਤਿੰਨ ਬਾਈਟ ਜਾਰੀ ਕਰਨ ਦੀ ਮਿਤੀ ਬਿਨਾਂ ਕਿਸੇ ਵੱਥਕ ਦੇ ਆਉਂਦੀ ਹੈ। ਮੁੱਲ ਹਮੇਸ਼ਾਂ ਛੱਬੀ ਅੱਖਰਾਂ ਦਾ ਹੁੰਦਾ ਹੈ, ਪਛਾਣਕਰਤਾ ਦਾ ਪ੍ਰੀਫਿਕਸ ਨਵੀਨੀਕਰਨ ਵੇਲੇ ਬਰਕਰਾਰ ਰਹਿੰਦਾ ਹੈ, ਜਿਸਦੇ ਆਧਾਰ ’ਤੇ ਐਜ ਪ੍ਰੌਕਸੀ ਇੱਕ ਡਿਵਾਈਸ ਨੂੰ ਉਸੇ ਬੈਕਐਂਡ ਨਾਲ ਜੋੜ ਕੇ ਰੱਖਦਾ ਹੈ।
- ਜੇ ਪਛਾਣਕਰਤਾ ਗਾਇਬ ਜਾਂ ਅਮਾਨ ਹੋਵੇ ਤਾਂ ਇਸਨੂੰ ਯਾਦ੍ਰਿਚਛਿਕ ਬਾਈਟਾਂ ਨਾਲ ਬਦਲਿਆ ਜਾਂਦਾ ਹੈ। ਜੇ ਜਾਰੀ ਕਰਨ ਦੀ ਮਿਤੀ ਗਾਇਬ ਜਾਂ ਖਰਾਬ ਹੋਵੇ ਤਾਂ ਪਛਾਣਕਰਤਾ ਬਰਕਰਾਰ ਰਹਿੰਦਾ ਹੈ, ਸਿਰਫ਼ ਮੁੜ-ਭੇਜਣ ਦੀ ਕਾਰਵਾਈ ਹੁੰਦੀ ਹੈ, ਅਤੇ ਅੰਤਿਕ ਭਾਗ ਦੀ ਖਰਾਬੀ ਨਾਲ ਪਛਾਣ ਨਹੀਂ ਗੁੰਮ ਹੁੰਦੀ।
- Cookie ਦੀ ਵੈਧਤਾ ਚਾਰ ਸੌ ਦਿਨ ਹੈ, ਅਤੇ ਇਸ ਵਿੱਚ `HttpOnly`, `Secure`, `Path=/` ਅਤੇ `Partitioned` ਸ਼ਾਮਲ ਹਨ। ਨਵੀਨੀਕਰਨ ਅੰਤਰਾਲ ਦੇ ਅੰਦਰ ਮੁੜ-ਵਰਤੋਂ ਕਰਨ ’ਤੇ ਰਿਸਪਾਂਸ ਹੈਡਰ ਨਹੀਂ ਲਿਖਿਆ ਜਾਂਦਾ।
- ਡੋਮੇਨ ਨੀਤੀ ਆਟੋਮੈਟਿਕ ਮੁੱਖ ਡੋਮੇਨ, ਜਾਂਚੇ ਹੋਏ ਸਥਿਰ ਡੋਮੇਨ ਅਤੇ ਕੇਵਲ ਹੋਸਟ ਵਿਕਲਪਾਂ ਦਾ ਸਮਰਥਨ ਕਰਦੀ ਹੈ।
- `DeviceId`, `hio_api_core::Extract` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ ਅਤੇ `Ctx::attr` ਰਾਹੀਂ ਪਛਾਣਕਰਤਾ ਤੇ ਝੰਡੇ ਪੜ੍ਹਦਾ ਹੈ; ਜੇ ਮਿਡਲਵੇਅਰ ਨਹੀਂ ਲਗਾਇਆ ਗਿਆ ਤਾਂ ਇਹ ਨਵੀਂ ਪਛਾਣ ਬਣਾਉਂਦਾ ਹੈ ਅਤੇ ਕਲਾਇੰਟ Cookie ’ਤੇ ਭਰੋਸਾ ਨਹੀਂ ਕਰਦਾ।

## ਵਰਤੋਂ

ਹੇਠਲਾ ਉਦਾਹਰਨ `examples/cookie.rs` ਨਾਲ ਮੇਲ ਖਾਂਦਾ ਹੈ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ਪ੍ਰਦਰਸ਼ਨੀ ਡਿਸਟ੍ਰਿਬਿਊਟਰ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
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

ਬਣਾਇਆ ਗਿਆ ਡਿਸਟ੍ਰਿਬਿਊਟਰ `Ext<DeviceId>` ਰਾਹੀਂ ਮੁੱਲ ਨੂੰ ਬਿਜ਼ਨਸ ਫੰਕਸ਼ਨ ਨੂੰ ਸੌਂਪਦਾ ਹੈ, `Ext` ਇਸਨੂੰ ਡੀਰੈਫਰੈਂਸ ਕਰਕੇ ਐਕਸਟਰੈਕਟਰ ਤੱਕ ਪਹੁੰਚਾਉਂਦਾ ਹੈ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ਇੰਟਰਫੇਸ

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ਅਤੇ `with_tld_level`; `hio_srv::Layer` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ਅਤੇ `fixed`; ਨਾਮ ਅਮਾਨ ਹੋਣ ’ਤੇ `CookieErr::BadDomain` ਵਾਪਸ ਕਰਦਾ ਹੈ।
- `CookieErr`: ਨਾਮ ਜਾਂ ਡੋਮੇਨ ਅਮਾਨ ਹੋਵੇ, ਜਾਂ ਆਟੋਮੈਟਿਕ ਮੁੱਖ ਡੋਮੇਨ ਦੇ ਟੀਐੱਲਡਾਂ ਦੀ ਗਿਣਤੀ 2 ਤੋਂ ਘੱਟ ਹੋਵੇ।
- `DeviceId`: `bin`, `as_b64`, `is_new` ਅਤੇ `is_renew`; `Extract` ਨੂੰ ਲਾਗੂ ਕਰਦਾ ਹੈ।
- `DEVICE_ID_LEN`: ਮੂਲ ਪਛਾਣਕਰਤਾ ਦੀ ਬਾਈਟ ਲੰਬਾਈ।
