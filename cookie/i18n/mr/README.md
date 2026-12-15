[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) साठी डिवाइस कुकी मध्यवर्ती सॉफ्टवेअर आणि `DeviceId` निष्कर्षक.

डिवाइसला लॉगिन न करताही स्थिर यादृच्छिक ओळख मिळते. मध्यवर्ती सॉफ्टवेअर रूटिंगपूर्वी ओळख निश्चित करते, जारीकरण तारीख पुनर्जारीकरण अंतरापेक्षा जास्त झाल्यास ती पुन्हा जारी करते आणि निष्कर्षक वाचण्यासाठी परिणाम विनंती गुणधर्मांमध्ये लिहिते.

## मुख्य वैशिष्ट्ये

- एकच `i` कुकी वापरली जाते, ज्याचे मूल्य 16-बाइट ओळखकर्त्याच्या अनपॅडेड base64url एन्कोडिंगनंतर 3-बाइट जारीकरण तारीख असते, विभाजक नसतो. मूल्य नेहमी 26 वर्णांचे असते; पुनर्जारीकरणादरम्यान ओळखकर्त्याचा प्रत्यंतर बदलत नाही, ज्यामुळे एज प्रॉक्सी डिवाइसला त्याच बॅकएंडशी जोडले ठेवू शकतात.
- अनुपस्थित किंवा अमान्य ओळखकर्त्याची जागी यादृच्छिक बाइट्स ठेवले जातात. अनुपस्थित किंवा खराब जारीकरण तारीख ओळखकर्ता जतन करते आणि फक्त पुनर्जारीकरण सुरू करते; शेवटीची खराबी ओळख गमावत नाही.
- कुकीची 400-दिवसांची वैधता काळ असून `HttpOnly`, `Secure`, `Path=/` आणि `Partitioned` असतात. पुनर्जारीकरण अंतराच्या आत ती प्रतिसाद हेडर न लिहून पुनर्वापर केली जाते.
- डोमेन धोरण स्वयंचलित eTLD+1, सत्यापित स्थिर डोमेन आणि केवळ होस्ट यांना समर्थन देते.
- `DeviceId` हे `hio_api_core::Extract` अंमलबजावणी करते, `Ctx::attr` द्वारे ओळखकर्ता आणि फ्लॅग वाचते; मध्यवर्ती सॉफ्टवेअर लावले नसल्यास नवीन ओळख निर्माण होते आणि क्लायंटने दिलेल्या कुकींवर विश्वास ठेवला जात नाही.

## वापर

खालील उदाहरण `examples/cookie.rs` शी संबंधित आहे.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// प्रदर्शन डिस्पॅचर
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

निर्मित डिस्पॅचर मूल्य `Ext<DeviceId>` च्या माध्यमातून व्यावसायिक फंक्शनकडे पाठवतो; `Ext` डिरेफरन्स करून एक्सट्रॅक्टरपर्यंत पोहोचतो:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, आणि `with_tld_level`; `hio_srv::Layer` लागू करते.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, आणि `fixed`; नाव अवैध असल्यास `CookieErr::BadDomain` परत करते.
- `CookieErr`: नाव किंवा डोमेन अवैध असल्यास, किंवा स्वयंचलित eTLD+1 मध्ये 2 पेक्षा कमी लेबले असल्यास उद्भवते.
- `DeviceId`: `bin`, `as_b64`, `is_new`, आणि `is_renew`; `Extract` लागू करते.
- `DEVICE_ID_LEN`: कच्च्या ओळखकर्त्याची बाइट लांबी.
