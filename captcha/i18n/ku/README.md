[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Îngilîzî](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Çînîya sade](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Derxînerê krediyên hewldana dubare ya CAPTCHA-yê ji [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Piştî bangkirin rewşa CAPTCHA-yê vedigere, gerok krediyê piştrastkirinê dixe serî `c` û careke din hewl dide. Derxîner wî serî wekî `CaptchaToken` şîfre jê dike; navenda RPC ne hewce ye ku vê qada karûbarê nas bike.

## Taybetmendiyên bingehîn

- Serî `c` wekî base64url-a bêperde şîfre jê dike; perdekirin, karakterên cuda û bitên dawiyê yên ne-sifir red dike.
- Gava ser tune be, nîşana vala tê derxistin; gava ser hebe lê vala an neqanûnî be, `State::ArgsInvalid` tê vegerandin. Ev du rewş dikarin ji hev bên veqetandin.
- Gava kredî tune be, `require` `State::Captcha` vedigere; ev xeletîya rewşê dikare bi `?` bê veguherandin bo encama her karûbarê.
- `CAPTCHA_HEADER` navê seriyê dide, ji bo `allow_header` a CORS û ceribandinan hêsan e.

## Bikaranîn

Mînakên jêrîn li `examples/captcha.rs` ve ne.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Belavkerê nîşandanê
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Fonksiyona karûbarê: krediyê bi `?` re derbas dike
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

Belavkerê çêkirî krediyê bi `Ext<CaptchaToken>` radigihîne fonksiyona karûbarê:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Gava `hio_srv_mw::Cors` tê sazkirin, bi `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` seriya daxwaza dubarekirinê destûr didin.

## Înterfês

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` û `require`; `Extract` pêk tîne.
- `CAPTCHA_HEADER`: Navê seriyê daxwazê.
