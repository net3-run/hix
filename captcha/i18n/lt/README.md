[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglų kalba](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Paprastoji kinų kalba](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Patikrinimo kodo bandymų iš naujo kredencialų ištraukiklis [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Kvietimui grąžinus patikrinimo kodo būseną, naršyklė patikros kredencialus įdeda į `c` antraštę ir bando iš naujo. Ištraukiklis dekoduoja šią antraštę į `CaptchaToken`, todėl RPC branduoliui nereikia pažinti šio verslo lauko.

## Pagrindinės savybės

- Dekoduojama `c` antraštė be papildymo base64url; atmeta papildymą, svetimus simbolius ir nešulsinius galinius bitus.
- Nesant antraštės, ištraukiamas tuščias žymuo; jei antraštė yra, bet tuščia arba netinkama, grąžinama `State::ArgsInvalid`. Abu atvejai atskiriami.
- Kai kredencialų nėra, `require` grąžina `State::Captcha`; šią klaidos būseną per `?` galima konvertuoti į bet kokį verslo rezultatą.
- `CAPTCHA_HEADER` nurodo antraštės pavadinimą, todėl patogu jį naudoti CORS nustatymuose `allow_header` ir testuose.

## Naudojimas

Toliau pateiktas pavyzdys atitinka `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Paskirstytuvo demonstracija
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Verslo funkcija: perduoda kredencialus toliau per `?`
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

Sugeneruotas paskirstytuvas perduoda kredencialus verslo funkcijai per `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Įdiegiant `hio_srv_mw::Cors`, naudokite `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, kad leistumėte bandymų iš naujo reikalavimo antraštę.

## Sąsajos

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ir `require`; implementuoja `Extract`.
- `CAPTCHA_HEADER`: reikalavimo antraštės pavadinimas.
