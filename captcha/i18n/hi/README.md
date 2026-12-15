[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

कैप्चा पुनः प्रयास क्रेडेंशियल एक्सट्रैक्टर [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) के लिए।

जब भी कोई कॉल कैप्चा स्टेटस लौटाता है, ब्राउज़र `c` हेडर में सत्यापन क्रेडेंशियल के साथ पुनः प्रयास करता है। एक्सट्रैक्टर उस हेडर को `CaptchaToken` में डिकोड करता है, ताकि RPC कर्नेल को इस व्यावसायिक फील्ड के बारे में किसी भी स्तर पर पता न हो।

## मुख्य सुविधाएँ

- `c` हेडर को अनपैड्ड base64url के रूप में डिकोड करता है, पैडिंग, विदेशी अक्षरों और शून्य-नहीं अंतिम बिट्स को अस्वीकार करता है।
- जब हेडर अनुपस्थित हो, तो एक्सट्रैक्शन नन मार्कर देता है; जब हेडर उपस्थित हो पर खाली या विकृत हो, तो `State::ArgsInvalid` लौटाता है — दोनों स्थितियाँ अलग-अलग पहचान योग्य हैं।
- `require` जब कोई क्रेडेंशियल उपस्थित नहीं होता तब `State::Captcha` लौटाता है; इस स्थिति-त्रुटि को `?` के माध्यम से किसी भी व्यावसायिक परिणाम में परिवर्तित किया जा सकता है।
- `CAPTCHA_HEADER` CORS `allow_header` और टेस्टों में उपयोग हेतु हेडर का नाम प्रदान करता है।

## उपयोग

नीचे दिए गए उदाहरण `examples/captcha.rs` से संबंधित हैं।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// डेमो डिस्पैचर
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// व्यावसायिक फंक्शन: `?` के माध्यम से क्रेडेंशियल को आगे बढ़ाएँ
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

जनरेट किया गया डिस्पैचर क्रेडेंशियल को `Ext<CaptchaToken>` के माध्यम से व्यावसायिक फंक्शन तक पहुँचाता है:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` माउंट करते समय, रीट्राई रिकवेस्ट हेडर को अनुमति देने के लिए `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` का उपयोग करें।

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, और `require`; `Extract` ट्रेट लागू करता है।
- `CAPTCHA_HEADER`: रिकवेस्ट हेडर का नाम।
