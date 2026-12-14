[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Kiingereza](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Kichina Kisasa](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Kati ya cookie ya kifaa na kivunzi cha `DeviceId` cha [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Kifaa kinaweza kupata utambulisho thabiti wa nasibu hata bila kuingia. Kati huchanganua utambulisho kabla ya kurudia, ikirudia upya siku ya utoaji ikiwa imepitia kipindi cha kuwekeza upya, na kuandika matokeo katika sifa za ombi ili kivunzi viweze kuvisoma.

## Sifa kuu

- Hutumia Cookie ya `i` moja tu; thamani yake ni msimbaji wa base64url usio na ujazo wa kujaza wa utambulisho wa baiti kumi na sita, ikifuatiwa na baiti tatu za siku ya utoaji, bila alama za kugawanya. Thamani hiyo ni ya wahusika ishirini na sita kama zuri; kiambishi cha utambulisho hubaki kama zuri wakati wa kuwekeza upya, hivyo kati ya ukingoni inaweza kuunganisha kifaa kimoja na backend ileile.
- Ukiwepo au utambulisho halisi, unabadilishwa kwa baiti za nasibu. Siku ya utoaji usiowepo au iliyoharibika haitoshi utambulisho, haina kumwaga tu upya; uharibifu wa mwisho haupotezi utambulisho.
- Cookie ina uhalali wa siku mia nne, ikiwa na `HttpOnly`, `Secure`, `Path=/` na `Partitioned`. Ndani ya kipindi cha kuwekeza upya, hutumiwa tena bila kuandika kichwa cha jibu.
- Sera ya jina la kikoa inahusu kikoa kuu cha kiotomatiki, jina la kikoa linalotajwa baada ya ukaguzi na hali ya host pekee.
- `DeviceId` hutekeleza `hio_api_core::Extract`, kusoma utambulisho na alama kupitia `Ctx::attr`; ikiwa kati haijawiunganishwa, huzalisha utambulisho mpya, na haikwamini Cookie za mteja.

## Matumizi

Mfano ufuatao unalingana na `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Mfano wa distributor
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

Distributor iliyozalishwa hupitisha thamani kwa kazi ya biashara kwa kutumia `Ext<DeviceId>`; `Ext` huiunganisha moja kwa moja na kivunzi:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Kijenge

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` na `with_tld_level`; hutekeleza `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` na `fixed`; ikiwa jina halilii kanuni, hurudisha `CookieErr::BadDomain`.
- `CookieErr`: jina au jina la kikoa halilii kanuni, au idadi ya viambishi vya kikoa kuu cha kiotomatiki ni chini ya 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` na `is_renew`; hutekeleza `Extract`.
- `DEVICE_ID_LEN`: urefu wa baiti wa utambulisho wa asili.
