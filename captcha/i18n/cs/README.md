[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Zjednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extraktor ověřovacích údajů pro opakované odeslání ověřovacího kódu z [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Po volání, které vrátí stav ověřovacího kódu, prohlížeč vloží ověřovací údaje do hlavičky `c` a pokus se opakuje. Extraktor tuto hlavičku dekoduje na `CaptchaToken`, takže jádro RPC nemusí znát toto oborové pole.

## Klíčové vlastnosti

- Hlavičku `c` dekoduje jako base64url bez doplnění a odmítá doplnění, cizí znaky i nenulové koncové bity.
- Chybí-li tato hlavička, vrátí se prázdný marker; je-li přítomná, ale prázdná nebo neplatná, vrátí se `State::ArgsInvalid`. Obě situace lze rozlišit.
- `require` v případě neexistence údajů vrátí `State::Captcha`; tuto stavovou chybu lze operátorem `?` převést na libovolný oborový výsledek.
- `CAPTCHA_HEADER` poskytuje název hlavičky, což usnadňuje použití v `allow_header` pro CORS i při testování.

## Použití

Následující příklad odpovídá souboru `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Ukázkový dispečer
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Oborová funkce: propouští ověřovací údaje pomocí `?`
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

Vygenerovaný dispečer předává ověřovací údaje oborové funkci jako `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Při nasazení `hio_srv_mw::Cors` povolte hlavičku pro opakované pokusy pomocí `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`.

## Rozhraní

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` a `require`; implementuje `Extract`.
- `CAPTCHA_HEADER`: název požadavkové hlavičky.
