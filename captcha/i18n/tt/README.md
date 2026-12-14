[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Татарча](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) өчен капча яңадан тырышу расламаларын чыгарып алуычы.

Чакыру капча торышын кайтаргач, браузер раслау расламасын `c` башлыгына урнаштырып яңадан тырыша. Чыгарып алуыч бу башлыкны `CaptchaToken` итеп декодлый, RPC үзәге бу эш өлкәсе кырын белән таныш булырга мәҗбүр түгел.

## Төп үзенчәлекләр

- `c` башлыгын тулыландырусыз base64url буенча декодлый, тулыландыруны, чит символларны һәм нульдән аерым соңгы битләрне кире кага.
- Бу башлык булмаса, буш тамга чыгарыла; башлык бар, ләкин буш яки ялгыш булса, `State::ArgsInvalid` кайтарыла — ике очракны аерып була.
- `require` раслама булмаганда `State::Captcha` кайтара; бу хата торышын `?` ярдәмендә теләсә нинди эш нәтиҗәсенә әйләнергә мөмкин.
- `CAPTCHA_HEADER` башлык исемен бирә, бу CORS өчен `allow_header` һәм сынауларда кулланырга уңайлы.

## Куллану

Түбәндәге мисал `examples/captcha.rs` файлына туры килә.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дистрибьютор күрсәтмәсе
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Эш функциясе: расламаны `?` ярдәмендә үткәрә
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

Тудырылган дистрибьютор расламаны `Ext<CaptchaToken>` рәвешендә эш функциясенә тапшыра:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` компонентын урнаштырганда, яңадан тырышу соравы башлыгын рөхсәт итү өчен `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` кулланыгыз.

## Интерфейс

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` һәм `require`; `Extract` интерфейсын гамәлгә ашыра.
- `CAPTCHA_HEADER`: сорав башлыгы исеменә.
