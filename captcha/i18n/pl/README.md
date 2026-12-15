[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![licencja](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angielski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chiński uproszczony](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Ekstraktor poświadczeń ponownej weryfikacji captcha dla [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Gdy wywołanie zwróci status captcha, przeglądarka ponawia próbę z poświadczeniem weryfikacyjnym w nagłówku `c`. Ekstraktor dekoduje ten nagłówek do `CaptchaToken`, dzięki czemu rdzeń RPC nie musi znać tego pola biznesowego.

## Główne funkcje

- Dekoduje nagłówek `c` jako base64url bez dopełnienia, odrzucając znaki dopełniające, obce znaki i niezzerowe bity końcowe.
- Gdy nagłówek jest nieobecny, ekstrakcja zwraca znacznik none; gdy nagłówek jest obecny, ale pusty lub niepoprawny, zwracany jest `State::ArgsInvalid` — oba przypadki są rozróżnialne.
- `require` zwraca `State::Captcha`, gdy poświadczenie jest nieobecne; ten błąd statusu można przekonwertować na dowolny wynik biznesowy za pomocą `?`.
- `CAPTCHA_HEADER` dostarcza nazwę nagłówka do użycia z CORS `allow_header` oraz w testach.

## Użycie

Poniższe przykłady odpowiadają `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dispatcher demonstracyjny
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funkcja biznesowa: przekazywanie poświadczenia za pomocą `?`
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

Wygenerowany dispatcher przekazuje poświadczenie do funkcji biznesowej za pomocą `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Przy montowaniu `hio_srv_mw::Cors` użyj `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, aby umożliwić nagłówek ponownego żądania.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` oraz `require`; implementuje `Extract`.
- `CAPTCHA_HEADER`: nazwa nagłówka żądania.
