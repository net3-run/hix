[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![सरल चीनी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) का कैप्चा रिट्राई क्रेडेंशियल एक्सट्रैक्टर।

कॉल के बाद कैप्चा स्टेटस वापस आने पर, ब्राउज़र वेरिफिकेशन क्रेडेंशियल को `c` हेडर में रखकर पुनः प्रयास करता है। एक्सट्रैक्टर इस हेडर को डिकोड करके `CaptchaToken` में बदलता है; RPC कर्नल को इस बिज़नेस फ़ील्ड को पहचानने की ज़रूरत नहीं होती।

## मुख्य विशेषताएँ

- `c` हेडर को बिना पैडिंग वाले base64url के अनुसार डिकोड करता है; पैडिंग, विषम कैरेक्टर और ग़ैर-शून्य अंतिम बिट्स को अस्वीकार करता है।
- यदि यह हेडर अनुपस्थित हो तो खाली मार्कर निकालता है; हेडर मौजूद हो पर खाली या अमान्य हो तो `State::ArgsInvalid` लौटाता है, दोनों स्थितियाँ पहचानी जा सकती हैं।
- क्रेडेंशियल न होने पर `require` `State::Captcha` लौटाता है; इस स्टेटस एरर को `?` के ज़रिए किसी भी बिज़नेस रिज़ल्ट में बदला जा सकता है।
- `CAPTCHA_HEADER` हेडर का नाम प्रदान करता है, जिससे CORS के `allow_header` और टेस्टिंग में उपयोग करने में आसानी होती है।

## उपयोग

नीचे दिए गए उदाहरण `examples/captcha.rs` के अनुरूप हैं।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// डिस्पैचर का प्रदर्शन
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// बिज़नेस फ़ंक्शन: `?` के ज़रिए क्रेडेंशियल पार करना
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

निर्मित डिस्पैचर `Ext<CaptchaToken>` के ज़रिए क्रेडेंशियल को बिज़नेस फ़ंक्शन को सौंपता है:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` को माउंट करते समय, रिट्राई रिक्वेस्ट हेडर को अनुमति देने के लिए `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` का प्रयोग करें।

## इंटरफ़ेस

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` और `require`; `Extract` को लागू करता है।
- `CAPTCHA_HEADER`: रिक्वेस्ट हेडर का नाम।
