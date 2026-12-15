[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

क्याप्चा पुनःप्रयास क्रेडेन्सियल एक्सट्रेक्टर [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) का लागि।

कलले क्याप्चा स्थिति फर्काएपछि, ब्राउजरले `c` हेडरमा प्रमाणीकरण क्रेडेन्सियल सहित पुनःप्रयास गर्छ। एक्सट्रेक्टरले त्यस हेडरलाई `CaptchaToken` मा डिकोड गर्छ, त्यसैले RPC कर्नेललाई यस व्यावसायिक क्षेत्रको जानकारी आवश्यक पर्दैन।

## मुख्य विशेषताहरू

- `c` हेडरलाई अनप्याडेड base64url का रूपमा डिकोड गर्छ, प्याडिङ, विदेशी अक्षरहरू, र शून्य नभएका ट्रेलिङ बिटहरू अस्वीकार गर्छ।
- हेडर अनुपस्थित हुँदा एक्सट्रेक्सनले none मार्कर दिन्छ; हेडर उपस्थित तर खाली वा गलत संरचना भएको हुँदा `State::ArgsInvalid` फर्काउँछ — यी दुई अवस्था छुट्याउन सकिन्छ।
- `require` ले क्रेडेन्सियल अनुपस्थित हुँदा `State::Captcha` फर्काउँछ; यस स्थिति त्रुटिलाई `?` मार्फत कुनै पनि व्यावसायिक परिणाममा रूपान्तरण गर्न सकिन्छ।
- `CAPTCHA_HEADER` ले CORS `allow_header` र परीक्षणहरूमा प्रयोग गर्न हेडर नाम प्रदान गर्छ।

## प्रयोग

नीचेका उदाहरणहरू `examples/captcha.rs` सँग मेल खान्छन्।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// डेमो डिस्प्याचर
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// व्यावसायिक फलन: `?` मार्फत क्रेडेन्सियल पार गर्नुहोस्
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

जनित डिस्प्याचरले `Ext<CaptchaToken>` मार्फत क्रेडेन्सियललाई व्यावसायिक फलनमा हस्तान्तरण गर्छ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` माउन्ट गर्दा, रिट्राइ अनुरोध हेडरको अनुमति दिन `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` प्रयोग गर्नुहोस्।

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, र `require`; `Extract` कार्यान्वयन गर्दछ।
- `CAPTCHA_HEADER`: अनुरोध हेडरको नाम।
