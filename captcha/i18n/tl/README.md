[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingles](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Pinasimpleng Tsino](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extractor ng credential para sa pagsubok-muli ng CAPTCHA ng [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Pagkatapos ibalik ng tawag ang estado ng CAPTCHA, inilalagay ng browser ang verification credential sa `c` header para subukang muli. Idinedecode ng extractor ang header na ito bilang `CaptchaToken`, kaya hindi na kailangang kilalanin ng RPC kernel ang business field na ito.

## Mga Pangunahing Katangian

- Idinedecode ang `c` header gamit ang base64url na walang padding; tinatanggihan ang padding, mga di-pangkaraniwang karakter, at mga non-zero trailing bit.
- Kapag wala ang header, nag-e-extract ito ng empty marker; kapag mayroon ngunit walang laman o ilegal, ibinabalik ang `State::ArgsInvalid` — mapag-iiba ang dalawang sitwasyon.
- Kapag walang credential, ibinabalik ng `require` ang `State::Captcha`; ang state error na ito ay maaaring i-convert gamit ang `?` patungo sa anumang resulta ng business.
- Binibigay ng `CAPTCHA_HEADER` ang pangalan ng header, na nagpapadali sa paggamit sa `allow_header` ng CORS at sa mga pagsusulit.

## Paggamit

Ang sumusunod na halimbawa ay tumutugma sa `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Halimbawa ng dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Business function: ipinapasa ang credential gamit ang `?`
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

Ang nabuong dispatcher ay nagbibigay ng credential sa business function gamit ang `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kapag ikinakabit ang `hio_srv_mw::Cors`, gamitin ang `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` para payagan ang retry request header.

## Interface

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, at `require`; nagpapatupad ng `Extract`.
- `CAPTCHA_HEADER`: pangalan ng request header.
