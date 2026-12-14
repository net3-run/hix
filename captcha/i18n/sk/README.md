[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Jednoduchá čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extraktor overovacích poverení pre opätovný pokus s overovacím kódom v [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Po vrátení stavu overovacieho kódu vkladá prehliadač overovacie poverenie do hlavičky `c` a opakuje požiadavku. Extraktor túto hlavičku dekoduje na `CaptchaToken`; jadro RPC nemusí tento oborový poľa poznať.

## Hlavné vlastnosti

- Hlavičku `c` dekoduje ako base64url bez dopĺňania a odmieta doplnky, odlišné znaky aj nenulové koncové bity.
- Pri chýbajúcej hlavičke sa extrahuje prázdny token; ak hlavička existuje, ale je prázdna alebo neplatná, vráti sa `State::ArgsInvalid`. Oba prípady možno rozlíšiť.
- `require` pri absencii poverenia vráti `State::Captcha`; túto chybovú hodnotu možno pomocou `?` previesť na ľubovoľný oborový výsledok.
- `CAPTCHA_HEADER` uvádza názov hlavičky, čo uľahčuje použitie `allow_header` pre CORS a testovanie.

## Použitie

Nasledujúci príklad zodpovedá súboru `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ukážkový distribútor
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Oborová funkcia: prenáša poverenie cez `?`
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

Vygenerovaný distribútor odovzdá poverenie oborovej funkcii ako `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Pri pripájaní `hio_srv_mw::Cors` použite `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` na povolenie hlavičky opakovanej požiadavky.

## Rozhranie

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` a `require`; implementuje `Extract`.
- `CAPTCHA_HEADER`: názov požiadavkovej hlavičky.
