[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![अंग्रेज़ी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![सरलीकृत चीनी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) का डिवाइस कुकी मिडलवेयर तथा `DeviceId` एक्सट्रैक्टर।

डिवाइस लॉगिन किए बिना भी एक स्थिर यादृच्छिक पहचान प्राप्त कर सकता है। मिडलवेयर रूटिंग से पहले पहचान को पार्स करता है; जब जारी तिथि नवीनीकरण अंतराल से आगे निकल जाए तो कुकी पुनः भेजी जाती है। परिणाम को अनुरोध विशेषताओं में लिखा जाता है, जिसे एक्सट्रैक्टर पढ़ लेता है।

## मुख्य विशेषताएँ

- केवल एक `i` कुकी का उपयोग होता है; इसका मान सोलह-बाइट पहचानकर्ता का बिना पैडिंग वाला base64url-कोडित रूप है, जिसके बाद बिना किसी विभाजक के तीन-बाइट जारी करने की तिथि आती है। मान हमेशा छब्बीस वर्णों का होता है। नवीनीकरण पर पहचानकर्ता का उपसर्ग अपरिवर्तित रहता है, जिससे एज प्रॉक्सी एक डिवाइस को उसी बैकएंड से जोड़े रखती है।
- यदि पहचानकर्ता अनुपस्थित या अमान्य हो तो उसे यादृच्छिक बाइट्स से बदल दिया जाता है। यदि जारी करने की तिथि अनुपस्थित या क्षतिग्रस्त हो तो पहचानकर्ता बनाए रखा जाता है और केवल पुनःप्रेषण शुरू होता है; अंतिम भाग की क्षति से पहचान नहीं खोती।
- कुकी की वैधता अवधि चार सौ दिन है; इसमें `HttpOnly`, `Secure`, `Path=/` तथा `Partitioned` शामिल हैं। नवीनीकरण अंतराल के भीतर पुनःउपयोग होने पर प्रतिक्रिया हेडर में नहीं लिखा जाता।
- डोमेन नीति स्वचालित मुख्य डोमेन, सत्यापित स्थिर डोमेन तथा केवल-होस्ट मोड का समर्थन करती है।
- `DeviceId` `hio_api_core::Extract` को लागू करता है और `Ctx::attr` के माध्यम से पहचानकर्ता तथा फ़्लैग पढ़ता है; मिडलवेयर माउंट न होने पर नई पहचान बनाई जाती है और क्लाइंट कुकी पर भरोसा नहीं किया जाता।

## उपयोग

निम्नलिखित उदाहरण `examples/cookie.rs` से मेल करता है।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// प्रदर्शन वितरक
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

उत्पन्न वितरक `Ext<DeviceId>` के माध्यम से मान को व्यवसाय फ़ंक्शन को सौंपता है; `Ext` एक्सट्रैक्टर तक डीरेफ़रेंस होता है:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## इंटरफ़ेस

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` तथा `with_tld_level`; `hio_srv::Layer` को लागू करता है।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` तथा `fixed`; अमान्य नाम होने पर `CookieErr::BadDomain` लौटाता है।
- `CookieErr`: नाम या डोमेन अमान्य, या स्वचालित मुख्य डोमेन में लेबलों की संख्या 2 से कम।
- `DeviceId`: `bin`, `as_b64`, `is_new` तथा `is_renew`; `Extract` को लागू करता है।
- `DEVICE_ID_LEN`: मूल पहचानकर्ता की बाइट लंबाई।
