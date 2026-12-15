[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![अंग्रेजी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![सरलीकृत चिनियाँ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) का लागि डिभाइस कुकी मिडलवेयर र `DeviceId` एक्सट्र्याक्टर।

डिभाइसले लग इन नगरी पनि स्थिर यादृच्छिक पहिचान प्राप्त गर्छ। मिडलवेयरले राउटिङ अघि पहिचान समाधान गर्छ, जारी मिति नवीकरण अन्तराल नाघेमा पुनः जारी गर्छ, र एक्सट्र्याक्टरले पढ्न सक्न परिणामलाई अनुरोध विशेषताहरूमा लेख्छ।

## मुख्य विशेषताहरू

- एकल `i` कुकी प्रयोग गरिन्छ, जसको मान 16-बाइट पहिचानकर्ताको अनप्याडेड base64url एन्कोडिङ र त्यसपछि 3-बाइट जारी मिति हुन्छ, कुनै विभाजक बिना। मान सधैँ 26 वर्णको हुन्छ; नवीकरणमा पहिचानकर्ताको उपसर्ग अपरिवर्तित रहन्छ, जसले एज प्रोक्सीहरूलाई डिभाइसलाई उही ब्याकएन्डमा पिन गर्न अनुमति दिन्छ।
- नभएको वा अमान्य पहिचानकर्तालाई यादृच्छिक बाइटहरूद्वारा प्रतिस्थापित गरिन्छ। नभएको वा बिग्रिएको जारी मितिले पहिचानकर्तालाई सुरक्षित राख्छ र केवल पुनःजारी गराउँछ; अन्त्यमा भएको बिगारले पहिचान हराउँदैन।
- कुकीको 400 दिनको वैधता अवधि `HttpOnly`, `Secure`, `Path=/`, र `Partitioned` सहित छ। नवीकरण अन्तरालभित्र यसलाई प्रतिक्रिया हेडर लेख्न नपर्ने गरी पुनः प्रयोग गरिन्छ।
- डोमेन नीतिले स्वचालित eTLD+1, सत्यापित स्थिर डोमेन, र होस्ट-मात्र समर्थन गर्छ।
- `DeviceId` ले `hio_api_core::Extract` कार्यान्वयन गर्छ र `Ctx::attr` मार्फत पहिचानकर्ता र फ्ल्यागहरू पढ्छ; मिडलवेयर माउन्ट नगरिएमा नयाँ पहिचान उत्पन्न गरिन्छ र क्लाइन्टद्वारा उपलब्ध गराइएका कुकीहरूलाई विश्वसनीय मानिँदैन।

## प्रयोग

निम्न उदाहरण `examples/cookie.rs` सँग मेल खान्छ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// डेमो डिस्प्याचर
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

जनिएको डिस्प्याचरले मानलाई `Ext<DeviceId>` मार्फत व्यावसायिक फलनमा पठाउँछ; `Ext` ले एक्सट्र्याक्टरमा डिरेफरेन्स गर्छ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, र `with_tld_level`; `hio_srv::Layer` कार्यान्वयन गर्छ।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, र `fixed`; नाम अमान्य हुँदा `CookieErr::BadDomain` फर्काउँछ।
- `CookieErr`: नाम वा डोमेन अमान्य हुँदा, वा स्वचालित eTLD+1 मा २ भन्दा कम लेबल हुँदा उठाइन्छ।
- `DeviceId`: `bin`, `as_b64`, `is_new`, र `is_renew`; `Extract` कार्यान्वयन गर्छ।
- `DEVICE_ID_LEN`: कच्चा पहिचानकर्ताको बाइट लम्बाइ।
