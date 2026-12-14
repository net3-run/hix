[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Kichina Kiarifu](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Chachuchaji cha vyeti vya kujaribu tena vya captcha cha [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Baada ya kuita kurudisha hali ya captcha, kivinjari huweka cheti cha uthibitisho katika kichwa cha `c` na kujaribu tena. Chachuchaji hicho huchanganua kichwa hicho kuwa `CaptchaToken`, na kiini cha RPC hakihitaji kuelewa uga huu wa kibiashara.

## Sifa kuu

- Huchanganua kichwa cha `c` kama base64url isiyo na ujazo, huku kikitoka ukataa ujazo, ainishio zisizo halali, na biti zisizo sifuri mwishoni.
- Kama kichwa hicho hakipo, uchachuzi unatoa alama tupu; kama kipo lakini ni tupu au lisilo halali, hurudisha `State::ArgsInvalid` – hali hizi mbili zinaweza kutofautishwa.
- `require` hurudisha `State::Captcha` wakati hakuna cheti; hitilafu ya hali hiyo inaweza kubadilishwa kuwa matokeo yoyote ya kibiashara kwa kutumia `?`.
- `CAPTCHA_HEADER` hutoa jina la kichwa, jambo linalorahisisha kutumia `allow_header` ya CORS na majaribio.

## Matumizi

Mifano ifuatayo inalingana na `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Kigawaji cha kielelezo
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Kazi ya kibiashara: kusafirisha cheti kwa kutumia `?`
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

Kigawaji kilichozalishwa hukituma cheti kwa kazi ya kibiashara kwa kutumia `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Unapoweka `hio_srv_mw::Cors`, tumia `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` kuruhusu kichwa cha ombi la kujaribu tena.

## Kiolesura

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` na `require`; hutekeleza `Extract`.
- `CAPTCHA_HEADER`: jina la kichwa cha ombi.
