[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Îngilîzî](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Çîniya Hûnandayî](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Derxistina kredensiyalên dubarekirina captcha ji bo [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Piştî ku bixweberî rewşa captcha vedigere, gerok bi kredensiyalê piştrastkirinê di sernavê `c` de dubare dike. Derxistin wê sernavê wekî `CaptchaToken` vedikole, ji ber vê yekê navenda RPC ne hewce ye ku ji vê qada karîbarê haydar be.

## Taybetmendiyên Bingehîn

- Sernavê `c` wekî base64url-a bê-padding vedikole; padding, tîpên derve û bitên dawiyê yên ne-sifir red dike.
- Gava sernav tune be, derxistin nîşana `none` vedide; gava sernav hebe lê vala an jî şaş be, `State::ArgsInvalid` vedigere — ev her du rewş dikarin ji hev bên veqetandin.
- `require` gava kredensiyal nehebe `State::Captcha` vedigere; ev xeletiya rewşê dikare bi `?` veguherîne encameke her cure karîbar.
- `CAPTCHA_HEADER` navê sernavê ji bo bikaranîna bi `allow_header` a CORS û di ceribandinan de peyda dike.

## Bikaranîn

Mînakên jêrîn bi `examples/captcha.rs` ve girêdayî ne.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Belavkarê nimûneyî
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Fonksiyona karîbarê: kredensiyalê bi rêya `?` derbas bike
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

Belavkarê çêkirî kredensiyalê bi rêya `Ext<CaptchaToken>` digihîne fonksiyona karîbarê:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Dema ku hio_srv_mw::Cors tê montkirin, ji bo destûrdayîna sernavê daxwaza dubarekirinê, .allow_header(hio_api_captcha::CAPTCHA_HEADER) bi kar bînin.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, û `require`; `Extract` pêk tîne.
- `CAPTCHA_HEADER`: navê sernavê daxwazê.
