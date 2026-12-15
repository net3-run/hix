[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![лицензия](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

CAPTCHA кабат тикшерү аккредитациясен алучы модуль [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) өчен.

Чакыру CAPTCHA статусын кайтаргач, браузер `c` башкаруындагы тикшерү аккредитациясе белән кабат тикшерә. Алучы бу башкаруны `CaptchaToken`га декодлый, шуңа күрә RPC төше бу эш өлкәсен белергә тиеш түгел.

## Төп үзенчәлекләр

- `c` башкаруын paddingсыз base64url итеп декодлый, paddingны, чит символларны һәм нульдән аерым соңгы битларны кире кага.
- Башкару булмаганда, алу none маркерын кайтара; башкару бар, ләкин буш яки дөрес формалаштырылмаган булса — `State::ArgsInvalid` кайтара — бу ике очракны аерып була.
- `require` аккредитация булмаганда `State::Captcha` кайтара; бу статус хатасын `?` ярдәмендә теләсә нинди эш нәтиҗәсенә әйләндереп була.
- `CAPTCHA_HEADER` CORS `allow_header`ында һәм сынауларда куллану өчен башкару исемен бирә.

## Куллану

Түбәндәге мисаллар `examples/captcha.rs` файлына туры килә.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демонстрация диспетчеры
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Эш функциясе: аккредитацияне `?` ярдәмендә тапшыру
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

Тудырылган диспетчер аккредитацияне `Ext<CaptchaToken>` аша эш функциясенә тапшыра:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` унганда, `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` кулланып, яңадан таләп итеү headerын рөхсәт итегез.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` һәм `require`; `Extract` үтәлә.
- `CAPTCHA_HEADER`: таләп header атамасы.
