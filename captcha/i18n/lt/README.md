[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![licencija](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglų](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Supaprastinta kinų](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

CAPTCHA pakartotinio bandymo kredencialų ekstraktorius skirtas [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Kai skambutis grąžina CAPTCHA būseną, naršyklė pakartoja bandymą su patvirtinimo kredencialu `c` antraštėje. Ekstraktorius iššifruoja šią antraštę į `CaptchaToken`, todėl RPC branduoliui nereikia žinoti šio verslo lauko.

## Pagrindinės funkcijos

- Iššifruoja `c` antraštę kaip nepapildytą base64url, atmesdamas papildymus, svetimus simbolius ir nenulinius galinius bitus.
- Kai antraštė nėra, ekstraktavimas grąžina „none" žymeklį; kai antraštė yra, bet tuščia arba neteisingai suformuota, grąžinama `State::ArgsInvalid` — šie du atvejai yra atskiriami.
- `require` grąžina `State::Captcha`, kai kredencialas nėra; šią būsenos klaidą galima konvertuoti į bet kokį verslo rezultatą per `?`.
- `CAPTCHA_HEADER` pateikia antraštės pavadinimą, skirtą naudoti su CORS `allow_header` ir testuose.

## Naudojimas

Žemiau pateikti pavyzdžiai atitinka `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dispečteris
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Verslo funkcija: perduoti kredencialą per `?`
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Serveris::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

Generuotas dispečteris perduoda kredencialus verslo funkcijai per `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Montuojant `hio_srv_mw::Cors`, naudokite `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`, kad leistumėte pakartotinės užklausos galvutę.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ir `require`; implementuoja `Extract`.
- `CAPTCHA_HEADER`: užklausos galvutės pavadinimas.
