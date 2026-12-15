[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Inglese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Cinese semplificato](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Meccanismo di estrazione delle credenziali per il retry del captcha per [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Dopo che una chiamata restituisce uno stato captcha, il browser riprova con la credenziale di verifica nell'header `c`. L'estrattore decodifica tale header in un `CaptchaToken`, così il kernel RPC non richiede alcuna consapevolezza di questo campo di business.

## Funzionalità principali

- Decodifica l'header `c` come base64url senza padding, rifiutando padding, caratteri non validi e bit di coda non nulli.
- Quando l'header è assente, l'estrazione restituisce un marcatore none; quando l'header è presente ma vuoto o malformato, restituisce `State::ArgsInvalid` — i due casi sono distinguibili.
- `require` restituisce `State::Captcha` quando nessuna credenziale è presente; questo errore di stato può essere convertito in qualsiasi risultato di business tramite `?`.
- `CAPTCHA_HEADER` fornisce il nome dell'header per l'uso con `allow_header` CORS e nei test.

## Utilizzo

Gli esempi sottostanti corrispondono a `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dispatcher demo
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funzione di business: passa la credenziale tramite `?`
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

Il dispatcher generato passa la credenziale alla funzione di business tramite `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Durante il montaggio di `hio_srv_mw::Cors`, utilizzare `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` per consentire l'header della richiesta di retry.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` e `require`; implementa `Extract`.
- `CAPTCHA_HEADER`: nome dell'header della richiesta.
