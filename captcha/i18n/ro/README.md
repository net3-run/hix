[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleză](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chineză simplificată](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extractorul de acreditări pentru reîncercarea codului de verificare din [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

După ce apelul returnează starea codului de verificare, browserul plasează acreditarea de verificare în antetul `c` și reîncearcă. Extractorul decodează acest antet într-un `CaptchaToken`, astfel încât nucleul RPC nu trebuie să cunoască acest câmp de business.

## Caracteristici principale

- Decodează antetul `c` folosind base64url fără completare, respingând completările, caracterele neconforme și biții finali nenuli.
- Dacă antetul lipsește, se extrage un marker gol; dacă antetul există, dar este gol sau invalid, se returnează `State::ArgsInvalid`, permițând distingerea între cele două situații.
- `require` returnează `State::Captcha` atunci când nu există acreditări; această eroare de stare poate fi convertită în orice rezultat de business folosind `?`.
- `CAPTCHA_HEADER` furnizează numele antetului, facilitând utilizarea în `allow_header` pentru CORS și în teste.

## Utilizare

Exemplul de mai jos corespunde cu `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distribuitor demonstrativ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funcție de business: transmite acreditările transparent folosind `?`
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

Distribuitorul generat transmite acreditările către funcția de business sub forma `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Când se montează `hio_srv_mw::Cors`, utilizați `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` pentru a permite antetul de reîncercare.

## Interfață

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` și `require`; implementează `Extract`.
- `CAPTCHA_HEADER`: numele antetului de cerere.
