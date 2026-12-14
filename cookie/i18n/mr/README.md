[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![इंग्रजी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![सरल चीनी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) चे डिव्हाइस कुकी मिडलवेअर व `DeviceId` एक्सट्रॅक्टर.

लॉगिन न केले तरी डिव्हाइसला स्थिर यादृच्छिक ओळख मिळू शकते. मिडलवेअर राउटिंगपूर्वी ओळख विश्लेषित करते; जारीकरणाची तारीख नूतनीकरण अंतराच्या मुदतीपेक्षा जास्त झाल्यास पुन्हा पाठवतो व निकाल विनंती गुणधर्मांमध्ये लिहितो, ज्यामुळे एक्सट्रॅक्टर वाचू शकतो.

## मुख्य वैशिष्ट्ये

- फक्त एक `i` कुकी वापरतो; तिचे मूल्य सोळा बायटींच्या ओळखीचे पॅडिंग-रहित base64url कोडे, त्यानंतर तीन बायटींची जारीकरण तारीख; कोणताही विभाजक नाही. मूल्य नेहमी सव्वादशी अक्षरांचे असते. नूतनीकरणादरम्यान ओळखीचा पूर्वप्रत्यय बदलत नाही, त्यामुळे एज प्रॉक्सी एकाच डिव्हाइसला त्याच बॅकएंडशी जोडून ठेवते.
- ओळख अनुपस्थित किंवा अवैध असल्यास यादृच्छिक बायटींमध्ये ती बदलली जाते. जारीकरण तारीख अनुपस्थित किंवा खराब असल्यास ओळख जतन होते व फक्त पुनर्पाठन सुरू होते; शेवटचा भाग खराब झाल्यास ओळख हरपत नाही.
- कुकीची वैधता चारशे दिवसांची असून `HttpOnly`, `Secure`, `Path=/` व `Partitioned` या टॅगसह देतात. नूतनीकरण अंतराच्या काळात पुनर्वापर केल्यास प्रतिसाद हेडर लिहिले जात नाही.
- डोमेन धोरणात स्वयंचलित मुख्य डोमेन, तपासलेला स्थिर डोमेन व फक्त होस्ट हे पर्याय उपलब्ध आहेत.
- `DeviceId` हे `hio_api_core::Extract` अमलात आणते आणि `Ctx::attr` द्वारे ओळख व झेंडे वाचते; मिडलवेअर लावलेले नसल्यास नवीन ओळख तयार होते व क्लायंटच्या कुकीला विश्वास ठेवत नाही.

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

तयार केलेला डिस्पॅचर `Ext<DeviceId>` द्वारे मूल्य व्यवहार फंक्शनकडे देतो; `Ext` स्वतःहून एक्सट्रॅक्टरकडे अनरिफरन्स होते:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## इंटरफेस

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` व `with_tld_level`; `hio_srv::Layer` अमलात आणते.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` व `fixed`; नाव अवैध असल्यास `CookieErr::BadDomain` परतते.
- `CookieErr`: नाव किंवा डोमेन अवैध असणे, किंवा स्वयंचलित मुख्य डोमेनमधील लेबलची संख्या २ पेक्षा कमी असणे.
- `DeviceId`: `bin`, `as_b64`, `is_new` व `is_renew`; `Extract` अमलात आणते.
- `DEVICE_ID_LEN`: मूळ ओळखीची बायटींमधील लांबी.
