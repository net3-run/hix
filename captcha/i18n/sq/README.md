[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglisht](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Kinezisht e thjeshtuar](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Nxjerrësi i besueshmërisë së ripërpjekjes së kodit të kontrollit për [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Pas kthimit të gjendjes së kodit të kontrollit, shfletuesi vendos besueshmërinë e verifikimit në kokën `c` për ripërpjekje. Nxjerrësi e dekodon këtë kokë në `CaptchaToken`, ndërsa bërthama RPC nuk ka nevojë ta njohë këtë fushë të biznesit.

## Karakteristikat kryesore

- Dekodon kokën `c` si base64url pa mbushje, duke refuzuar mbushjen, karakteret e huaja dhe bitet e fundit jozero.
- Kur kjo kokë mungon, nxjerrja jep një shenjë bosh; kur ekziston por është e boshose ose e pavlefshme, kthen `State::ArgsInvalid` — dy rastet dallohen qartë.
- `require` kthen `State::Captcha` kur besueshmëria mungon; ky gabim i gjendjes mund të shndërrohet në çdo rezultat të biznesit me `?`.
- `CAPTCHA_HEADER` jep emrin e kokës, duke e bërë të lehtë përdorimin e `allow_header` në CORS dhe në teste.

## Përdorimi

Shembujt e mëposhtëm përkojnë me `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Shpërndarës demonstrues
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funksion biznesi: përcjell besueshmërinë përmes `?`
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

Shpërndarësi i gjeneruar i dorëzon besueshmërinë funksionit të biznesit si `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kur vendosni `hio_srv_mw::Cors`, përdorni `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` për të lejuar kokën e kërkesës së ripërpjekjes.

## Interfaca

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` dhe `require`; implementon `Extract`.
- `CAPTCHA_HEADER`: emri i kokës së kërkesës.
