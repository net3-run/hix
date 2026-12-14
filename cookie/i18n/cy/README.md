[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Tsieinëeg syml](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Rhyngfodder Cwci dyfeisiau a thynnydd `DeviceId` o [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Gall dyfais gael hunaniaeth hapus sefydlog heb lawesynnu. Mae'r rhyngfodder yn dadansoddi'r hunaniaeth cyn lwythwdd, yn ailanfon os yw'r dyddiad cyhoeddi wedi mynd y tu hwnt i'r cyfnod adnewyddu, ac yn ysgrifennu'r canlyniad i nodweddion y gofyniad er mwyn i'r tynnydd ei darllen.

## Nodweddion craidd

- Mae'n defnyddio un `i` Cwci yn unig, gyda gwerth a yw'n godiad base64url heb lenwi o nodiant chwech deg saith bait, wedi'i ddilyn gan dri bait o'r dyddiad cyhoeddi, heb wahanydd. Mae'r gwerth bob amser yn chwech nod ar hugain o hyd; mae rhagflaen nodiant yn aros yr un fath wrth adnewyddu, gan alluogi procsïau ymyl i gysylltu dyfais gyda'r un cefndrol.
- Os yw'r nodiant ar goll neu'n anghyfreithlon, caiff ei ddisodli gan feintiau hapus. Os yw'r dyddiad cyhoeddi ar goll neu'n difrodedig, cadwir y nodiant ac ni chaiff ond ailanfon ei ysgogi; ni chaiff yr hunaniaeth ei cholli oherwydd difrod y gwanod.
- Mae'r Cwci yn ddilys am bedwar cant o ddiwrnodau, gyda `HttpOnly`, `Secure`, `Path=/` a `Partitioned`. Os caiff ei aildefnyddio o fewn y cyfnod adnewyddu, ni chaiff ei ysgrifennu i ben ymateb.
- Mae strategaeth parth yn cefnogi parth prif awtomatig, parth sefydlog wedi'i wirio, a pharth host-yn-unig.
- Mae `DeviceId` yn gweithredu `hio_api_core::Extract` ac yn darllen y nodiant a'r nodweddion drwy `Ctx::attr`; os nad yw'r rhyngfodder wedi'i osod, mae'n cynhyrchu hunaniaeth newydd ac nid yw'n ymddiried ym Mhwysau Cwci'r cleient.

## Defnydd

Mae'r enghraifft isod yn cyfateb i `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dosbarthwr arddangosol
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

Mae'r dosbarthwr a gynhyrchir yn rhoi'r gwerth i'r ffwythiant gweithrediadol fel `Ext<DeviceId>`, ac mae `Ext` yn dadfeilio i'r tynnydd:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Rhyngwynebau

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` a `with_tld_level`; yn gweithredu `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` a `fixed`; os yw'r enw yn anghyfreithlon, mae'n dychwelyd `CookieErr::BadDomain`.
- `CookieErr`: enw neu barth anghyfreithlon, neu lai na dau o labeli yn y parth prif awtomatig.
- `DeviceId`: `bin`, `as_b64`, `is_new` a `is_renew`; yn gweithredu `Extract`.
- `DEVICE_ID_LEN`: hyd y nodiant gwreiddiol mewn beintiau.
