[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angielski](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chiński uproszczony](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Ekstraktor poświadczeń do ponownej próby weryfikacji CAPTCHA z [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Po wywołaniu zwracającym status weryfikacji CAPTCHA przeglądarka umieszcza poświadczenia weryfikacyjne w nagłówku `c` i wykonuje ponowną próbę. Ekstraktor dekoduje ten nagłówek do typu `CaptchaToken`, dzięki czemu rdzeń RPC nie musi znać tego pola biznesowego.

## Główne cechy

- Dekoduje nagłówek `c` jako base64url bez wypełnienia, odrzucając znaki wypełniające, nieprawidłowe znaki i niezerowe bity końcowe.
- W przypadku braku tego nagłówka zwraca pusty znacznik; gdy nagłówek istnieje, ale jest pusty lub nieprawidłowy, zwraca `State::ArgsInvalid` – te dwa przypadki można rozróżnić.
- `require` w przypadku braku poświadczeń zwraca `State::Captcha`; ten błąd statusu można przekształcić w dowolny wynik biznesowy za pomocą `?`.
- `CAPTCHA_HEADER` podaje nazwę nagłówka, co ułatwia jego użycie w `allow_header` CORS oraz w testach.

## Użycie

Poniższy przykład odpowiada plikowi `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Przykładowy dystrybutor
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Funkcja biznesowa: przekazuje poświadczenia transparentnie za pomocą `?`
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

Wygenerowany dystrybutor przekazuje poświadczenia do funkcji biznesowej jako `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Podczas montowania `hio_srv_mw::Cors` należy użyć `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, aby zezwolić na nagłówek ponownej próby.

## Interfejs

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` oraz `require`; implementuje `Extract`.
- `CAPTCHA_HEADER`: nazwa nagłówka żądania.
