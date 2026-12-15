[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Mediadur cwc dyfais a'r tynnydd `DeviceId` ar gyfer [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Mae dyfais yn cael hunaniaeth hapus sefydlog hyd yn oed heb fewngofnodi. Mae'r mediadur yn datrys yr hunaniaeth cyn lwybro, yn ei hailgyhoeddi pan fydd y dyddiad cyhoeddi'n rhagor ar y cyfnod adnewyddu, ac yn ysgrifennu'r canlyniad i nodweddion y gofyniad er mwyn i'r tynnydd ei ddarllen.

## Prif Nodweddion

- Defnyddir un cwc `i`, gyda gwerth yn gynrychioliad base64url heb badio o nodiadur 16 bait wedi'i ddilyn gan ddyddiad cyhoeddi 3 bait, heb wahanydd. Mae'r gwerth bob amser yn 26 o gymeriadau; mae rhagflaen y nodiadur yn aros heb newid wrth adnewyddu, gan alluogi procsïau ymyl i binio dyfais i'r un cefnffyn.
- Os bydd nodiadur ar goll neu'n annilys, caiff ei ddisodli gan bytiau ar hap. Os bydd y dyddiad cyhoeddi ar goll neu wedi'i ddifrodi, cadwir y nodiadur a chynigir ailgyhoeddi dim ond; ni fydd difrod ar y gwaned yn colli'r hunaniaeth.
- Mae gan y cwc gyfnod dilysrwydd o 400 diwrnod gyda `HttpOnly`, `Secure`, `Path=/`, a `Partitioned`. O fewn y cyfnod adnewyddu, caiff ei hailddefnyddio heb ysgrifennu pennodau ymateb.
- Mae polisi'r parth yn cefnogi eTLD+1 awtomatig, parth sefydlog wedi'i wirio, a host-yn-unig.
- Mae `DeviceId` yn gweithredu `hio_api_core::Extract`, gan ddarllen y nodiadur a'r banerion trwy `Ctx::attr`; pan nad yw'r mediadur wedi'i osod, caiff hunaniaeth newydd ei chynhyrchu ac nid yw cwciau a ddarperir gan y cleient yn cael eu ymddiried.

## Defnydd

Mae'r enghraifft ganlynol yn cyfateb i `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dargyfluddyn arddangos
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

Yr ymgodyddwr a gynhyrchwyd yn trosglwyddo'r gwerth i'r ffwythiant busnes trwy `Ext<DeviceId>`; mae `Ext` yn dadgyfeirio at y casglwr:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, a `with_tld_level`; yn gweithredu `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, a `fixed`; yn dychwelyd `CookieErr::BadDomain` pan fo'r enw yn anghywir.
- `CookieErr`: yn cael ei godi pan fo'r enw neu'r parth yn anghywir, neu pan fo'r eTLD+1 awtomatig yn cynnwys llai na 2 label.
- `DeviceId`: `bin`, `as_b64`, `is_new`, a `is_renew`; yn gweithredu `Extract`.
- `DEVICE_ID_LEN`: hyd byta'r adnabyddwr crai.
