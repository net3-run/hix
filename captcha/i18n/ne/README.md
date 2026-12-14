[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![अंग्रेजी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![सरलीकृत चिनियाँ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) को क्याप्चा पुनःप्रयास प्रमाणपत्र निष्कर्षक।

कललले क्याप्चा अवस्था फिर्ता गरेपछि, ब्राउजरले पुनःप्रयासका लागि प्रमाणपत्र `c` हेडरमा राख्छ। निष्कर्षकले त्यो हेडरलाई डिकोड गरेर `CaptchaToken` मा परिणत गर्छ; RPC कर्नेलले यस व्यावसायिक फिल्डलाई चिन्नु पर्दैन।

## मुख्य विशेषताहरू

- `c` हेडरलाई प्याडिङविहीन base64url अनुसार डिकोड गर्छ; प्याडिङ, असामान्य वर्ण र शून्येतर अन्तिम बिटहरूलाई अस्वीकार गर्छ।
- यो हेडर नभएमा खाली टोकन निष्कर्षण गर्छ; हेडर मौज्दात भए पनि खाली वा अवैध भएमा `State::ArgsInvalid` फिर्ता गर्छ, यी दुवै अवस्थालाई छुट्याउन सकिन्छ।
- प्रमाणपत्र नभएमा `require` ले `State::Captcha` फिर्ता गर्छ; यस अवस्थाको त्रुटिलाई `?` मार्फत कुनै पनि व्यावसायिक परिणाममा रूपान्तरण गर्न सकिन्छ।
- `CAPTCHA_HEADER` ले हेडरको नाम उपलब्ध गराउँछ, जसले CORS को `allow_header` र परीक्षणका लागि सहज बनाउँछ।

## प्रयोग

निम्न उदाहरण `examples/captcha.rs` सँग मेल खान्छ।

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

// व्यावसायिक फलन: `?` प्रयोग गरेर प्रमाणपत्र पारगमन गर्नुहोस्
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

जनित वितरकले `Ext<CaptchaToken>` मार्फत प्रमाणपत्र व्यावसायिक फलनमा हस्तान्तरण गर्छ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` माउन्ट गर्दा `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` प्रयोग गरेर पुनःप्रयास अनुरोध हेडर अनुमति दिनुहोस्।

## अन्तरफलक

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` र `require`; `Extract` लाई कार्यान्वयन गर्छ।
- `CAPTCHA_HEADER`: अनुरोध हेडरको नाम।
