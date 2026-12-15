[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![licenco](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

La kredenciala ekstraktoro por reprovo de captĉo por [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Post kiam voko revenas kun kaptĉa stato, la retumilo reprovas per la veriga kredencialo en la `c`-kapon. La ekstraktoro dekodas tiun kapon en `CaptchaToken`, do la RPC-kerno ne bezonas konscii pri ĉi tiu komerca kampo.

## Ĉefaj trajtoj

- Dekodas la `c`-kapon kiel senpaddita base64url, malakceptante paddadon, fremdajn signojn kaj nenulajn postajn bitojn.
- Kiam la kapo mankas, la ekstraktado donas nulan markilon; kiam la kapo estas ĉeesta sed malplena aŭ malĝusta, ĝi revenas `State::ArgsInvalid` — la du kazoj estas distingebaj.
- `require` revenas `State::Captcha` kiam nenia kredencialo estas ĉeesta; ĉi tiu erara stato povas esti konvertita en ajnan komercan rezulton per `?`.
- `CAPTCHA_HEADER` provizas la nomon de la kapo por uzo kun CORS `allow_header` kaj en testoj.

## Uzo

La ekzemploj sube respondas al `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ekzempla disĉetanto
struct Api;

impl RpcHandler por Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Komerca funkcio: transdonu la kredencialon per `?`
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

La generita disĉetanto transdonas la kredencialon al la komerca funkcio per `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kiam oni montas `hio_srv_mw::Cors`, uzu `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` por permesi la kaptilon de la ripeta peto.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, kaj `require`; efektivigas `Extract`.
- `CAPTCHA_HEADER`: la nomo de la kaptilo de la peto.
