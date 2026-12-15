[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

CAPTCHA atkārtota mēģinājuma kredenciālu ekstraktors [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Pēc tam, kad izsaukums atgriež CAPTCHA statusu, pārlūkprogramma atkārto mēģinājumu, izmantojot verificēšanas kredenciālu `c` galvenē. Ekstraktors dekodē šo galveni `CaptchaToken` struktūrā, tāpēc RPC kodolam nav nepieciešams izprast šo biznesa lauku.

## Galvenās funkcijas

- Dekodē `c` galveni kā nepapildinātu base64url, noraidot papildinājumu, svešas rakstzīmes un nullei nēvienādus aizbeiguma bitus.
- Ja galvene nav klātesoša, ekstrakcija atgriež neesamības marķieri; ja galvene ir klātesoša, bet tukša vai nepareizi formatēta, tiek atgriezts `State::ArgsInvalid` — šos divus gadījumus iespējams nošķirt.
- `require` atgriež `State::Captcha`, ja kredenciāls nav klātesošs; šo kļūdas statusu var pārvērst jebkurā biznesa rezultātā, izmantojot `?`.
- `CAPTCHA_HEADER` nodrošina galvenes nosaukumu lietošanai kopā ar CORS `allow_header` un testos.

## Lietošana

Zemāk dotie piemēri atbilst `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo izplatītājs
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Biznesa funkcija: nodod kredenciālu tālāk, izmantojot `?`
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

Ģenerētais izplatītājs nodod kredenciālu biznesa funkcijai, izmantojot `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Montējot `hio_srv_mw::Cors`, izmantojiet `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, lai atļautu atkārtota pieprasījuma virsrakstu.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` un `require`; implementē `Extract`.
- `CAPTCHA_HEADER`: pieprasījuma virsraksta nosaukums.
