[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![અંગ્રેજી](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![સરળીકૃત ચીની](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) માટેનું ડિવાઇસ Cookie મિડલવેર અને `DeviceId` એક્સ્ટ્રેક્ટર.

ડિવાઇસ લૉગિન વગર પણ એક સ્થિર યાદૃચ્છિક ઓળખ મેળવી શકે છે. મિડલવેર રૂટિંગ પહેલાં ઓળખનું વિશ્લેષણ કરે છે, જારી તારીખ નવીકરણ અંતરાલથી વધુ જૂની હોય તો ફરી મોકલે છે, અને પરિણામ અનુરોધના ગુણધર્મોમાં લખે છે જે એક્સ્ટ્રેક્ટર વાંચે.

## મુખ્ય લક્ષણો

- માત્ર એક `i` Cookieનો ઉપયોગ થાય છે; મૂલ્ય સોળ બાઇટ ઓળખનું પેડિંગ વગરનું base64url એન્કોડિંગ છે, તે પછી ત્રણ બાઇટ જારી તારીખ, કોઈ વિભાજક વગર. મૂલ્ય હંમેશાં છવી અક્ષરોનું હોય છે; નવીકરણ વખતે ઓળખનું ઉપસર્ગ અપરિવર્તિત રહે છે, જેના આધારે એજ પ્રોક્સી એક ડિવાઇસને એ જ બૅકએન્ડ સાથે જોડી રાખે છે.
- ઓળખ ગુમ અથવા અમાન્ય હોય તો યાદૃચ્છિક બાઇટથી બદલવામાં આવે છે. જારી તારીખ ગુમ અથવા નુકસાનગ્રસ્ત હોય તો ઓળખ જાળવી રાખવામાં આવે છે અને માત્ર ફરી મોકલવાની કાર્યવાહી શરૂ થાય છે; અંતિમ ભાગનું નુકસાનથી ઓળખ ગુમ થતી નથી.
- Cookieની મુદત ચારસો દિવસ છે, તેમાં `HttpOnly`, `Secure`, `Path=/` તથા `Partitioned` ફ્લેગ છે. નવીકરણ અંતરાલ દરમિયાન પુનઃઉપયોગથી પ્રતિભાવ હેડર લખાતું નથી.
- ડોમેન નીતિ સ્વચાલિત મુખ્ય ડોમેન, ચકાસણી કરેલો સ્થિર ડોમેન અને માત્ર હોસ્ટને ટેકો આપે છે.
- `DeviceId` એ `hio_api_core::Extract` અમલ કરે છે અને `Ctx::attr` દ્વારા ઓળખ તથા ફ્લેગ વાંચે છે; મિડલવેર માઉન્ટ ન થયું હોય તો નવી ઓળખ બનાવે છે અને ક્લાયન્ટના Cookie પર વિશ્વાસ કરતું નથી.

## ઉપયોગ

નીચેનું ઉદાહરણ `examples/cookie.rs` સાથે સંબંધિત છે.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ડિસ્ટ્રિબ્યુટરનું પ્રદર્શન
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

બનાવેલ ડિસ્ટ્રિબ્યુટર `Ext<DeviceId>` દ્વારા મૂલ્ય વ્યવસાયિક ફંક્શનને સોંપે છે, `Ext` એક્સ્ટ્રેક્ટર સુધી ડિ-રેફરન્સ થાય છે:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ઇન્ટરફેસ

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` અને `with_tld_level`; `hio_srv::Layer` અમલ કરે છે.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` અને `fixed`; નામ અમાન્ય હોય તો `CookieErr::BadDomain` પાછું આપે છે.
- `CookieErr`: નામ અથવા ડોમેન અમાન્ય હોય, અથવા સ્વચાલિત મુખ્ય ડોમેનમાં ટૅગની સંખ્યા 2 થી ઓછી હોય.
- `DeviceId`: `bin`, `as_b64`, `is_new` અને `is_renew`; `Extract` અમલ કરે છે.
- `DEVICE_ID_LEN`: મૂળ ઓળખની બાઇટ લંબાઈ.
