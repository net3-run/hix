[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engleză](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chineză simplificată](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extractorul de acreditări pentru reîncercarea captcha pentru [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

După ce un apel returnează o stare captcha, browserul reîncearcă cu acreditarea de verificare din antetul `c`. Extractorul decodează acest antet într-un `CaptchaToken`, astfel încât nucleul RPC nu trebuie să cunoască acest domeniu de afaceri.

## Funcționalități principale

- Decodează antetul `c` ca base64url fără completare, respingând completarea, caracterele nepermise și biții finali nenuli.
- Când antetul lipsește, extragerea returnează un marker „none"; când antetul este prezent, dar gol sau prost format, se returnează `State::ArgsInvalid` — cele două cazuri pot fi distinse.
- `require` returnează `State::Captcha` atunci când nu există nicio acreditare; această eroare de stare poate fi convertită în orice rezultat de afaceri prin intermediul `?`.
- `CAPTCHA_HEADER` furnizează numele antetului pentru utilizare cu `allow_header` din CORS și în teste.

## Utilizare

Exemplele de mai corespund fișierului `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dispatcher de demonstrație
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funcție de afaceri: transmite acreditarea prin `?`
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

Dispatcherul generat transmite acreditarea către funcția de afaceri prin intermediul `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Când montați `hio_srv_mw::Cors`, utilizați `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` pentru a permite antetul cererii de reîncercare.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` și `require`; implementează `Extract`.
- `CAPTCHA_HEADER`: numele antetului cererii.
