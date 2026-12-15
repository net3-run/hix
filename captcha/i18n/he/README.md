[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![רישיון](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![אנגלית](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![סינית פשוטה](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

חוטב אישורי ניסיון מחדש לקפצ'ה עבור [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

לאחר שקריאה מחזירה מצב קפצ'ה, הדפדפן מנסה שוב עם אישור האימות שבכותרת `c`. החוטב מפענח את הכותרת ל-`CaptchaToken`, כך שלליבת ה-RPC אין צורך להכיר בשדה עסקי זה.

## תכונות מרכזיות

- מפענח את הכותרת `c` כ-base64url ללא טשטוש, ודוחה טשטוש, תווים זרים וסיביות סופיות שאינן אפס.
- כאשר הכותרת אינה קיימת, החילוץ מחזיר סימן "none"; כאשר הכותרת קיימת אך ריקה או שגויה, הוא מחזיר `State::ArgsInvalid` — שני המקרים ניתנים להבחנה.
- `require` מחזיר `State::Captcha` כאשר אין אישור; שגיאת מצב ניתן להמיר לתוצאה עסקית כלשהי באמצעות `?`.
- `CAPTCHA_HEADER` מספק את שם הכותרת לשימוש עם `allow_header` של CORS ובבדיקות.

## שימוש

הדוגמאות שלהלן תואמות ל-`examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// מפעיל דוגמה
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// פונקציה עסקית: להעביר את האישור דרך `?`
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

המפעיל שנוצר מעביר את האישור לפונקציה העסקית דרך `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

בעת חיבור `hio_srv_mw::Cors`, יש להשתמש ב-`.allow_header(hio_api_captcha::CAPTCHA_HEADER)` כדי לאפשר את כותרת הבקשה לניסיון חוזר.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, ו-`require`; מיישם `Extract`.
- `CAPTCHA_HEADER`: שם כותרת הבקשה.
