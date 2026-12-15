[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Սարքի քուքի միջնաբյուրեակը և `DeviceId` արտաբերիչը՝ նախատեսված [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ի համար։

Սարքը ստանում է կայուն պատահական նույնականացում՝ նույնիսկ առանց մուտքի։ Միջնաբյուրեակը ռոուտինգից առաջ ձևավորում է նույնականացումը, վերաթողարկում է այն, երբ թողարկման ամսաթիվը գերազանցում է վերանորոգման ընդամիժը, և գրում է արդյունքը հայտապետման հատկանիշներ՝ արտաբերչի կարդալու համար։

## Հիմնական հատկանիշներ

- Օգտագործվում է մեկ `i` քուքի, որի արժեքը 16-բայտանոց նույնացուցչի առանց զանգվածի base64url կոդավորումն է՝ հետևելով 3-բայտանոց թողարկման ամսաթվին, առանց բաժանիչի։ Արժեքը միշտ 26 նիշ է կազմում, թարմացման դեպքում նույնացուցիչի նախարոպեսը անփոփոխ է մնում, ինչը թույլ է տալիս եզրային պրոքսիներին սարքը կապել նույն backend-ին։
- Բացակա կամ անվավեր նույնացուցիչը փոխարինվում է պատահական բայտերով։ Բացակա կամ վնասված թողարկման ամսաթիվը պահպանում է նույնացուցիչը և միայն արտադրում է վերանորոգում, վերջում վնասվումը նույնականացումը չի կորցնում։
- Քուքի գործունեության ժամանակաշրջանը 400 օր է՝ `HttpOnly`, `Secure`, `Path=/` և `Partitioned` պարամետրերով։ Վերանորոգման ընդամիժի սահմաններում այն զուտնագործվում է՝ առանց պատասխանի վերնագրեր գրելու։
- Դոմեյնի քաղաքականությունը աջակցում է ավտոմատ eTLD+1, վավերացված ֆիքսված դոմեյն և host-only ռեժիմ։
- `DeviceId`-ը ֆունկցիոնալացնում է `hio_api_core::Extract`-ը, կարդալով նույնացուցիչը և դրոշակները `Ctx::attr`-ի միջոցով, իսկ միջնաբյուրեակի բացակայության դեպքում նոր նույնականացում է գեներացվում, և կլայենտի հաշմարված քուքիները չեն համարվում վստահելի։

## Օգտագործում

Հետևյալ օրինակը համապատասխանում է `examples/cookie.rs`-ին։

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ցուցադրական դիսպաչեր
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

Ստեղծված դիսպաչերը արժեքը փոխանցում է բիզնես ֆունկցիային `Ext<DeviceId>`-ի միջոցով․ `Ext`-ը դեռևս փոխակերպվում է էքստրակտորին:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`-ը՝ `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` և `with_tld_level`․ իրականացնում է `hio_srv::Layer`-ը։
- `CookieDomain`-ը՝ `AUTO_TLD`, `HOST_ONLY` և `fixed`․ վերադարձնում է `CookieErr::BadDomain`-ը, երբ անունը անվավեր է։
- `CookieErr`-ը՝ երբ անունը կամ տիրույթը անվավեր են, կամ ինքնաբերական eTLD+1-ը ունի 2-ից պակաս պիտակներ։
- `DeviceId`-ը՝ `bin`, `as_b64`, `is_new` և `is_renew`․ իրականացնում է `Extract`-ը։
- `DEVICE_ID_LEN`-ը՝ կոնկրետ նույնականացուցիչի բայթային երկարությունը։
