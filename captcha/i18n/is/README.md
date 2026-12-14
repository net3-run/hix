[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ensk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![einfölduð kínverska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Utdráttarforrit fyrir endurtilraunarskírteini staðfestingarkóða í [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Eftir að kallið skilar stöðu staðfestingarkóðans setur vafrinn staðfestingarskírteinið í `c`-hausinn og reynir aftur. Utdráttarforritið afkóðar hausinn í `CaptchaToken`, þannig að RPC-kjarninn þarf ekki að þekkja þetta viðskiptaformsvið.

## Helstu eiginleikar

- Afkóðar `c`-hausinn sem base64url án fyllingar og hafnar fyllingu, óviðeigandi táknum og ónúllum lokabítum.
- Ef hausinn vantar er tóm merking skilað; ef hausinn er til staðar en tómur eða ógildur er `State::ArgsInvalid` skilað. Þessum tveimur tilvikum er hægt að greina í sundur.
- `require` skilar `State::Captcha` þegar skírteini er ekki til staðar. Þessi villustaða má umbreyta í hvaða viðskiptaútkomu sem er með `?`.
- `CAPTCHA_HEADER` gefur nafn hausins, sem auðveldar notkun í `allow_header` fyrir CORS og við prófanir.

## Notkun

Eftirfarandi dæmi samsvarar `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Sýnidæmi um dreifingaraðgerð
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Viðskiptafall: miðlar skírteininu áfram með `?`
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

Dreifingaraðgerðin sem er búin til miðlar skírteininu til viðskiptafallsins sem `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Þegar `hio_srv_mw::Cors` er fest skal nota `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` til að leyfa endurtilraunarhausinn.

## Viðmót

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` og `require`; útfærir `Extract`.
- `CAPTCHA_HEADER`: Nafn beiðnihausins.
