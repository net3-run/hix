[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angol](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Egyszerűsített kínai](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

A CAPTCHA újrapróbálási hitelesítő adatok kinyerője a [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) számára.

Miután egy hívás CAPTCHA állapotot ad vissza, a böngésző a `c` fejlécben található hitelesítő adattal újrapróbálkozik. A kinyerő ezt a fejlécet `CaptchaToken`-ná dekódolja, így az RPC mag nem igényli ezen üzleti mező tudatását.

## Alapfunkciók

- Dekódolja a `c` fejlécet nem kitöltött base64url formátumban, elutasítva a kitöltést, az idegen karaktereket és a nem nulla záró biteket.
- Ha a fejléc hiányzik, a kinyerés `none` jelölőt ad vissza; ha a fejléc jelen van, de üres vagy hibás, akkor `State::ArgsInvalid`-t ad vissza — a két eset megkülönböztethető.
- A `require` a `State::Captcha` állapotot adja vissza, ha nincs jelen hitelesítő adat; ez az állapothiba a `?` segítségével bármilyen üzleti eredménnyé alakítható.
- A `CAPTCHA_HEADER` a fejléc nevét szolgáltatja a CORS `allow_header` és a tesztek számára.

## Használat

Az alábbi példák a `examples/captcha.rs` fájlhoz tartoznak.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Példa diszpécser
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Üzleti funkció: a hitelesítő adatot a `?` segítségével adjuk tovább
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

A generált diszpécser a `Ext<CaptchaToken>` révén adja át a hitelesítő adatot az üzleti funkciónak:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

A `hio_srv_mw::Cors` beágyazásakor a `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` használatával engedélyezhető az újrapróbálkázási kérésfejléc.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` és `require`; implementálja az `Extract`-et.
- `CAPTCHA_HEADER`: a kérésfejléc neve.
