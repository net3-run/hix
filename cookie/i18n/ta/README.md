[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![கோர்ப்பு](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ஆங்கிலம்](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![எளிமைப்படுத்தப்பட்ட சீனம்](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

சாதன குக்கி மிடில்வேர் மற்றும் [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-க்குரிய `DeviceId` எடுப்பான்.

ஒரு சாதனம் உள்நுழையாமலேயே நிலையான சீரற்ற அடையாளத்தைப் பெறுகிறது. மிடில்வேர் வழிசெலுத்தலுக்கு முன் அடையாளத்தைத் தீர்மானித்து, வெளியீட்டு தேதி புதுப்பிப்பு இடைவெளியைத் தாண்டினால் அதை மீண்டும் வழங்கி, எடுப்பான் படிக்க கோரிக்கை பண்புகளில் முடிவை எழுதுகிறது.

## முக்கிய அம்சங்கள்

- ஒரே ஒரு `i` குக்கி பயன்படுத்தப்படுகிறது; அதன் மதிப்பு 16-பைட் அடையாளத்தின் பேட்டிங் இல்லாத base64url குறியாக்கத்தைத் தொடர்ந்து 3-பайт வெளியீட்டு தேதியாகும், விளிம்பு இல்லாமல். மதிப்பு எப்போதும் 26 குறிகள் கொண்டது; அடையாள முன்னொட்டு புதுப்பிப்பின்போது மாறாததால், எஜ் ப்ராக்சிகள் ஒரு சாதனத்தை அதே பின்னங்கேட்வெயிலில் பிணைக்க முடியும்.
- இல்லாத அல்லது சரியற்ற அடையாளம் சீரற்ற பைட்களால் மாற்றப்படும். இல்லாத அல்லது சேதமடைந்த வெளியீட்டு தேதி அடையாளத்தைப் பாதுகாத்து மீப்பொதுப்பிப்பை மட்டுமே தூண்டும்; முடிவில் சேதம் ஏற்பட்டாலும் அடையாளம் இழக்கப்படாது.
- குக்கிக்கு 400-நாள் செல்லுபடியாகும் காலம் உள்ளது; `HttpOnly`, `Secure`, `Path=/`, மற்றும் `Partitioned` ஆகியவற்றுடன். புதுப்பிப்பு இடைவெளிக்குள் பதில் தலைப்புகளை எழுதாமல் மறுபயன்படுத்தப்படுகிறது.
- டொமைன் கொள்கை தானியங்கு eTLD+1, சரிபார்க்கப்பட்ட நிலையான டொமைன், மற்றும் ஹோஸ்ட்-மட்டும் ஆகியவற்றை ஆதரிக்கிறது.
- `DeviceId` ஆனது `hio_api_core::Extract`-ஐ செயல்படுத்துகிறது, `Ctx::attr` மூலம் அடையாளம் மற்றும் குறிப்புகளைப் படிக்கிறது; மிடில்வேர் நிறுவப்படாதபோது புதிய அடையாளம் உருவாக்கப்படுகிறது மற்றும் வாடிக்கையாளர் வழங்கிய குக்கிகள் நம்பகமானவையாகக் கருதப்படாது.

## பயன்பாடு

பின்வரும் எடுத்துக்காட்டு `examples/cookie.rs`-க்கு பொருந்துகிறது.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// எடுத்துக்காட்டு டிஸ்பேச்சர்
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

உருவாக்கப்பட்ட டிஸ்பேச்சர், `Ext<DeviceId>` வழியாக மதிப்பை வணிகச் செயல்பாட்டிற்கு வழங்குகிறது; `Ext` என்பது எக்ஸ்ட்ராக்டருக்கு டீரெஃபரன்ஸ் செய்கிறது:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, மற்றும் `with_tld_level`; `hio_srv::Layer`-ஐ செயல்படுத்துகிறது.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, மற்றும் `fixed`; பெயர் செல்லுபடியாகாதபோது `CookieErr::BadDomain`-ஐ திருப்பி வழங்குகிறது.
- `CookieErr`: பெயர் அல்லது டொமைன் செல்லுபடியாகாதபோது, அல்லது தானியங்கி eTLD+1-க்கு 2-க்கும் குறைவான லேபிள்கள் இருக்கும்போது எழும் தவறு.
- `DeviceId`: `bin`, `as_b64`, `is_new`, மற்றும் `is_renew`; `Extract`-ஐ செயல்படுத்துகிறது.
- `DEVICE_ID_LEN`: அசல் அடையாளக்குறியின் பைட் நீளம்.
