[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ағылшын](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Қытайша](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) модулінің капча қайта тексеру анықтамалығын шығарып алу құралы.

Шақыру капча күйін қайтарғаннан кейін, браузер тексеру анықтамалығын `c` басыншасына салып қайта жібереді. Шығарып алу құралы осы басыншаны `CaptchaToken`-ға шешеді, сондықтан RPC өзегіне бұл бизнес-өрісті тану қажет емес.

## Негізгі ерекшеліктері

- `c` басыншасын толтырмасыз base64url арқылы шешеді; толтырмаларды, өзгеше таңбаларды және нөлдік емес соңғы биттерді қабылдамайды.
- Бұл басынша болмаған жағдайда бос белгі шығарып алынады; басынша бар, бірақ бос немесе жарамсыз болса `State::ArgsInvalid` күйі қайтарылады, екі жағдайды ажыратуға болады.
- `require` анықтамалық болмаған жағдайда `State::Captcha` күйін қайтарады; бұл қате күйін `?` арқылы кез келген бизнес-нәтижеге айналдыруға болады.
- `CAPTCHA_HEADER` басыншаның атын береді; CORS-тағы `allow_header` және тестілеуде қолдануға ыңғайлы.

## Қолдану

Төмендегі мысал `examples/captcha.rs` файлына сәйкес келеді.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Дистрибьюторды көрсету
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Бизнес-функция: анықтамалықты `?` арқылы тікелей өткізу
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

Жасалған дистрибьютор анықтамалықты `Ext<CaptchaToken>` арқылы бизнес-функцияға тапсырады:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` орнату кезінде `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` арқылы қайта тексеру сұрауының басыншасына рұқсат беріңіз.

## Интерфейс

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` және `require`; `Extract` интерфейсін іске асырады.
- `CAPTCHA_HEADER`: сұрау басыншасының аты.
