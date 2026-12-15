[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![लाइसेंस](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![अंग्रेज़ी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![सरलीकृत चीनी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) के लिए डिवाइस कुकी मिडलवेयर और `DeviceId` एक्सट्रैक्टर।

एक डिवाइस लॉगिन किए बिना भी एक स्थिर यादृच्छिक पहचान प्राप्त करता है। मिडलवेयर रूटिंग से पहले पहचान का पता लगाता है, जब जारी करने की तिथि नवीनीकरण अंतराल से अधिक हो जाती है तो इसे पुनः जारी करता है, और परिणाम को अनुरोध विशेषताओं में लिखता है ताकि एक्सट्रैक्टर उसे पढ़ सके।

## मुख्य विशेषताएँ

- एक ही `i` कुकी का उपयोग किया जाता है, जिसका मान 16-बाइट पहचानकर्ता के बिना पैडिंग वाले base64url एन्कोडिंग के बाद 3-बाइट जारी करने की तिथि होता है, बिना किसी विभाजक के। मान हमेशा 26 वर्णों का होता है; नवीनीकरण पर पहचानकर्ता उपसर्ग अपरिवर्तित रहता है, जिससे एज प्रॉक्सी किसी डिवाइस को उसी बैकएंड से जोड़ सकते हैं।
- कोई लुप्त या अमान्य पहचानकर्ता यादृच्छिक बाइट्स से प्रतिस्थापित किया जाता है। कोई लुप्त या खराब जारी करने की तिथि पहचानकर्ता को संरक्षित रखती है और केवल पुनः जारी करने को प्रेरित करती है; अंत में खराबी से पहचान नहीं खोती है।
- कुकी की 400 दिनों की वैधता अवधि होती है जिसमें `HttpOnly`, `Secure`, `Path=/`, और `Partitioned` शामिल हैं। नवीनीकरण अंतराल के भीतर इसे पुनः उपयोग किया जाता है और कोई प्रतिक्रिया हेडर नहीं लिखा जाता है।
- डोमेन नीति स्वचालित eTLD+1, सत्यापित निश्चित डोमेन, और होस्ट-ओनली का समर्थन करती है।
- `DeviceId` `hio_api_core::Extract` को लागू करता है, `Ctx::attr` के माध्यम से पहचानकर्ता और फ्लैग पढ़ता है; जब मिडलवेयर माउंट नहीं किया गया है तो एक नई पहचान उत्पन्न की जाती है और क्लाइंट द्वारा प्रदान की गई कुकीज़ पर भरोसा नहीं किया जाता है।

## उपयोग

निम्नलिखित उदाहरण `examples/cookie.rs` के अनुरूप है।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// डेमो डिस्पैचर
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

जनरेट किया गया डिस्पैचर मान को `Ext<DeviceId>` के माध्यम से बिजनेस फ़ंक्शन को पास करता है; `Ext` एक्सट्रैक्टर को डीरेफ़रेंस करता है:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, और `with_tld_level`; `hio_srv::Layer` को लागू करता है।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, और `fixed`; जब नाम अमान्य हो तो `CookieErr::BadDomain` लौटाता है।
- `CookieErr`: तब उठाया जाता है जब नाम या डोमेन अमान्य हो, या स्वचालित eTLD+1 में 2 से कम लेबल हों।
- `DeviceId`: `bin`, `as_b64`, `is_new`, और `is_renew`; `Extract` को लागू करता है।
- `DEVICE_ID_LEN`: कच्चे पहचानकर्ता की बाइट लंबाई।
