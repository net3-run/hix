[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![અંગ્રેજી](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![સરળ ચીની](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) માટેનો કેપ્ચા પુનઃપ્રયાસ પ્રમાણપત્ર નિષ્કર્ષક.

કેપ્ચા સ્થિતિ પાછી મળ્યા પછી, બ્રાઉઝર પુષ્ટિ પ્રમાણપત્ર `c` હેડરમાં મૂકીને પુનઃપ્રયાસ કરે છે. નિષ્કર્ષક આ હેડરને `CaptchaToken` તરીકે ડિકોડ કરે છે; RPC કર્નેલને આ વ્યવસાયિક ફિલ્ડને ઓળખવાની જરૂર નથી.

## મુખ્ય લક્ષણો

- `c` હેડરને વિના-પેડિંગ base64url તરીકે ડિકોડ કરે છે; પેડિંગ, અસંગત અક્ષરો અને શૂન્યેતર અંતિમ બિટ્સને નકારે છે.
- આ હેડર ગેરહાજર હોય તો ખાલી ટોકન નિષ્કર્ષિત થાય છે; હેડર હાજર હોય છતાં ખાલી અથવા અમાન્ય હોય તો `State::ArgsInvalid` પાછું આપવામાં આવે છે, જેથી બંને સ્થિતિઓ અલગ જુઓ શકાય.
- પ્રમાણપત્ર ન હોય ત્યારે `require` એ `State::Captcha` પાછું આપે છે; આ ત્રુટિ-સ્થિતિને `?` દ્વારા કોઈપણ વ્યવસાયિક પરિણામમાં રૂપાંતરિત કરી શકાય.
- `CAPTCHA_HEADER` હેડરનું નામ આપે છે, જે CORS માટેના `allow_header` અને પરીક્ષણોને સુવિધાजनક બનાવે છે.

## ઉપયોગ

નીચેનું ઉદાહરણ `examples/captcha.rs` સાથે સંબંધિત છે.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ડિસ્ટ્રિબ્યુટરનું પ્રદર્શન
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// વ્યવસાયિક ફંક્શન: `?` વડે પ્રમાણપત્રને પારગમ્ય રીતે પાસ કરો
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

બનાવેલ ડિસ્ટ્રિબ્યુટર `Ext<CaptchaToken>` દ્વારા પ્રમાણપત્ર વ્યવસાયિક ફંક્શનને સોંપે છે:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` માઉન્ટ કરતી વખતે પુનઃપ્રયાસ અનુરોધના હેડરને મંજૂરી આપવા માટે `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` નો ઉપયોગ કરો.

## ઇન્ટરફેસ

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` અને `require`; `Extract` અમલમાં મૂકે છે.
- `CAPTCHA_HEADER`: અનુરોધ હેડરનું નામ.
