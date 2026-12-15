[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-இன் கேப்ட்சா மறுசெயல்பாட்டு அங்கீகார அகப்பி.

ஒரு அழைப்பு கேப்ட்சா நிலையைத் திருப்பியளிக்கும்போது, பிரவுசர் `c` தலைப்பில் உள்ள சரிபார்ப்பு அங்கீகாரத்துடன் மறுபரிசீலனை செய்கிறது. அகப்பி அந்தத் தலைப்பை `CaptchaToken` ஆக விளக்குகிறது, எனவே RPC கருவியுந்து இந்த வணிகப் புலத்தைப் பற்றி அறியத் தேவையில்லை.

## முக்கிய அம்சங்கள்

- `c` தலைப்பை பேடிங் இல்லா base64url ஆக விளக்குகிறது; பேடிங், வெளி எழுத்துகள் மற்றும் பூஜ்ஜியமல்லாத இறுதி பிட்களை நிராகரிக்கிறது.
- தலைப்பு இல்லையெனில், அகப்பு none குறியீட்டைத் தருகிறது; தலைப்பு உள்ளது ஆனால் காலியாகவோ அல்லது தவறான வடிவில்லோ, `State::ArgsInvalid` ஐத் திருப்பியளிக்கிறது — இந்த இரண்டு நிலைகளும் வேறுபடுத்தலாம்.
- `require` அங்கீகாரம் இல்லையெனில் `State::Captcha` ஐத் திருப்பியளிக்கிறது; இந்த நிலைப் பிழையை `?` மூலம் எந்த வணிகப் பலனாகவும் மாற்றலாம்.
- `CAPTCHA_HEADER` CORS `allow_header` மற்றும் சோதனைகளில் பயன்படுத்த தலைப்புப் பெயரை வழங்குகிறது.

## பயன்பாடு

கீழ உள்ள எடுத்துக்காட்டுகள் `examples/captcha.rs`-ஐக் குறிக்கின்றன.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// டெமோ டிஸ்பேச்சர்
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// வணிகச் செயல்பாடு: `?` மூலம் அங்கீகாரத்தை கடத்து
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

உருவாக்கப்பட்ட டிஸ்பேச்சர், `Ext<CaptchaToken>` வழியாக அங்கீகாரத் தகவலை வணிகச் செயல்பாட்டிற்கு வழங்குகிறது:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`-ஐ mount செய்யும்போது, retry request header-ஐ அனுமதிக்க `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`-ஐ பயன்படுத்தவும்.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, மற்றும் `require` முறைகள்; `Extract` ஐ implement செய்கிறது.
- `CAPTCHA_HEADER`: request header பெயர்.
