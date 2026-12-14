[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![अङ्ग्रेजी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![सरलीकृत चिनियाँ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) को डिभाइस कुकी मिडलवेयर र `DeviceId` एक्सट्र्याक्टर।

डिभाइसले लगइन नगरेको अवस्थामा पनि एउटा स्थिर यादृच्छिक पहिचान प्राप्त गर्न सक्छ। मिडलवेयरले रुटिङअघि पहिचान विश्लेषण गर्छ, जारी गरिएको मिति नवीकरण अन्तरालभन्दा बढी भए पुनःपठाउँछ र परिणामलाई अनुरोध गुणधर्ममा लेख्छ, जसलाई एक्सट्र्याक्टरले पढ्न सक्छ।

## मुख्य विशेषताहरू

- केवल एउटा `i` कुकी प्रयोग गरिन्छ, जसको मानमा प्याडिङरहित base64url मा एन्कोड गरिएको सोह्र-बाइट पहिचान र त्यसपछि तीन-बाइट जारी गरिएको मिति हुन्छ, कुनै पृथक्कारक रहँदैन। मान सधैँ छब्बीस वर्णको हुन्छ; नवीकरणका बेला पहिचानको उपसर्ग अपरिवर्तित रहन्छ, जसका आधारमा एज प्रोक्सीले एउटा डिभाइसलाई एउटै ब्याकएन्डसँग स्थिर रूपमा जोड्छ।
- पहिचान अनुपस्थित वा अवैध भएमा यसलाई यादृच्छिक बाइटले प्रतिस्थापन गरिन्छ। जारी गरिएको मिति अनुपस्थित वा क्षतिग्रस्त भएमा पहिचान कायम राखिन्छ र केवल पुनःपठन सुरु हुन्छ; अन्त्यभागको क्षतिले पहिचान हराउँदैन।
- कुकीको अवधि चार सय दिन हो र यसमा `HttpOnly`, `Secure`, `Path=/` तथा `Partitioned` समावेश छन्। नवीकरण अन्तरालभित्र पुनःप्रयोग गर्दा प्रतिक्रिया हेडर लेखिँदैन।
- डोमेन नीतिले स्वचालित मुख्य डोमेन, सत्यापित स्थिर डोमेन र केवल होस्टको समर्थन गर्छ।
- `DeviceId` ले `hio_api_core::Extract` कार्यान्वयन गर्छ र `Ctx::attr` मार्फत पहिचान तथा चिह्नहरू पढ्छ; मिडलवेयर माउन्ट नगरिएको अवस्थामा नयाँ पहिचान जन्माउँछ र क्लाइण्टको कुकीलाई विश्वसनीय मान्दैन।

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

जन्माइएको डिस्प्याचरले `Ext<DeviceId>` मार्फत मानलाई व्यावसायिक फलनमा पठाउँछ, र `Ext` ले यसलाई डिरिफरेन्स गरेर एक्सट्र्याक्टरसम्म पुर्‍याउँछ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## इन्टरफेसहरू

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` र `with_tld_level`; `hio_srv::Layer` कार्यान्वयन गर्छ।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` र `fixed`; नाम अवैध भएमा `CookieErr::BadDomain` फिर्ता गर्छ।
- `CookieErr`: नाम वा डोमेन अवैध हुनु, वा स्वचालित मुख्य डोमेनका ट्यागहरूको सङ्ख्या 2 भन्दा कम हुनु।
- `DeviceId`: `bin`, `as_b64`, `is_new` र `is_renew`; `Extract` कार्यान्वयन गर्छ।
- `DEVICE_ID_LEN`: मूल पहिचानको बाइट लम्बाइ।
