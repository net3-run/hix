[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ಗಾಗಿ ಡಿವೈಸ್ ಕುಕೀ ಮಿಡ್‌ವೇರ್ ಮತ್ತು `DeviceId` ಎಕ್ಸ್‌ಟ್ರ್ಯಾಕ್ಟರ್.

ಲಾಗಿನ್ ಮಾಡದೆಯೇ ಡಿವೈಸ್‌ಗೆ ಸ್ಥಿರ ಯಾದೃಚ್ಛಿಕ ಗುರುತು ದೊರೆಯುತ್ತದೆ. ಮಿಡ್‌ವೇರ್ ರೂಟಿಂಗ್‌ಗೆ ಮೊದಲು ಗುರುತನ್ನು ಪರಿಹರಿಸುತ್ತದೆ, ಜಾರಿಗೊಳಿಸಿದ ದಿನಾಂಕ ನವೀಕರಣ ಅಂತರವನ್ನು ಮೀರಿದಾಗ ಅದನ್ನು ಮರುಜಾರಿಗೊಳಿಸುತ್ತದೆ ಮತ್ತು ಎಕ್ಸ್‌ಟ್ರ್ಯಾಕ್ಟರ್ ಓದಲು ಫಲಿತಾಂಶವನ್ನು ಅನುರೋಧದ ಗುಣಲಕ್ಷಣಗಳಲ್ಲಿ ಬರೆಯುತ್ತದೆ.

## ಮುಖ್ಯ ವೈಶಿಷ್ಟ್ಯಗಳು

- ಒಂದೇ `i` ಕುಕೀ ಬಳಸಲಾಗುತ್ತದೆ; ಅದರ ಮೌಲ್ಯವು 16-ಬೈಟ್ ಗುರುತಿನ ಪ್ಯಾಡ್‌ರಹಿತ base64url ಎನ್‌ಕೋಡಿಂಗ್‌ನು 3-ಬೈಟ್ ಜಾರಿಗೊಳಿಸಿದ ದಿನಾಂಕದ ನಂತರ ಹೊಂದಿದ್ದು, ಯಾವುದೇ ವಿಭಜಕವಿಲ್ಲ. ಮೌಲ್ಯವು ಯಾವಾಗಲೂ 26 ಅಕ್ಷರಗಳಾಗಿರುತ್ತದೆ; ನವೀಕರಣದ ವೇಳೆ ಗುರುತಿನ ಮುಂದಿನ ಭಾಗ ಬದಲಾಗದ್ದರಿಂದ ಎಡ್ಜ್ ಪ್ರಾಕ್ಸಿಗಳು ಡಿವೈಸ್ ಅನ್ನು ಅದೇ ಬ್ಯಾಕೆಂಡ್‌ಗೆ ಸಂಪರ್ಕಿಸಬಹುದು.
- ಗುರುತು ಕಾಣೆಯಾಗಿದ್ದರೆ ಅಥವಾ ಅಮಾನ್ಯವಾಗಿದ್ದರೆ ಅದನ್ನು ಯಾದೃಚ್ಛಿಕ ಬೈಟ್‌ಗಳಿಂದ ಬದಲಾಯಿಸಲಾಗುತ್ತದೆ. ಜಾರಿಗೊಳಿಸಿದ ದಿನಾಂಕ ಕಾಣೆಯಾಗಿದ್ದರೆ ಅಥವಾ ಹಾಳಾಗಿದ್ದರೆ ಗುರುತು ಸಂರಕ್ಷಿಸಲ್ಪಟ್ಟು ಮರುಜಾರಿಗೊಳಿಸುವಿಕೆಯನ್ನು ಮಾತ್ರ ಪ್ರೇರೇಪಿಸಲಾಗುತ್ತದೆ; ಅಂತ್ಯದಲ್ಲಿನ ಹಾನಿಯಿಂದ ಗುರುತು ಕಳೆದುಹೋಗುವುದಿಲ್ಲ.
- ಕುಕೀಗೆ 400 ದಿನಗಳ ಮಾನ್ಯತಾ ಅವಧಿಯಿದ್ದು `HttpOnly`, `Secure`, `Path=/` ಮತ್ತು `Partitioned` ಗುಣಲಕ್ಷಣಗಳನ್ನು ಹೊಂದಿದೆ. ನವೀಕರಣ ಅಂತರದೊಳಗೆ ಪ್ರತಿಕ್ರಿಯೆ ಹೆಡರ್‌ಗಳನ್ನು ಬರೆಯದೆ ಅದನ್ನು ಮರುಬಳಸಲಾಗುತ್ತದೆ.
- ಡೊಮೇನ್ ನೀತಿಯು ಸ್ವಯಂಚಾಲಿತ eTLD+1, ಪರಿಶೀಲಿಸಿದ ನಿಶ್ಚಿತ ಡೊಮೇನ್ ಮತ್ತು ಹೋಸ್ಟ್-ಮಾತ್ರ ಆಯ್ಕೆಗಳನ್ನು ಬೆಂಬಲಿಸುತ್ತದೆ.
- `DeviceId` ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ `hio_api_core::Extract`, `Ctx::attr` ಮೂಲಕ ಗುರುತು ಮತ್ತು ಫ್ಲ್ಯಾಗ್‌ಗಳನ್ನು ಓದುತ್ತದೆ; ಮಿಡ್‌ವೇರ್ ಅಳವಡಿಸಲಾಗಿಲ್ಲದಿದ್ದರೆ ಹೊಸ ಗುರುತು ರಚಿಸಲಾಗುತ್ತದೆ ಮತ್ತು ಕ್ಲೈಂಟ್ ಒದಗಿಸಿದ ಕುಕೀಗಳನ್ನು ವಿಶ್ವಾಸಾರ್ಹವೆಂದು ಪರಿಗಣಿಸಲಾಗುವುದಿಲ್ಲ.

## ಬಳಕೆ

ಕೆಳಗಿನ ಉದಾಹರಣೆಯು `examples/cookie.rs` ಗೆ ಅನುರೂಪವಾಗಿದೆ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ಡೆಮೊ ಡಿಸ್ಪ್ಯಾಚರ್
Api ಎಂಬ ರಚನೆಯನ್ನು ವ್ಯಾಖ್ಯಾನಿಸಿ;

Apiಗಾಗಿ RpcHandler ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸಿ:
  writes_head ಎಂಬ ಫಂಕ್ಷನ್ ಅನ್ನು ವ್ಯಾಖ್ಯಾನಿಸಿ:
    ತಪ್ಪು
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    ctx.extract::<DeviceId>().await ಅನ್ನು ಹೊಂದಿಸಿ:
      ಸರಿಯಾದ ಫಲಿತಾಂಶ ಸಿಕ್ಕರೆ:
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

ರಚಿಸಲಾದ ಡಿಸ್‌ಪ್ಯಾಚರ್ `Ext<DeviceId>` ಮೂಲಕ ಮೌಲ್ಯವನ್ನು ವ್ಯವಹಾರ ಕಾರ್ಯಕ್ಕೆ ರವಾನಿಸುತ್ತದೆ; `Ext` ಎಕ್ಸ್‌ಟ್ರ್ಯಾಕ್ಟರ್ ಅನ್ನು ಡಿರೆಫರೆನ್ಸ್ ಮಾಡುತ್ತದೆ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, ಮತ್ತು `with_tld_level`; `hio_srv::Layer` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, ಮತ್ತು `fixed`; ಹೆಸರು ಅಮಾನ್ಯವಾಗಿದ್ದಾಗ `CookieErr::BadDomain` ಅನ್ನು ಹಿಂತಿರುಗಿಸುತ್ತದೆ.
- `CookieErr`: ಹೆಸರು ಅಥವಾ ಡೊಮೇನ್ ಅಮಾನ್ಯವಾಗಿದ್ದಾಗ, ಅಥವಾ ಸ್ವಯಂಚಾಲಿತ eTLD+1 ನಲ್ಲಿ 2 ಕ್ಕಿಂತ ಕಡಿಮೆ ಲೇಬಲ್‌ಗಳಿದ್ದಾಗ ಉಂಟಾಗುತ್ತದೆ.
- `DeviceId`: `bin`, `as_b64`, `is_new`, ಮತ್ತು `is_renew`; `Extract` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ.
- `DEVICE_ID_LEN`: ಮೂಲ ಗುರುತಿಸೂಚಕದ ಬೈಟ್ ಉದ್ದ.
