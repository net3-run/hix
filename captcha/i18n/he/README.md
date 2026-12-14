[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![אנגלית](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![סינית פשוטה](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

חוטב אישורי ניסיון מחדש לקוד אימות של [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

לאחר שקריאה מחזירה את מצב קוד האיומת, הדפדפן מכניס את אישור האימות לראש `c` ומנסה שוב. החוטב מפענח את הראש הזה ל־`CaptchaToken`, ולכן ליבת ה־RPC אינה צריכה להכיר שדה עסקי זה.

## מאפיינים מרכזיים

- מפענח את הראש `c` באמצעות base64url ללא טשטוש, ומסרב לטשטוש, לתווים זרים ולסיפיות שאינן אפס.
- כאשר הראש חסר, החוטב מחזיר סימן ריק; כאשר הראש קיים אך ריק או בלתי חוקי, הוא מחזיר `State::ArgsInvalid`. ניתן להבחין בין שני המקרים.
- כאשר אין אישור, `require` מחזיר `State::Captcha`; ניתן להמיר שגיאת מצב זו באמצעות `?` לכל תוצאה עסקית.
- `CAPTCHA_HEADER` מספק את שם הראש, דבר המסייע ל־`allow_header` של CORS ולבדיקות.

## שימוש

הדוגמאות הבאות תואמות ל־`examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// מפיץ לדוגמה
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// פונקציה עסקית: מעבירה את האישור דרך `?`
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

המפיץ שנוצר מעביר את האישור לפונקציה העסקית באמצעות `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

בעת התקנת `hio_srv_mw::Cors`, השתמש ב־`.allow_header(hio_api_captcha::CAPTCHA_HEADER)` כדי לאפשר את ראש הבקשה לניסיון מחדש.

## ממשק

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ו־`require`; מיישם את `Extract`.
- `CAPTCHA_HEADER`: שם ראש הבקשה.
