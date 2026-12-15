[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ಗೆ ಕ್ಯಾಪ್ಚಾ ರೀಟ್ರೈಲ್ ಕ್ರೆಡೆಂಷಿಯಲ್ ಎಕ್ಸ್‌ಟ್ರಾಕ್ಟರ್.

ಒಂದು ಕಾಲ್ ಕ್ಯಾಪ್ಚಾ ಸ್ಥಿತಿಯನ್ನು ಹಿಂತಿರಿಸಿದಾಗ, ಬ್ರೌಸರ್ `c` ಹೆಡರ್‌ನಲ್ಲಿರುವ ಪರಿಶೀಲನೆ ಕ್ರೆಡೆಂಷಿಯಲ್‌ನೊಂದಿಗೆ ಪುನಃ ಪ್ರಯತ್ನಿಸುತ್ತದೆ. ಎಕ್ಸ್‌ಟ್ರಾಕ್ಟರ್ ಆ ಹೆಡರ್‌ನನ್ನು `CaptchaToken` ಆಗಿ ಡಿಕೋಡ್ ಮಾಡುತ್ತದೆ, ಆದ್ದರಿಂದ RPC ಕರ್ನಲ್‌ಗೆ ಈ ವ್ಯವಹಾರ ಕ್ಷೇತ್ರದ ಬಗ್ಗೆ ಯಾವುದೇ ಜಾಣತೆ ಬೇಕಿಲ್ಲ.

## ಮೂಲ ವೈಶಿಷ್ಟ್ಯಗಳು

- `c` ಹೆಡರ್‌ನನ್ನು ಪ್ಯಾಡಿಂಗ್‌ವಿಹೀನ base64url ಆಗಿ ಡಿಕೋಡ್ ಮಾಡುತ್ತದೆ; ಪ್ಯಾಡಿಂಗ್, ಬೇರೆ ಅಕ್ಷರಗಳು, ಮತ್ತು ಶೂನ್ಯ-ಅಲ್ಲದ ಬೀದ್ಯಗಳನ್ನು ನಿರಾಕರಿಸುತ್ತದೆ.
- ಹೆಡರ್ ಇಲ್ಲದಾಗ, ಎಕ್ಸ್‌ಟ್ರಾಕ್ಷನ್‌ನಿಂದ none ಅಳನಿಷ್ಕುತ್ಸಿ ಸಿಗುತ್ತದೆ; ಹೆಡರ್ ಇದ್ದರೂ ಖಾಲಿ ಅಥವಾ ತಪ್ಪು ರಚನೆಯಾಗಿದ್ದರೆ, ಅದು `State::ArgsInvalid` ಅನ್ನು ಹಿಂತಿರುಗಿಸುತ್ತದೆ — ಈ ಎರಡು ಸಂದರ್ಭಗಳು ಪ್ರತ್ಯೇಕಿಸಬಹುದಾದವು.
- `require` ಯಾವುದೇ ಕ್ರೆಡೆಂಷಿಯಲ್ ಇಲ್ಲದಾಗ `State::Captcha` ಅನ್ನು ಹಿಂತಿರುಗಿಸುತ್ತದೆ; ಈ ಸ್ಥಿತಿ ದೋಷವನ್ನು `?` ಮೂಲಕ ಯಾವುದೇ ವ್ಯವಹಾರ ಫಲಿತಾಂಶಕ್ಕೆ ಪರಿವರ್ತಿಸಬಹುದು.
- `CAPTCHA_HEADER` CORS `allow_header` ಮತ್ತು ಪರೀಕ್ಷೆಗಳಲ್ಲಿ ಬಳಸಲು ಹೆಡರ್ ಹೆಸರನ್ನು ಒದಗಿಸುತ್ತದೆ.

## ಬಳಕೆ

ಕೆಳಗಿನ ಉದಾಹರಣೆಗಳು `examples/captcha.rs` ಗೆ ಅನುರೂಪವಾಗಿವೆ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ಪ್ರದರ್ಶನ ಡಿಸ್ಪೇಚರ್
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ವ್ಯವಹಾರ ಫಂಕ್ಷನ್: ಕ್ರೆಡೆಂಷಿಯಲ್‌ನನ್ನು `?` ಮೂಲಕ ಪಾದ್ವರ್ತಿಸಿ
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

ಉತ್ಪಾದಿತ ಡಿಸ್ಪೇಚರ್ ಕ್ರೆಡೆಂಷಿಯಲ್‌ನನ್ನು `Ext<CaptchaToken>` ಮೂಲಕ ವ್ಯವಹಾರ ಫಂಕ್ಷನ್‌ಗೆ ಹಸ್ತಾಂತರಿಸುತ್ತದೆ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ಅನ್ನು ಮೌಂಟ್ ಮಾಡುವಾಗ, ಪುನರ್ಯತ್ನ ಅನುರೋಧ ಹೆಡರ್ ಅನ್ನು ಅನುಮತಿಸಲು `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ಅನ್ನು ಬಳಸಿ.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, ಮತ್ತು `require`; `Extract` ಅನ್ನು ಅನುಷ್ಠಾನಗೊಳಿಸುತ್ತದೆ.
- `CAPTCHA_HEADER`: ಅನುರೋಧ ಹೆಡರ್ ಹೆಸರು.
