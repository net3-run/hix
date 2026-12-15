[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![լիցենզիա](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Անգլերեն](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Պարզեցված չինարեն](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

CAPTCHA-ի կրկնակի փորձի հավաստանքի արտաքաշիչը [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)-ի համար։

Երբ կանչը վերադարձնում է CAPTCHA-ի վիճակ, դիտարկիչը կրկին ջրը փորձում է՝ օգտագործելով `c` գլխի հաստատման հավաստանքը։ Արտաքաշիչը դեկոդում է այդ գլուխը՝ վերածելով `CaptchaToken`-ի, ինչպես այդ ժամանակ RPC-ի միջուկին չի պետք իմանալ այս գործնական դաշտի մասին։

## Հիմնական հնարավորություններ

- Դեկոդում է `c` գլուխը որպես առանց լրացման base64url՝ մերժելով լրացումը, օտար նիշերը և ոչ զրոյական հետևողական բիտերը։
- Երբ գլուխը բացակայում է, արտաքաշումը տալիս է none նշանակիչ․ երբ գլուխը առկա է, բայց դատարկ կամ սխալ ձևավորված, վերադարձնում է `State::ArgsInvalid` — երկու դեպքերը տարբերելի են։
- `require`-ը վերադարձնում է `State::Captcha`, երբ հավաստանք բացակայում է. այս վիճակային սխալը կարելի է ձևափոխել ցանկացած գործնական արդյունքի՝ `?`-ի միջոցով։
- `CAPTCHA_HEADER`-ը տրամադրում է գլխու անունը՝ CORS-ի `allow_header`-ում և թեստերում օգտագործելու համար։

## Օգտագործում

Ստորև բերված օրինակները համապատասխանում են `examples/captcha.rs`-ին։

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ցուցադրական դիսպեչեր
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Գործնական գործառույթ՝ փոխանցել հավաստանքը `?`-ի միջոցով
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

Գեներացված դիսպեչերը հավաստանքը փոխանցում է գործնական գործառույթին՝ `Ext<CaptchaToken>`-ի միջոցով․

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Երբ տեղադրում եք `hio_srv_mw::Cors`-ը, օգտագործեք `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`՝ վերնորոգման հարցման գլխագիրը թույլատրելու համար։

## API

- `CaptchaToken`՝ `from_head`, `none`, `as_ref`, `is_some` և `require`; իրականացնում է `Extract`։
- `CAPTCHA_HEADER`՝ հարցման գլխագրի անունը։
