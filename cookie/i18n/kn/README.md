[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ಇಂಗ್ಲಿಷ್](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ಚೀನೀ ಸರಳೀಕೃತ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ಡಿವೈಸ್ Cookie ಮಧ್ಯವರ್ತಿ ಮತ್ತು `DeviceId` ಎಕ್ಸ್‌ಟ್ರ್ಯಾಕ್ಟರ್.

ಲಾಗಿನ್ ಇಲ್ಲದಿದ್ದರೂ ಡಿವೈಸ್‌ಗೆ ಸ್ಥಿರವಾದ ಯಾದೃಚ್ಛಿಕ ಗುರುತು ದೊರೆಯುತ್ತದೆ. ಮಧ್ಯವರ್ತಿಯು ರೂಟಿಂಗ್‌ಗೆ ಮುಂಚೆ ಗುರುತನ್ನು ಪರಿಹರಿಸಿ, ಜಾರಿದ ದಿನವು ನವೀಕರಣ ಅವಧಿಯನ್ನು ಮೀರಿದಾಗ ಮರುಪ್ರಕಟಿಸುತ್ತದೆ; ಫಲಿತಾಂಶವನ್ನು ಅನುರೋಧ ಗುಣಲಕ್ಷಣಗಳಲ್ಲಿ ಬರೆದು ಎಕ್ಸ್‌ಟ್ರ್ಯಾಕ್ಟರ್‌ಗೆ ಓದುಗೊಳಿಸುತ್ತದೆ.

## ಮುಖ್ಯ ವೈಶಿಷ್ಟ್ಯಗಳು

- ಒಂದೇ ಒಂದು `i` Cookie ಮಾತ್ರ ಬಳಸುತ್ತದೆ. ಮೌಲ್ಯವು ಹದಿನಾರು ಬೈಟ್ ಗುರುತಿನ ಪ್ಯಾಡಿಂಗ್-ಇಲ್ಲದ base64url ಎನ್‌ಕೋಡಿಂಗ್, ಅದರ ನಂತರ ಮೂರು ಬೈಟ್ ಜಾರಿದ ದಿನ, ವಿಭಜಕವಿಲ್ಲದೆ. ಮೌಲ್ಯವು ಸ್ಥಿರವಾಗಿ ಇಪ್ಪತ್ತಾರು ಅಕ್ಷರಗಳಿರುತ್ತದೆ; ಗುರುತಿನ ಪೂರ್ವಪ್ರತ್ಯಯವು ನವೀಕರಣದ ಸಮಯದಲ್ಲಿ ಬದಲಾಗುವುದಿಲ್ಲ. ಎಡ್ಜ್ ಪ್ರಾಕ್ಸಿ ಅದರ ಆಧಾರದಲ್ಲಿ ಒಂದು ಡಿವೈಸ್‌ನ್ನು ಅದೇ ಬ್ಯಾಕೆಂಡ್‌ಗೆ ನಿರ್ದಿಷ್ಟಪಡಿಸುತ್ತದೆ.
- ಗುರುತು ಕರೆಯಲ್ಪಟ್ಟಾಗ ಅಥವಾ ಅಕ್ರಮವಾಗಿದ್ದಾಗ ಅದನ್ನು ಯಾದೃಚ್ಛಿಕ ಬೈಟ್‌ಗಳಿಂದ ಬದಲಾಯಿಸಲಾಗುತ್ತದೆ. ಜಾರಿದ ದಿನ ಕರೆಯಲ್ಪಟ್ಟಾಗ ಅಥವಾ ಹಾಳಾಗಿದ್ದಾಗ ಗುರುತನ್ನು ಉಳಿಸಿ, ಮರುಪ್ರಕಟಣೆಯನ್ನು ಮಾತ್ರ ಪ್ರೇರೇಪಿಸಲಾಗುತ್ತದೆ; ಅಂತ್ಯಭಾಗದ ಹಾನಿಯಿಂದ ಗುರುತು ಕಳೆದುಹೋಗುವುದಿಲ್ಲ.
- Cookie ಮೌಲ್ಯವು ನಾಲ್ಕುನೂರು ದಿನಗಳವರೆಗೆ ಸದೃಶವಾಗಿರುತ್ತದೆ, `HttpOnly`, `Secure`, `Path=/` ಮತ್ತು `Partitioned` ಗುಣಗಳೊಂದಿಗೆ. ನವೀಕರಣ ಅವಧಿಯೊಳಗೆ ಮರುಬಳಕೆಯಾಗುವಾಗ ಪ್ರತಿಕ್ರಿಯಾ ಹೆಡರ್ ಬರೆಯುವುದಿಲ್ಲ.
- ಡೊಮೇನ್ ನೀತಿಯು ಸ್ವಯಂಚಾಲಿತ ಮುಖ್ಯ ಡೊಮೇನ್, ಪರಿಶೀಲಿಸಿದ ಸ್ಥಿರ ಡೊಮೇನ್ ಮತ್ತು ಹೋಸ್ಟ್-ಮಾತ್ರ ರೂಪಗಳನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ.
- `DeviceId` ಡಿ `hio_api_core::Extract` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ, `Ctx::attr` ಮೂಲಕ ಗುರುತು ಮತ್ತು ಫ್ಲ್ಯಾಗ್‌ಗಳನ್ನು ಓದುತ್ತದೆ; ಮಧ್ಯವರ್ತಿಯನ್ನು ಅಳವಡಿಸದಿದ್ದರೆ ಹೊಸ ಗುರುತನ್ನು ರಚಿಸಿ, ಕ್ಲೈಂಟ್ Cookie ಅನ್ನು ವಿಶ್ವಾಸ ಮಾಡುವುದಿಲ್ಲ.

## ಬಳಕೆ

ಕೆಳಗಿನ ಉದಾಹರಣೆ `examples/cookie.rs` ಗೆ ಅನುಗುಣವಾಗಿದೆ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ಪ್ರದರ್ಶನ ವಿತರಕ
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

ರಚಿಸಲಾದ ವಿತರಕವು `Ext<DeviceId>` ಮೂಲಕ ಮೌಲ್ಯವನ್ನು ವ್ಯವಹಾರ ಫಲನಕ್ಕೆ ವಹಿಸುತ್ತದೆ; `Ext` ಎಕ್ಸ್‌ಟ್ರ್ಯಾಕ್ಟರ್‌ಗೆ ಡೀರೆಫರೆನ್ಸ್ ಆಗುತ್ತದೆ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ಇಂಟರ್‌ಫೇಸ್‌ಗಳು

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ಮತ್ತು `with_tld_level`; `hio_srv::Layer` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ಮತ್ತು `fixed`; ಹೆಸರು ಅಕ್ರಮವಾಗಿದ್ದರೆ `CookieErr::BadDomain` ಅನ್ನು ಹಿಂತಿರುಗಿಸುತ್ತದೆ.
- `CookieErr`: ಹೆಸರು ಅಥವಾ ಡೊಮೇನ್ ಅಕ್ರಮವಾಗಿರುವುದು, ಅಥವಾ ಸ್ವಯಂಚಾಲಿತ ಮುಖ್ಯ ಡೊಮೇನ್ ಟ್ಯಾಗ್‌ಗಳ ಸಂಖ್ಯೆ 2 ಕ್ಕಿಂತ ಕಡಿಮೆಯಿರುವುದು.
- `DeviceId`: `bin`, `as_b64`, `is_new` ಮತ್ತು `is_renew`; `Extract` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ.
- `DEVICE_ID_LEN`: ಮೂಲ ಗುರುತಿನ ಬೈಟ್ ಉದ್ದ.
