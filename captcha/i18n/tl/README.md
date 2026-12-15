[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingles](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Pinasimpleng Tsino](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Ang extractor ng kredensyal para sa pagsubok muli ng captcha para sa [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Pagkatapos magbalik ng isang tawag na may status ng captcha, susubukan muli ng browser gamit ang kredensyal ng pag-verify na nasa `c` header. Idedecode ng extractor ang header na iyon bilang isang `CaptchaToken`, kaya hindi na kailangang malaman ng RPC kernel ang tungkol sa business field na ito.

## Mga Pangunahing Tampok

- Idedecode nito ang `c` header bilang unpadded base64url, at tatanggihan ang padding, mga dayuhang karakter, at mga trailing bit na hindi zero.
- Kapag wala ang header, magreresulta ang extraction sa isang none marker; kapag naroroon ang header ngunit walang laman o mali ang format, ibabalik nito ang `State::ArgsInvalid` — madaling matukoy ang pagkakaiba ng dalawang kaso.
- Ang `require` ay magbabalik ng `State::Captcha` kapag walang kredensyal na naroroon; ang status error na ito ay maaaring gawing anumang resulta ng negosyo gamit ang `?`.
- Ang `CAPTCHA_HEADER` ay nagbibigay ng pangalan ng header para magamit sa CORS `allow_header` at sa mga test.

## Paggamit

Ang mga halimbawa sa ibaba ay tumutugma sa `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Business function: ipasa ang kredensyal gamit ang `?`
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

Ang nabuong dispatcher ay ipinapasa ang kredensyal sa business function gamit ang `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Sa pag-mount ng `hio_srv_mw::Cors`, gamitin ang `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` upang payagan ang request header para sa retry.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, at `require`; nag-implement ng `Extract`.
- `CAPTCHA_HEADER`: pangalan ng request header.
