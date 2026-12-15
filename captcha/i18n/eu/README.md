[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![lizentzia](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingelesera](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Txineraz sinplifikatua](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Captcha berrsaio-kredentzialen ateratzailea [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) tresnarentzat.

Dei batek captcha egoera itzuli ondoren, nabigatzaileak berriz saiatzen da `c` goiburuan dagoen egiaztapen-kredentzialarekin. Ateratzaileak goiburua hori `CaptchaToken` gisa deskodetzen du, beraz RPC kernelak ez du negozio-eremu hori ezagutu behar.

## Ezaugarri nagusiak

- `c` goiburua base64url betetze gabe deskodetzen du; betetzea, kanpoko karaktereak eta amaierako bit ez-zeroak baztertzen ditu.
- Goiburua ez dagoenean, ateratzeak ezerez adierazlea ematen du; goiburua badago baina hutsik edo gaizki formatuta dagoenean, `State::ArgsInvalid` itzultzen du — bi kasuak bereiz daitezke.
- `require`-k `State::Captcha` itzultzen du kredentzialik ez dagoenean; errore-egoera hori edozein negozio-emaitzara bihur daiteke `?` bidez.
- `CAPTCHA_HEADER`-k goiburua izena ematen du, CORS-eko `allow_header`-rekin eta probetan erabiltzeko.

## Erabilera

Beheko adibideak `examples/captcha.rs` fitxategiari dagozkio.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Deskpatchadore demoa
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Negozio-funtzioa: kredentziala `?` bidez aurrera igorri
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

Sortutako deskpatchadoreak kredentziala negozio-funtzioari ematen dio `Ext<CaptchaToken>` bidez:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` muntatzean, erabili `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` berriz-saiaeraren eskaera-kabesa onartzeko.

## APIa

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` eta `require`; `Extract` inplementatzen du.
- `CAPTCHA_HEADER`: eskaera-kabesaren izena.
