[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![licencë](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglisht](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Kinezisht e thjeshtuar](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Shkëputësi i kredencialeve të ripërpjekjes së CAPTCHA-së për [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Pasi një thirrje kthen një status CAPTCHA, shfletuesi e ripërpjek me kredencialet e verifikimit në kokën `c`. Shkëputësi e dekodon atë kokë në një `CaptchaToken`, kështu që bërthama RPC nuk ka nevojë të jetë e vetëdijshme për këtë fushë biznesi.

## Veçoritë kryesore

- Dekodon kokën `c` si base64url pa mbushje, duke e refuzuar mbushjen, karakteret e panezshme dhe bitët e fundit jozero.
- Kur koka mungon, shkëputja jep një shenjë asnjë; kur koka ekziston, por është bosh ose e keqformuar, kthen `State::ArgsInvalid` — këto dy raste dallohen nga njëri-tjetri.
- `require` kthen `State::Captcha` kur nuk ka kredenciale; ky gabim i statusit mund të shndërrohet në çdo rezultat biznesi përmes `?`.
- `CAPTCHA_HEADER` ofron emrin e kokës për përdorim me `allow_header` të CORS-it dhe në teste.

## Përdorimi

Shembujt më poshtë i përgjigjen `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dispozues demonstrues
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funksion biznesi: kalo kredencialet përmes `?`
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

Dispozuesi i gjeneruar ua dorëzon kredencialet funksionit të biznesit përmes `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kur montoni `hio_srv_mw::Cors`, përdorni `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` për të lejuar header-in e kërkesës së ripërpjekjes.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` dhe `require`; implementon `Extract`.
- `CAPTCHA_HEADER`: emri i header-it të kërkesës.
