[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) માટેનો ડિવાઇસ કૂકી મિડલવેર અને `DeviceId` એક્સ્ટ્રેક્ટર.

લૉગિન કર્યા વિના પણ ડિવાઇસ સ્થિર યાદૃચ્છિક ઓળખ મેળવે છે. મિડલવેર રૂટિંગ પહેલાં ઓળખનું સમાધાન કરે છે, જારી તારીખ નવીકરણ અંતરાલથી વધી જાય ત્યારે તેની પુનઃજારી કરે છે અને પરિણામને એક્સ્ટ્રેક્ટર માટે અનુરોધ ગુણધર્મોમાં લખે છે.

## મુખ્ય સુવિધાઓ

- માત્ર એક `i` કૂકીનો ઉપયોગ થાય છે, જેનું મૂલ્ય 16-બાઇટ ઓળખકર્તા અને 3-બાઇટ જારી તારીખના બિન-પેડેડ base64url એન્કોડિંગનું હોય છે, કોઈ વિભાજક વિના. મૂલ્ય હંમેશાં 26 અક્ષરોનું હોય છે; નવીકરણ વખતે ઓળખકર્તાનો પૂર્વાભાગ અપરિવર્તિત રહે છે, જેથી એજ પ્રોક્સી ડિવાઇસને સમાન બેકએન્ડ પર પિન કરી શકે.
- ગુમાવેલું અથવા અમાન્ય ઓળખકર્તા યાદૃચ્છિક બાઇટ્સથી બદલાવામાં આવે છે. ગુમાવેલી અથવા વિકૃત જારી તારીખ ઓળખકર્તાને સંતત રાખે છે અને માત્ર પુનઃજારીને પ્રેરિત કરે છે; છેડે થયેલી વિકૃતિ ઓળખ ગુમાવતી નથી.
- કૂકીની માન્યતા 400 દિવસની હોય છે અને તેમાં `HttpOnly`, `Secure`, `Path=/`, અને `Partitioned` સામેલ છે. નવીકરણ અંતરાલની અંદર તે પુનઃઉપયોગમાં લેવામાં આવે છે અને પ્રતિભાવ હેડર લખવામાં આવતા નથી.
- ડોમેન નીતિ સ્વચાલિત eTLD+1, સત્યાપિત સ્થિર ડોમેન અને હોસ્ટ-ઓનલીને સમર્થન આપે છે.
- `DeviceId` `hio_api_core::Extract` લાગુ કરે છે અને `Ctx::attr` દ્વારા ઓળખકર્તા અને ફ્લેગ્સ વાંચે છે; મિડલવેર માઉન્ટ કરેલું ન હોય ત્યારે નવી ઓળખ ઉત્પન્ન થાય છે અને ક્લાઇન્ટ-દ્વારા-પૂરા-પાડેલ કૂકી પર વિશ્વાસ કરવામાં આવતો નથી.

## ઉપયોગ

નીચેનું ઉદાહરણ `examples/cookie.rs` સાથે સંબંધિત છે.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ડેમો ડિસ્પેચર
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

જનિત ડિસ્પેચર મૂલ્યને વ્યવસાયિક ફંક્શનમાં `Ext<DeviceId>` દ્વારા પહોંચાડે છે; `Ext` એક્સ્ટ્રેક્ટર તરીકે ડિરેફરન્સ કરે છે:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, અને `with_tld_level`; `hio_srv::Layer` લાગુ કરે છે.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, અને `fixed`; નામ અમાન્ય હોય ત્યારે `CookieErr::BadDomain` પાછા કરે છે.
- `CookieErr`: નામ અથવા ડોમેન અમાન્ય હોય ત્યારે, અથવા સ્વયંચાલિત eTLD+1માં 2થી ઓછા લેબલ હોય ત્યારે ઉત્પન્ન થાય છે.
- `DeviceId`: `bin`, `as_b64`, `is_new`, અને `is_renew`; `Extract` લાગુ કરે છે.
- `DEVICE_ID_LEN`: મૂળ ઓળખની બાઇટ લંબાઈ.
