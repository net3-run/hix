[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![licensi](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Kiingereza](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Kichina cha Kisasa](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Kichambuzi cha vitisho vya kurudia captcha cha [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Baada ya wito kuwastichya hali ya captcha, kivinjari hurudia kwa kutumia kitisho cha uthibitisho kwenye header ya `c`. Kichambuzi huondoa koodi ya header hiyo ikilinganishwa na `CaptchaToken`, hivyo kiini cha RPC hakihitaji kujua kuhusu eneo la biashara hili.

## Vipengele vya Msingi

- Huondoa koodi ya header ya `c` kama base64url isiyo na padding, ikiikamba padding, herufani za nje, na biti za mwisho zisizo sifuri.
- Kama header haipo, utoaji unatoa alama ya kutokuwepo; kama header ipo lakini iko tupu au imepindika, hutoa `State::ArgsInvalid` — kesi hizo mbili zinaweza kutofautishwa.
- `require` hutoa `State::Captcha` wakati hakuna kitisho; hitu hili la hali linaweza kubadilishwa kuwa matokeo yoyote ya biashara kupitia `?`.
- `CAPTCHA_HEADER` hutoa jina la header kwa matumizi na CORS `allow_header` na kwenye majaribio.

## Matumizi

Mifano hapa chini inalingana na `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Msambazaji wa demo
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Kazi ya biashara: kuruka kitisho kupitia `?`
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

Msambazaji ulioundwa hutoa kitisho kwa kazi ya biashara kupitia `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Unapopakia `hio_srv_mw::Cors`, tumia `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ili kuruhusu kichwa cha ombi la kujaribu tena.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, na `require`; inatekeleza `Extract`.
- `CAPTCHA_HEADER`: jina la kichwa cha ombi.
