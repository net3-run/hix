[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simpligita ĉina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

La eltirilo de reprovaj atestiloj de kontrolkodo por [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Post kiam la voko returnas la staton de kontrolkodo, la retumilo metas la atestilon en la kapon `c` kaj reprovas. La eltirilo malkodas tiun kapon al `CaptchaToken`; la RPC-kerno do ne bezonas koni ĉi tiun komercan kampon.

## Ĉefaj trajtoj

- Malkodas la kapon `c` per base64url sen plenigo, rifuzante plenigilojn, nekonformajn signojn kaj nenulajn postrestajn bitojn.
- Se la kapo mankas, oni eltiras malplenan markilon; se la kapo ekzistas sed estas malplena aŭ nevalida, oni returnas `State::ArgsInvalid`. La du kazoj estas distingebaj.
- `require` returnas `State::Captcha` kiam mankas atestilo; tiun statan eraron oni povas konverti per `?` en ajnan komercan rezulton.
- `CAPTCHA_HEADER` donas la nomon de la kapo, kio faciligas ĝian uzon en `allow_header` de CORS kaj en testoj.

## Uzo

La jena ekzemplo respondas al `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrada distribuilo
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Komerca funkcio: trapasigu la atestilon per `?`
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

La generita distribuilo transdonas la atestilon al la komerca funkcio per `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Kiam oni montas `hio_srv_mw::Cors`, uzu `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` por permesi la kapon de reprovaj petoj.

## Interfaco

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` kaj `require`; efektivigas `Extract`.
- `CAPTCHA_HEADER`: la nomo de la petkapo.
