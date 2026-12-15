[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) साठी CAPTCHA पुनःप्रयास क्रेडेंशियल एक्सट्रॅक्टर.

कॉलने CAPTCHA स्थिती परत केल्यानंतर, ब्राउझर `c` हेडरमधील पडताळणी क्रेडेंशियलसह पुनःप्रयास करते. एक्सट्रॅक्टर त्या हेडरला `CaptchaToken` मध्ये डिकोड करते, त्यामुळे RPC कर्नेलला या व्यावसायिक क्षेत्राची जाणीव असण्याची आवश्यकता नसते.

## मुख्य वैशिष्ट्ये

- `c` हेडरला अनपॅडेड base64url म्हणून डिकोड करते; पॅडिंग, विदेशी अक्षरे आणि शून्येतर ट्रेलिंग बिट्स नाकारते.
- हेडर अनुपस्थित असल्यास एक्सट्रॅक्शनमधून none मार्कर मिळतो; हेडर उपस्थित असूनही रिक्त किंवा चुकीच्या स्वरूपात असल्यास ते `State::ArgsInvalid` परत करते — या दोन्ही प्रकरणांमध्ये फरक करता येतो.
- क्रेडेंशियल नसल्यास `require` हे `State::Captcha` परत करते; ही स्थिती-त्रुटी `?` वापरून कोणत्याही व्यावसायिक परिणामात रूपांतरित केली जाऊ शकते.
- `CAPTCHA_HEADER` CORS `allow_header` आणि चाचण्यांमध्ये वापरण्यासाठी हेडरचे नाव प्रदान करते.

## वापर

खालील उदाहरणे `examples/captcha.rs` शी संबंधित आहेत.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// डेमो डिस्पॅचर
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// व्यावसायिक फंक्शन: `?` वापरून क्रेडेंशियल पुढे पाठवा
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

निर्मित डिस्पॅचर `Ext<CaptchaToken>` वापरून क्रेडेंशियल व्यावसायिक फंक्शनला सोपवतो:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` माउंट करताना, पुनर्प्रयत्न विनंती हेडरला परवानगी देण्यासाठी `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` वापरा.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, आणि `require`; `Extract` लागू करते.
- `CAPTCHA_HEADER`: विनंती हेडरचे नाव.
