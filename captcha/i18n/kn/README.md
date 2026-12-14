[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ಇಂಗ್ಲಿಷ್](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ಸರಳ ಚೈನೀಸ್](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ನ ಕ್ಯಾಪ್ಚಾ ಮರುಪ್ರಯತ್ನ ಪ್ರಮಾಣಪತ್ರ ವ್ಯುತ್ಪಾದಕ.

ಕರೆಯು ಕ್ಯಾಪ್ಚಾ ಸ್ಥಿತಿಯನ್ನು ಹಿಂತಿರುಗಿಸಿದ ನಂತರ, ಬ್ರೌಸರ್ ಪುಷ್ಟೀಕರಣ ಪ್ರಮಾಣಪತ್ರವನ್ನು `c` ಹೆಡರ್‌ನಲ್ಲಿ ಇಟ್ಟು ಮರುಪ್ರಯತ್ನಿಸುತ್ತದೆ. ವ್ಯುತ್ಪಾದಕವು ಆ ಹೆಡರ್ ಅನ್ನು `CaptchaToken` ಆಗಿ ಡಿಕೋಡ್ ಮಾಡುತ್ತದೆ; RPC ಕೋರ್‌ಗೆ ಈ ವ್ಯವಹಾರ ಕ್ಷೇತ್ರವನ್ನು ತಿಳಿದಿರುವ ಅಗತ್ಯವಿಲ್ಲ.

## ಮುಖ್ಯ ವೈಶಿಷ್ಟ್ಯಗಳು

- `c` ಹೆಡರ್ ಅನ್ನು ಪ್ಯಾಡಿಂಗ್ ಇಲ್ಲದ base64url ಆಗಿ ಡಿಕೋಡ್ ಮಾಡುತ್ತದೆ; ಪ್ಯಾಡಿಂಗ್, ಅಸಂಗತ ಅಕ್ಷರಗಳು ಮತ್ತು ಶೂನ್ಯವಲ್ಲದ ಕೊನೆಯ ಬಿಟ್‌ಗಳನ್ನು ನಿರಾಕರಿಸುತ್ತದೆ.
- ಈ ಹೆಡರ್ ಇಲ್ಲದಿದ್ದರೆ ಖಾಲಿ ಟೋಕನ್ ಅನ್ನು ವ್ಯುತ್ಪಾದಿಸುತ್ತದೆ; ಹೆಡರ್ ಇದ್ದರೂ ಖಾಲಿ ಅಥವಾ ಅಮಾನ್ಯವಾಗಿದ್ದರೆ `State::ArgsInvalid` ಅನ್ನು ಹಿಂತಿರುಗಿಸುತ್ತದೆ—ಈ ಎರಡು ಸಂದರ್ಭಗಳನ್ನು ವಿಭೇದಿಸಬಹುದು.
- ಪ್ರಮಾಣಪತ್ರ ಇಲ್ಲದಿದ್ದರೆ `require` ನಿಂದ `State::Captcha` ಹಿಂತಿರುಗುತ್ತದೆ; ಈ ಸ್ಥಿತಿಯ ದೋಷವನ್ನು `?` ಮೂಲಕ ಯಾವುದೇ ವ್ಯವಹಾರ ಫಲಿತಾಂಶಕ್ಕೆ ಪರಿವರ್ತಿಸಬಹುದು.
- `CAPTCHA_HEADER` ಹೆಡರ್ ಹೆಸರನ್ನು ನೀಡುತ್ತದೆ; ಇದು CORS ನ `allow_header` ಮತ್ತು ಪರೀಕ್ಷೆಗೆ ಅನುಕೂಲಕರವಾಗಿದೆ.

## ಬಳಕೆ

ಕೆಳಗಿನ ಉದಾಹರಣೆಯು `examples/captcha.rs` ಗೆ ಅನುಗುಣವಾಗಿದೆ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ಪ್ರದರ್ಶನ ವಿತರಕ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ವ್ಯವಹಾರ ಕಾರ್ಯ: `?` ಬಳಸಿ ಪ್ರಮಾಣಪತ್ರವನ್ನು ಪಾರದರ್ಶಕವಾಗಿ ಹಸ್ತಾಂತರಿಸುವುದು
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

ರಚಿತ ವಿತರಕವು `Ext<CaptchaToken>` ಮೂಲಕ ಪ್ರಮಾಣಪತ್ರವನ್ನು ವ್ಯವಹಾರ ಕಾರ್ಯಕ್ಕೆ ವಹಿಸುತ್ತದೆ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ಅನ್ನು ಅಳವಡಿಸುವಾಗ, ಮರುಪ್ರಯತ್ನ ಅನುರೋಧದ ಹೆಡರ್ ಅನ್ನು ಅನುಮತಿಸಲು `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ಬಳಸಿ.

## ಇಂಟರ್‌ಫೇಸ್

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ಮತ್ತು `require`; `Extract` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ.
- `CAPTCHA_HEADER`: ಅನುರೋಧ ಹೆಡರ್ ಹೆಸರು.
