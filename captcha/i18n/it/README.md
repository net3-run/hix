[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Cinese semplificato](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Estrattore di credenziali di riprova del CAPTCHA per [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Dopo che la chiamata restituisce lo stato del CAPTCHA, il browser reinoltra la richiesta inserendo le credenziali di verifica nell'intestazione `c`. L'estrattore decodifica tale intestazione in `CaptchaToken`, senza che il kernel RPC debba conoscere questo campo di business.

## Caratteristiche principali

- Decodifica l'intestazione `c` come base64url senza padding, rifiutando padding, caratteri non conformi e bit finali non nulli.
- In assenza di tale intestazione, restituisce un marker vuoto; se l'intestazione esiste ma è vuota o non valida, restituisce `State::ArgsInvalid`, consentendo di distinguere i due casi.
- `require` restituisce `State::Captcha` in assenza di credenziali; tale errore di stato può essere convertito in qualsiasi risultato di business tramite `?`.
- `CAPTCHA_HEADER` fornisce il nome dell'intestazione, facilitando l'uso in `allow_header` per CORS e nei test.

## Utilizzo

L'esempio seguente corrisponde a `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distributore di esempio
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funzione di business: trasmette le credenziali tramite `?`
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

Il distributore generato passa le credenziali alla funzione di business come `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Quando si monta `hio_srv_mw::Cors`, usare `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` per consentire l'intestazione di riprova.

## Interfaccia

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` e `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: nome dell'intestazione della richiesta.
