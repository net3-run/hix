[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angol](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Egyszerűsített kínai](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

A [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) captcha-visszapróbálkozási hitelesítőadat-kinyerője.

A captcha-állapotot visszaadó hívás után a böngésző a `c` fejlécebe helyezi a hitelesítőadatokat, majd megismétli a kérést. A kinyerő ezt a fejlécet `CaptchaToken`-né dekódolja, így az RPC magjának nem kell ismernie ezt az üzleti mezőt.

## Főbb jellemzők

- A `c` fejlécet kitöltés nélküli base64url-kódolásként dekódolja; elutasítja a kitöltést, az idegen karaktereket és a nem nulla utolsó biteket.
- Ha a fejléc hiányzik, üres címkét ad vissza; ha a fejléc létezik, de üres vagy érvénytelen, akkor `State::ArgsInvalid` állapotot ad vissza – a két eset megkülönböztethető.
- A `require` hitelesítőadat hiányában `State::Captcha` állapotot ad vissza; ez a hibaállapot a `?` operátorral átalakítható bármely üzleti eredményré.
- A `CAPTCHA_HEADER` megadja a fejléc nevét, ami megkönnyíti a CORS `allow_header` beállítását és a tesztelést.

## Használat

A következő példa az `examples/captcha.rs` fájlhoz tartozik.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Példa diszpécselő
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Üzleti függvény: a hitelesítőadatokat a `?` operátorral továbbítja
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

A generált diszpécselő a hitelesítőadatokat `Ext<CaptchaToken>` formájában adja át az üzleti függvénynek:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Amikor a `hio_srv_mw::Cors` middleware-t csatolja, használja a `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` hívást az újrapróbálkozási kérések fejlécének engedélyezéséhez.

## Interfész

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` és `require`; implementálja az `Extract` traitet.
- `CAPTCHA_HEADER`: a kérés fejlécének neve.
