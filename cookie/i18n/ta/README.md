[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ஆங்கிலம்](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![எளிய சீனம்](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-இன் சாதன Cookie மிடில்வேரும் `DeviceId` பிரித்தெடுப்பாளரும்.

உள்நுழையாத சாதனங்களுக்குக்கூட ஒரு நிலையான சீரற்ற அடையாளத்தைப் பெற முடியும். மிடில்வேர் வழிசெலுத்தலுக்கு முன் அடையாளத்தைப் பகுப்பாய்வு செய்து, வெளியீட்டுத் தேதி மறுபுதுப்பிப்பு இடைவெளியைக் கடந்திருந்தால் அதை மீண்டும் அனுப்புகிறது; மேலும், பிரித்தெடுப்பாளர் படிப்பதற்காக அதன் முடிவைக் கோரிக்கைப் பண்புகளில் எழுதுகிறது.

## முக்கிய அம்சங்கள்

- `i` Cookie ஒன்றையே மட்டுமே பயன்படுத்துகிறது; அதன் மதிப்பு பதினாறு பைட்டுகள் கொண்ட அடையாளத்தை நிரப்பலின்றி base64url-ல் குறியாக்கப்பட்டு, பின்னர் பிரிப்பான்கள் இல்லாமல் மூன்று பைட்டுகள் கொண்ட வெளியீட்டுத் தேதி இணைக்கப்படுகிறது. மதிப்பு நிலையாக இருபத்தாறு குறியீடுகளைக் கொண்டிருக்கும்; மறுபுதுப்பிப்பின்போது அடையாள முன்னொட்டு மாறாமல் இருப்பதால், விளிம்புப் பிராக்சிகள் ஒரு சாதனத்தை அதே பின்னங்களில் நிலைநிறுத்த முடியும்.
- அடையாளம் இல்லையெனில் அல்லது செல்லுபடியில்லையெனில் அதற்குப் பதிலாக சீரற்ற பைட்டுகள் பயன்படுத்தப்படும். வெளியீட்டுத் தேதி இல்லையெனில் அல்லது சேதமடைந்திருந்தால் அடையாளம் பாதுகாக்கப்பட்டு, மீண்டும் அனுப்பும் செயல் மட்டுமே தூண்டப்படும்; இறுதிப்பகுதி சேதமடைந்தாலும் அடையாளம் இழக்கப்படாது.
- Cookie-யின் செல்லுபட்டு காலம் நானூறு நாட்கள்; அது `HttpOnly`, `Secure`, `Path=/` மற்றும் `Partitioned` பண்புகளைக் கொண்டுள்ளது. மறுபுதுப்பிப்பு இடைவெளிக்குள் அதே Cookie மீண்டும் பயன்படுத்தப்படும்போது பதில் தலைப்புகளில் எழுதப்படாது.
- டொமைன் கொள்கை தானியங்கி முதன்மை டொமைன், சரிபார்க்கப்பட்ட நிலையான டொமைன் மற்றும் வெறும் இயந்திரப்பெயர் ஆகியவற்றை ஆதரிக்கிறது.
- `DeviceId` பின்வருவதைச் செயல்படுத்துகிறது: `hio_api_core::Extract`; `Ctx::attr` மூலம் அடையாளத்தையும் குறிப்புகளையும் படிக்கிறது; மிடில்வேர் பொருத்தப்படாதிருந்தால் புதிய அடையாளம் உருவாக்கப்பட்டு, வாடிக்கையாளர் Cookie-க்கு நம்பிக்கை அளிக்கப்படாது.

## பயன்பாடு

கீழ்க்காணும் எடுத்துக்காட்டு `examples/cookie.rs`-ஐப் பிரதிநிதித்துவப்படுத்துகிறது.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// விநியோகிப்பாளர் காட்சிப்படுத்தல்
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

உருவாக்கப்பட்ட விநியோகிப்பாளர் `Ext<DeviceId>` மூலம் மதிப்பை வணிகச் செயல்பாட்டிற்கு வழங்குகிறது; `Ext` பிரித்தெடுப்பாளருக்குப் பின்னோக்கிப் பிரித்தெடுக்கப்படும்:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## இடைமுகங்கள்

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` மற்றும் `with_tld_level`; `hio_srv::Layer`-ஐச் செயல்படுத்துகிறது.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` மற்றும் `fixed`; பெயர் செல்லுபடியில்லையெனில் `CookieErr::BadDomain` திருப்பி வழங்கப்படும்.
- `CookieErr`: பெயர் அல்லது டொமைன் செல்லுபடியில்லை; அல்லது தானியங்கி முதன்மை டொமைனின் டொமைன் குறிப்புகளின் எண்ணிக்கை 2-க்கும் குறைவு.
- `DeviceId`: `bin`, `as_b64`, `is_new` மற்றும் `is_renew`; `Extract`-ஐச் செயல்படுத்துகிறது.
- `DEVICE_ID_LEN`: மூல அடையாளத்தின் பைட்டு நீளம்.
