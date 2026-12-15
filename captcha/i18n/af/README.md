[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Vereenvoudigde Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Die CAPTCHA-hernuwingsgeloofwaardigheidsonttrekker vir [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nadat 'n oproep 'n CAPTCHA-status teruggee, hernu die blaaier die oproep met die verifikasiegeloofwaardigheid in die `c`-koptekst. Die onttrekker ontsleutel daardie koptekst tot 'n `CaptchaToken`, sodat die RPC-kern nie van hierdie sakeveld hoef bewus te wees nie.

## Kernkenmerke

- Ontsleutel die `c`-koptekst as ongevulde base64url en verwerp opvulling, buitestaande karakters en nie-nul-agterste bite.
- Wanneer die koptekst ontbreek, lewer die onttrekking 'n "none"-merker; wanneer die koptekst wel teenwoordig is maar leeg of verkeerd gevorm, gee dit `State::ArgsInvalid` terug — die twee gevalle kan onderskei word.
- `require` gee `State::Captcha` terug wanneer geen geloofwaardigheid teenwoordig is nie; hierdie statusfout kan met `?` na enige sake-uitkoms omskep word.
- `CAPTCHA_HEADER` verskaf die koptekstnaam vir gebruik met CORS se `allow_header` en in toetse.

## Gebruik

Die voorbeelde hieronder stem ooreen met `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-afleier
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Sakefunksie: dra die geloofwaardigheid deur met `?`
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

Die gegenereerde afleier dra die geloofwaardigheid na die sakefunksie met `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Wanneer `hio_srv_mw::Cors` gemonteer word, gebruik `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` om die herhaal-aanvraag-header toe te laat.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` en `require`; implementeer `Extract`.
- `CAPTCHA_HEADER`: die naam van die aanvraag-header.
