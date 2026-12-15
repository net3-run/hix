[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![leyfi](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![enska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![einfölduð kínverska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Vottorðssækirinn fyrir endurprófun captcha í [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Þegar kall skilar captcha-stöðu endurtekur vafrinn kallið með sannprófunarvottorðinu í `c`-hausinum. Sækirinn afkóðar háusinn í `CaptchaToken`, þannig að RPC-kjarninn þarf ekki að hafa upplýsingar um þetta viðskiptasvið.

## Kjarnaeiginleikar

- Afkóðar `c`-hausinn sem base64url án fyllingar og hafnar fyllingu, óviðeigandi stökum og ekki-núll lokabítum.
- Ef háusinn vantar gefur sækningin út einkenni fyrir ekkert gildi; ef háusinn er til staðar en tómur eða illa safnaður skilar hann `State::ArgsInvalid` — unnt er að greina á milli þessara tveggja tilvika.
- `require` skilar `State::Captcha` þegar ekkert vottorð er til staðar; þessu stöðuvillu má breyta í hvaða viðskiptaniðurstöðu sem er með `?`.
- `CAPTCHA_HEADER` veitir heiti háussins til notkunar með CORS `allow_header` og í prófum.

## Notkun

Dæmin hér að neðan samsvara `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Sýnidreifir
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Viðskiptafall: miðla vottorðinu áfram með `?`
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

Myndaði dreifirinn miðlar vottorðinu til viðskiptafallsins með `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Þegar `hio_srv_mw::Cors` er sett upp, notaðu `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` til að leyfa fyrirspurnarhausið til endurtilraunar.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` og `require`; innleiðir `Extract`.
- `CAPTCHA_HEADER`: nafn fyrirspurnarhausarins.
