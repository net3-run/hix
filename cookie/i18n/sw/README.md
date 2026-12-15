[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Kiingereza](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Kichina cha Rahisisha](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware ya kuki ya kifaa na kichukuzi cha `DeviceId` kwa ajili ya [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Kifaa hupata utambulisho thabiti wa nasibu hata bila kuingia. Middleware huuainisha utambulisho kabla ya kurusha, hutoa tena wakati tarehe ya utoaji inapozidi kipindi cha kuboresha, na kuandika matokeo katika sifa za ombi ili kichukuzi kiweze kuzisoma.

## Sifa za Msingi

- Kuki moja ya `i` hutumiwa, ikiwa na thamani ya ukodishaji wa base64url usio na vipengele vya kutulia wa utambulisho wa byte 16 ikishwa na tarehe ya utoaji ya byte 3, bila alama ya kugawanya. Thamani daima huwa na herufi 26; kiambishi cha utambulisho hubaki bila kubadilika wakati wa kuboresha, na kuruhusu proxy za ukingo kufungashia kifaa kwenye backend ileile.
- Utambulisho usiopatikana au usio halali hubadilishwa na byte za nasibu. Tarehe ya utoaji isiyopatikana au iliyoharibika huhifadhi utambulisho na kuanzisha utoaji tena tu; haribifu kwenye mwisho haipotezi utambulisho.
- Kuki ina kipindi cha uhalali cha siku 400 pamoja na `HttpOnly`, `Secure`, `Path=/`, na `Partitioned`. Ndani ya kipindi cha kuboresha, hutumiwa tena bila kuandika vichwa vya majibu.
- Sera ya domeni inasaidia eTLD+1 ya kiotomatiki, domeni thabiti iliyothibitishwa, na hosti pekee.
- `DeviceId` inatekeleza `hio_api_core::Extract`, ikisoma utambulisho na bendera kupitia `Ctx::attr`; wakati middleware haijaunganishwa, utambulisho mpya huzalishwa na kuki zilizotolewa na mteja hazitajaminiki.

## Matumizi

Mfano ufuatao unaendana na `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Mwasilishaji wa majaribio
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

Dispatcher iliyozalishwa huipitisha thamani kwa kazi ya biashara kupitia `Ext<DeviceId>`; `Ext` inatafsiriwa kuwa kiweka chakunua:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, na `with_tld_level`; inatekeleza `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, na `fixed`; hurudisha `CookieErr::BadDomain` jina halipo sahihi.
- `CookieErr`: hutokezwa jina au kikoa halipokuwa sahihi, au eTLD+1 ya kiotomatiki haina lebo mbili.
- `DeviceId`: `bin`, `as_b64`, `is_new`, na `is_renew`; inatekeleza `Extract`.
- `DEVICE_ID_LEN`: urefu wa baiti wa utambulisho asilia.
