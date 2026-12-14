[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![इंग्रजी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![सोप्रसिद्ध चिनी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) चा कॅप्चा पुनःप्रयत्न प्रमाणपत्र निष्कर्षक.

कॉलने कॅप्चाची स्थिती परत दिल्यानंतर, ब्राउझर पुनःप्रयत्नासाठी सत्यापन प्रमाणपत्र `c` हेडरमध्ये ठेवतो. निष्कर्षक हा हेडर डिकोड करून `CaptchaToken` मध्ये रूपांतरित करतो; RPC कर्नालला या व्यावसायिक फील्डची ओळख असणे आवश्यक नाही.

## मुख्य वैशिष्ट्ये

- `c` हेडरला पॅडिंगविना base64url पद्धतीने डिकोड करते; पॅडिंग, विषम वर्ण आणि शून्येतर अंतिम बिट्स असलेले डेटा नाकारते.
- हा हेडर उपलब्ध नसल्यास रिक्त टोकन निष्कर्षित होते; हेडर असूनही तो रिक्त किंवा अवैध असल्यास `State::ArgsInvalid` परत होते, त्यामुळे दोन्ही परिस्थितींमध्ये फरक करता येतो.
- प्रमाणपत्र नसल्यास `require` हे `State::Captcha` परत करते; या स्थितीतील त्रुटी `?` वापरून कोणत्याही व्यावसायिक परिणामात रूपांतरित करता येते.
- `CAPTCHA_HEADER` हेडरचे नाव दर्शवतो, ज्यामुळे CORS मधील `allow_header` आणि चाचणीसाठी वापरणे सोपे होते.

## वापर

खालील उदाहरण `examples/captcha.rs` शी संबंधित आहे.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// प्रदर्शन वितरक
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// व्यावसायिक फंक्शन: `?` वापरून प्रमाणपत्र पारदर्शकपणे पाठवा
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

निर्मित वितरक `Ext<CaptchaToken>` वापरून प्रमाणपत्र व्यावसायिक फंक्शनला देतो:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` माउंट करताना, पुनःप्रयत्न विनंतीचा हेडर अनुमती देण्यासाठी `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` वापरा.

## इंटरफेस

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` आणि `require`; `Extract` कार्यान्वित करते.
- `CAPTCHA_HEADER`: विनंती हेडरचे नाव.
