[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extraktor ověřovacích údajů pro opakované volání CAPTCHA pro [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Pokud volání vrátí stav CAPTCHA, prohlížeč opakování provede s ověřovacím tokenem v hlavičce `c`. Extraktor tuto hlavičku dekoduje na `CaptchaToken`, takže jádro RPC si nemusí být vědomo tohoto obchodního pole.

## Klíčové funkce

- Dekóduje hlavičku `c` jako base64url bez doplňování; odmítá padding, cizí znaky a nenulové koncové bity.
- Pokud hlavička chybí, extrakce vrátí značku none; pokud je hlavička přítomna, ale prázdná nebo nesprávného formátu, vrátí `State::ArgsInvalid` — oba případy lze rozlišit.
- `require` vrátí `State::Captcha`, pokud není přítomen žádný ověřovací token; tuto chybovou situaci lze pomocí `?` převést na libovolný obchodní výsledek.
- `CAPTCHA_HEADER` poskytuje název hlavičky pro použití s CORS `allow_header` a v testech.

## Použití

Níže uvedené příklady odpovídají souboru `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ukázkový dispatcher
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Obchodní funkce: předat ověřovací údaje pomocí `?`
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

Generovaný dispatcher předává ověřovací údaje obchodní funkci prostřednictvím `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Při nasazení `hio_srv_mw::Cors` použijte `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` pro povolení hlavičky opakovaného požadavku.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` a `require`; implementuje `Extract`.
- `CAPTCHA_HEADER`: název hlavičky požadavku.
