[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Англисӣ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Чинии содашуда](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Интихобкунандаи маълумоти тасдиқӣ барои такрори CAPTCHA барои [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Пас аз он ки як даъват ҳолати CAPTCHA-ро бармегардонад, браузер бо маълумоти тасдиқӣ дар сарлавҳаи `c` такроран мекӯшад. Интихобкунанда ин сарлавҳаро ба `CaptchaToken` тафсир мекунад, бинобар ин ядрои RPC ниёз надорад, ки аз ин майдони тиҷоратӣ огоҳ бошад.

## Хусусиятҳои асосӣ

- Сарлавҳаи `c`-ро ҳамчун base64url бе пуркунӣ тафсир мекунад ва пуркунӣ, аломатҳои бегона ва битҳои поёнии ғайрисифрро рад мекунад.
- Вақте ки сарлавҳа вуҷуд надорад, интихоб нишонаи ҳеҷро бармеоварад; вақте ки сарлавҳа мавҷуд аст, аммо холӣ ё нодуруст сохта шудааст, он `State::ArgsInvalid`-ро бармегардонад — ин ду ҳолат аз ҳам фарқ карда мешаванд.
- `require` вақте ки маълумоти тасдиқӣ вуҷуд надорад, `State::Captcha`-ро бармегардонад; ин хатои ҳолатро тавассути `?` метавон ба ҳар натиҷаи тиҷоратӣ табдил дод.
- `CAPTCHA_HEADER` номи сарлавҳаро барои истифода бо `allow_header`-и CORS ва дар санҷишҳо пешниҳод мекунад.

## Истифода

Намунаҳои поён ба `examples/captcha.rs` мувофиқат мекунанд.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Диспетчери намунавӣ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Функсияи тиҷоратӣ: интиқоли маълумоти тасдиқӣ тавассути `?`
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

Диспетчери тавлидшуда маълумоти тасдиқиро тавассути `Ext<CaptchaToken>` ба функсияи тиҷоратӣ мегузорад:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Ҳангоми насб кардани `hio_srv_mw::Cors`, аз `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` истифода баред, то сарлавҳаи дархости такрорӣ иҷозат дода шавад.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ва `require`; `Extract`-ро амалӣ мекунад.
- `CAPTCHA_HEADER`: номи сарлавҳаи дархост.
