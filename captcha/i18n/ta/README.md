[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ஆங்கிலம்](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![எளிய சீனம்](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-இன் கேப்சா மறுமுயற்சி நம்பிக்கைத்தகுதி பிரித்தெடுப்பி.

அழைப்பு கேப்சா நிலையைத் திருப்பியளித்த பிறகு, உலாவி சரிபார்ப்பு நம்பிக்கைத்தகுதியை `c` தலையில் வைத்து மறுமுயற்சி செய்கிறது. பிரித்தெடுப்பி அந்தத் தலையை `CaptchaToken` ஆகப் பிரிக்கிறது; RPC உட்கரு இந்த வணிகப் புலத்தை அறிந்திருக்க வேண்டியதில்லை.

## முக்கிய அம்சங்கள்

- `c` தலையை நிரப்பல் இல்லாத base64url முறையில் பிரிக்கிறது; நிரப்பல்கள், வேறுபட்ட எழுத்துகள் மற்றும் பூஜ்ஜியமல்லாத இறுதிப் பிட்களை நிராகரிக்கிறது.
- இந்தத் தலை இல்லையெனில் வெற்றுக் குறியீட்டைப் பிரித்தெடுக்கிறது; தலை இருந்தாலும் வெற்றாகவோ செல்லுபடியாகாததாகவோ இருந்தால் `State::ArgsInvalid`-ஐத் திருப்பியளிக்கிறது. இந்த இரண்டு நிலைகளையும் வேறுபடுத்த முடியும்.
- நம்பிக்கைத்தகுதி இல்லையெனில் `require` `State::Captcha`-ஐத் திருப்பியளிக்கிறது; இந்த நிலைப்பிழையை `?` மூலம் எந்த வணிக முடிவாகவும் மாற்றலாம்.
- `CAPTCHA_HEADER` தலைப்பெயரை வழங்குகிறது; இது CORS-இன் `allow_header` மற்றும் சோதனைகளுக்கு எளிதாக அமைகிறது.

## பயன்பாடு

கீழுள்ள எடுத்துக்காட்டு `examples/captcha.rs`-ஐப் பிரதிநிதித்துவப்படுத்துகிறது.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// விநியோகிப்பி விளக்கக்காட்சி
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// வணிகச் செயல்பாடு: `?` மூலம் நம்பிக்கைத்தகுதியைத் திருப்பி வழங்குதல்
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

உருவாக்கப்பட்ட விநியோகிப்பி `Ext<CaptchaToken>` மூலம் நம்பிக்கைத்தகுதியை வணிகச் செயல்பாட்டிற்கு வழங்குகிறது:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`-ஐ இணைக்கும்போது, மறுமுயற்சி கோரிக்கைத் தலையை அனுமதிக்க `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`-ஐப் பயன்படுத்தவும்.

## இடைமுகம்

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` மற்றும் `require`; `Extract`-ஐச் செயல்படுத்துகிறது.
- `CAPTCHA_HEADER`: கோரிக்கைத் தலைப்பெயர்.
