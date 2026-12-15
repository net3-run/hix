[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![Licencia](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Zjednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extraktor overovacích údajov na opätovné vyskúšanie captchy pre [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Akonáhle volanie vráti stav captchy, prehliadač ho opätovne skúsi s overovacím údajom v hlavičke `c`. Extraktor túto hlavičku dekóduje na `CaptchaToken`, takže jadro RPC nemusí poznávať túto obchodnú logiku.

## Hlavné funkcie

- Dekóduje hlavičku `c` ako base64url bez dopĺňania a odmieta doplnky, cudzie znaky aj nenulové koncové bity.
- Ak hlavička chýba, extrakcia vráti značku „none"; ak je prítomná, ale prázdna alebo nesprávne formátovaná, vráti `State::ArgsInvalid` — tieto dva prípady sa dajú rozlíšiť.
- `require` vráti `State::Captcha`, ak nie je prítomný žiadny overovací údaj; túto chybovú stavovú hodnotu možno pomocou `?` previesť na ľubovoľný obchodný výsledok.
- `CAPTCHA_HEADER` poskytuje názov hlavičky na použitie s CORS `allow_header` a v testoch.

## Použitie

Nasledujúce príklady zodpovedajú súboru `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ukážkový dispatchér
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Obchodná funkcia: prepošle overovací údaj pomocou `?`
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

Vygenerovaný dispatchér odovzdá overovací údaj obchodnej funkcii pomocou `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Pri montovaní `hio_srv_mw::Cors` použite `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` na povolenie hlavičky požiadavky na opätovné odoslanie.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` a `require`; implementuje `Extract`.
- `CAPTCHA_HEADER`: názov hlavičky požiadavky.
