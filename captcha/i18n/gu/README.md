[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

કેપ્ચા રિટ્રાઈ ક્રેડેન્શિયલ એક્સ્ટ્રેક્ટર, [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) માટે.

કોઈ કોલ કેપ્ચા સ્ટેટસ પરત કરે તે પછી, બ્રાઉઝર `c` હેડરમાં વેરિફિકેશન ક્રેડેન્શિયલ સાથે ફરી પ્રયત્ન કરે છે. એક્સ્ટ્રેક્ટર તે હેડરનું `CaptchaToken` માં ડિકોડ કરે છે, જેથી RPC કરનલને આ બિઝનેસ ફીલ્ડ વિશે જાણવાની જરૂર નથી.

## મૂળભૂત ફીચર્સ

- `c` હેડરનું અનપેડેડ base64url તરીકે ડિકોડ કરે છે; પેડિંગ, પરપ્રાત્મિક અક્ષરો અને નોન-ઝીરો ટ્રેઇલિંગ બિટ્સને અસ્વીકાર કરે છે.
- જ્યારે હેડર ઉપસ્થિત ન હોય ત્યારે એક્સ્ટ્રેક્શનમાં નોન માર્કર મળે છે; જ્યારે હેડર હોય પરંતુ ખાલી કે અયોગ્ય (malformed) હોય ત્યારે `State::ArgsInvalid` પરત કરે છે — આ બંને કિસ્સાઓ વચ્ચે ફરક પાડી શકાય છે.
- ક્રેડેન્શિયલ ઉપસ્થિત ન હોય ત્યારે `require` `State::Captcha` પરત કરે છે; આ સ્ટેટસ એરરને `?` દ્વારા કોઈપણ બિઝનેસ પરિણામમાં રૂપાંતરિત કરી શકાય છે.
- `CAPTCHA_HEADER` CORS `allow_header` અને ટેસ્ટ્સમાં વાપરવા માટે હેડરનું નામ પૂરું પાડે છે.

## ઉપયોગ

નીચેના ઉદાહરણો `examples/captcha.rs` સાથે સુસંગત છે.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ડેમો ડિસ્પેચર
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// બિઝનેસ ફંક્શન: `?` દ્વારા ક્રેડેન્શિયલ પસાર કરો
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  ઓક(ટોકન.રિક્વાયર()?.ટુ_વેક())
}

એફએન મેઇન() -> હિયો::આઇઓરિઝલ્ટ<>() {
  લેટ આરટી = રનટાઇમ::ન્યૂ()?;
  આરટી.બ્લોક_ઓન(એસિંક {
    લેટ એપ = રાઉટર::ન્યૂ().પુટ("/ર્પીસી", આરપીસીસર્વિસ::ન્યૂ(એપીઆઇ));
    સર્વર::ઓન(કરન્ટ_નેટ_કોર(), "127.0.0.1:8080")?
      .સર્વ(એપ)
      .અવેઇટ
  })
}
```

જનરેટેડ ડિસ્પેચર ક્રેડેન્શિયલને બિઝનેસ ફંક્શનને `Ext<CaptchaToken>` દ્વારા પૂરુકરે છે:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` માઉન્ટ કરતી વખતે, ફરી પ્રયાસના અનુરોધ હેડરને અનુમતિ આપવા માટે `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` નો ઉપયોગ કરો.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, અને `require`; `Extract` અમલમાં મૂકે છે.
- `CAPTCHA_HEADER`: અનુરોધ હેડરનું નામ.
