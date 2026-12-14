[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Անգլերեն](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Պարզեցված չինարեն](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)՝ սարքերի Cookie միջնորդավորիչն ու `DeviceId` քաղողը։

Սարքը, նույնիսկ առանց մուտք գործելու, կարող է ստանալ կայուն պատահական նույնականացուցիչ։ Միջնորդավորիչը մինչև ուղղորդումը վերծանում է նույնականացուցիչը. եթե թողարկման օրը գերազանցում է թարմացման միջակայքը, կրկին է հղում, իսկ արդյունքը գրում է հարցման հատկություններին, որպեսզի քաղողը կարողանա կարդալ այն։

## Հիմնական առանձնահատկություններ

- Օգտագործվում է միայն մեկ `i` Cookie. Արժեքը տասնվեց բայթանոց նույնականացուցիչի՝ առանց լրացման base64url կոդավորումն է, որին հաջորդում է թողարկման եռաբայթ օրը՝ առանց բաժանարարի։ Արժեքը մշտապես ունի քսանվեց նիշ. թարմացման ժամանակ նույնականացուցիչի նախածանցը չի փոխվում, և եզրային պրոքսին դրա հիման վրա մեկ սարք կապում է նույն հետնաբաժնին։
- Եթե նույնականացուցիչը բացակայում է կամ անվավեր է, այն փոխարինվում է պատահական բայթերով։ Եթե թողարկման օրը բացակայում կամ վնասված է, նույնականացուցիչը պահպանվում է, և միայն իրականացվում է կրկնակի հղում. հատվածի վերջի վնասվածքը նույնականացուցիչը չի կորցնում։
- Cookie-ի գործողության ժամկետը 400 օր է, այն ունի `HttpOnly`, `Secure`, `Path=/` և `Partitioned` հատկանիշներ։ Թարմացման միջակայքի ընթացքում կրկնակի օգտագործման դեպքում արձագանքի գլխավորումները չեն գրվում։
- Դոմենի քաղաքականությունն աջակցում է ինքնաբերական հիմնական դոմենին, ստուգված հաստատուն դոմենին և միայն հոստի ռեժիմին։
- `DeviceId`-ն իրականացնում է `hio_api_core::Extract`-ը և `Ctx::attr`-ի միջոցով կարդում նույնականացուցիչն ու նշանները։ Եթե միջնորդավորիչը չի միացված, ստեղծվում է նոր նույնականացուցիչ, իսկ հաճախորդի Cookie-ին չի վստահվում։

## Օգտագործում

Ստորև բերված օրինակը համապատասխանում է `examples/cookie.rs`-ին։

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ցուցադրական դիսպեչեր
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

Գեներացված դիսպեչերը `Ext<DeviceId>`-ի միջոցով արժեքը փոխանցում է բիզնես ֆունկցիային, իսկ `Ext`-ը այն ապառեֆերենսավորում է քաղողին.

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Ինտերֆեյս

- `CookieI`՝ `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` և `with_tld_level`։ Իրականացնում է `hio_srv::Layer`-ը։
- `CookieDomain`՝ `AUTO_TLD`, `HOST_ONLY` և `fixed`։ Եթե անվանումը անվավեր է, վերադարձվում է `CookieErr::BadDomain`։
- `CookieErr`՝ անվանումը կամ դոմենը անվավեր են, կամ ինքնաբերական հիմնական դոմենի պիտակների թիվը 2-ից քիչ է։
- `DeviceId`՝ `bin`, `as_b64`, `is_new` և `is_renew`։ Իրականացնում է `Extract`-ը։
- `DEVICE_ID_LEN`՝ սկզբնական նույնականացուցիչի բայթային երկարությունը։
