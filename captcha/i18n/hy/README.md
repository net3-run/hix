[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Անգլերեն](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Պարզեցված չինարեն](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ի կապտաքարի վերստուգման վերափորձի հավատարմագրի քաղողը։

Կանչից հետո, երբ վերադարձվում է կապտաքարի վիճակը, դիտարկիչը վերստուգման հավատարմագիրը տեղադրում է `c` գլխագրում և կրկին փորձում անել։ Քաղողը այդ գլխագիրը վերծանում է որպես `CaptchaToken`, և RPC-ի միջուկին այս գործարար դաշտը ճանաչելու կարիք չկա։

## Հիմնական առանձնահատկություններ

- Վերծանում է `c` գլխագիրը առանց լրացման base64url ձևաչափով՝ մերժելով լրացումները, ոչ ստանդարտ նիշերը և ոչ զրոյական վերջին բիթերը։
- Եթե այդ գլխագիրը բացակայում է, քաղում է դատարկ նշան։ Եթե գլխագիրը կա, բայց դատարկ կամ անվավեր է, վերադարձնում է `State::ArgsInvalid`․ այս երկու դեպքերը կարելի է տարբերակել։
- Երբ հավատարմագիր չկա, `require`-ը վերադարձնում է `State::Captcha`․ այս վիճակի սխալը կարելի է `?`-ի միջոցով փոխակերպել ցանկացած գործարար արդյունքի։
- `CAPTCHA_HEADER`-ը տալիս է գլխագրի անունը՝ հեշտացնելով CORS-ի `allow_header`-ի և փորձարկման համար օգտագործումը։

## Օգտագործում

Ստորև բերված օրինակը համապատասխանում է `examples/captcha.rs`-ին։

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Տարածման միջնորդի ցուցադրում
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Գործարար ֆունկցիա․ հավատարմագիրը փոխանցում ենք `?`-ի միջոցով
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

Գեներացված տարածման միջնորդը հավատարմագիրը գործարար ֆունկցիային փոխանցում է `Ext<CaptchaToken>` ձևով․

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`-ը կցելիս օգտագործեք `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`՝ վերստուգման խնդրանքի գլխագիրը թույլատրելու համար։

## Միջերես

- `CaptchaToken`․ `from_head`, `none`, `as_ref`, `is_some` և `require`․ իրականացնում է `Extract`։
- `CAPTCHA_HEADER`․ խնդրանքի գլխագրի անունը։
