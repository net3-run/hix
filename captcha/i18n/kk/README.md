[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ағылшын тілі](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Қытай тілі (жеңілдетілген)](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) үшін CAPTCHA қайталау анықтамалық деректерін алу құралы.

Шақыру CAPTCHA күйін қайтарғаннан кейін, браузер `c` басқаруындағы растау анықтамалық деректерімен қайта сұрау жасайды. Алу құралы сол басқаруды `CaptchaToken` нысанына декодтайды, сондықтан RPC ядросының осы бизнес-бөлімді білуі қажет емес.

## Негізгі мүмкіндіктер

- `c` басқаруын түзетілмеген base64url ретінде декодтайды, түзетулерді, бөгде таңбаларды және нөлдік емес соңғы биттерді қабылдамайды.
- Басқару жоқ болса, алу нөлдік белгіні береді; басқару бар, бірақ бос немесе қате пішінде болса, `State::ArgsInvalid` қайтарады — осы екі жағдайды ажыратуға болады.
- `require` анықтамалық деректер болмаған кезде `State::Captcha` қайтарады; бұл күй қатесін `?` арқылы кез келген бизнес-нәтижеге айналдыруға болады.
- `CAPTCHA_HEADER` CORS `allow_header` және тесттерде қолдану үшін басқару атауын ұсынады.

## Қолдану

Төмендегі мысалдар `examples/captcha.rs` сәйкес келеді.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Демо диспетчері
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Бизнес функция: сендіру құжатын `?` арқылы өткізу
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

Жасалған диспетчер сендіру құжатын бизнес функцияға `Ext<CaptchaToken>` арқылы тапсырады:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` орнатқан кезде қайталау сұранысының терминаторын рұқсат ету үшін `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` қолданыңыз.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` және `require`; `Extract` трейні іске асырады.
- `CAPTCHA_HEADER`: сұраныс терминаторының аты.
