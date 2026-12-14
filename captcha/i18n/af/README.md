[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Eenvoudige Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Die captcha-herstel-akkreditiewe-onttrekker van [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nadat die aanroep die captcha-toestand terugbesorg, plaas die blaaier die verifikasie-akkreditiewe in die `c`-koppeling en probeer dit weer. Die onttreker ontsleutel dié koppeling tot `CaptchaToken`; die RPC-kern hoef nie hierdie sakeveld te ken nie.

## Kernkenmerke

- Ontsleutel die `c`-koppeling as ongevoegde base64url; verwerp voegings, ongewone karakters en nie-nul-staartbits.
- Wanneer die koppeling ontbreek, onttrek dit 'n leë merker; wanneer die koppeling wel bestaan maar leeg of ongeldig is, word `State::ArgsInvalid` terugbesorg. Die twee gevalle kan onderskei word.
- `require` besorg `State::Captcha` wanneer geen akkreditiewe beskikbaar is nie; hierdie fouttoestand kan met `?` na enige sakeresultaat omgeskakel word.
- `CAPTCHA_HEADER` verskaf die koppelingnaam, wat dit makliker maak om `allow_header` in CORS en toetsing te gebruik.

## Gebruik

Die volgende voorbeeld stem ooreen met `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Vertoningsdistributeur
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Sakefunksie: deurgee akkreditiewe met `?`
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

Die gegenereerde distributeur gee die akkreditiewe aan die sakefunksie as `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Wanneer `hio_srv_mw::Cors` gekoppel word, gebruik `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` om die herstelverzoekkoppeling toe te laat.

## Koppelvlak

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` en `require`; implementeer `Extract`.
- `CAPTCHA_HEADER`: Die versoekkoppelingnaam.
