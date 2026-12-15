[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![רישוי](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![אנגלית](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![סינית פשוטה](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

מִידְוֵרֶה עוגיות המכשיר ומפיק `DeviceId` עבור [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

מכשיר מקבל זהות אקראית יציבה גם ללא התחברות. המִידְוֵרֶה מפרש את הזהות לפני הניתוב, מחליף אותה מחדש כאשר תאריך ההנפקה חורג מפרק הזמן לחידוש, וכותב את התוצאה למאפייני הבקשה כדי שהמפיק יוכל לקרוא אותה.

## תכונות מרכזיות

- נעשה שימוש בעוגייה יחידה `i`, בערך של הקידוד base64url ללא מילוי של מזהה בן 16 בתים העוקב אחריו תאריך הנפקה בן 3 בתים, ללא מפריד. הערך תמיד בן 26 תווים; תחילת המזהה אינה משתנה בחידוש, ומאפשרת לפרוקסיים בקצה לקבוע מכשיר לאותו שרת אחורי.
- מזהה חסר או פגום מוחלף בבתים אקראיים. תאריך הנפקה חסר או פגום שומר על המזהה ומפעיל רק החלפה מחדש; פגיעה בסוף אינה מאבדת את הזהות.
- לעוגייה יש תקופת תוקף של 400 ימים עם `HttpOnly`, `Secure`, `Path=/` ו-`Partitioned`. בתוך פרק הזמן לחידוש היא מנוצלת מחדש ללא כתיבת כותרות תגובה.
- מדיניות הדומיין תומכת ב-eTLD+1 אוטומטי, בדומיין קבוע מאומת, ובמצב host-only.
- `DeviceId` מיישם את `hio_api_core::Extract`, קורא את המזהה והדגלים דרך `Ctx::attr`; כאשר המִידְוֵרֶה אינו מותקן, זהות חדשה נוצרת ועוגיות שמקורן בלקוח אינן נאמנות.

## שימוש

הדוגמה הבאה תואמת את `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// מפעיל דוגמה
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

הדיספצ'ר שנוצר מעביר את הערך לפונקציה העסקית באמצעות `Ext<DeviceId>`; `Ext` מבצע דריפרנס למפיק:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, ו-`with_tld_level`; מיישם `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, ו-`fixed`; מחזיר `CookieErr::BadDomain` כאשר השם אינו תקין.
- `CookieErr`: מועלה כאשר השם או הדומיין אינם תקינים, או כאשר ה-eTLD+1 האוטומטי מכיל פחות מ-2 תוויות.
- `DeviceId`: `bin`, `as_b64`, `is_new`, ו-`is_renew`; מיישם `Extract`.
- `DEVICE_ID_LEN`: אורך הבתים של המזהה הגולמי.
