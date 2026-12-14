[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![אנגלית](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![סינית פשוטה](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

מתווך Cookie למתקנים ומשך `DeviceId` ב-[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

גם ללא התחברות, התקן יכול לקבל זהות אקראית ויציבה. המתווך מפתיר את הזהות לפני הניתוב, משדר מחדש כאשר תאריך ההנפקה חרג מפרקת החידוש, ורושם את התוצאה במאפייני הבקשה כדי שהמשך יוכל לקרוא אותה.

## מאפיינים מרכזיים

- נעשה שימוש ב-Cookie יחיד בשם `i`. הערך הוא קידוד base64url ללא מילוי של מזהה בן 16 בתים, ובו־סופו תאריך הנפקה בן 3 בתים, ללא תווים מפרידים. הערך קבוע ב-26 תווים; קידמת המזהה נשמרת לאורך החידושים, ומאפשרת לפרוקסי־קצה לקשר התקן לאותו אחורי־שדה.
- אם המזהה חסר או פסול, הוא מוחלף בבתים אקראיים. אם תאריך ההנפקה חסר או פגום, המזהה נשמר ונעשה טריגרים שליחה מחדש בלבד; פגיעה בבתים האחרונים אינה גורמת לאובדן הזהות.
- תוקף ה-Cookie הוא 400 ימים, עם `HttpOnly`, `Secure`, `Path=/` ו-`Partitioned`. בתוך פרקת הזמן לחידוש הוא מושבב ללא כתיבת ראש תגובה.
- מדיניות הדומיין תומכת בדומיין ראשי אוטומטי, בדומיין קבוע שאומת ובמצב של שם־מארח בלבד.
- `DeviceId` מיישם את `hio_api_core::Extract` וקורא את המזהה ואת הדגלים דרך `Ctx::attr`; כאשר המתווך אינו מותקן, הוא יוצר זהות חדשה ואינו סומך על ה-Cookie של הלקוח.

## שימוש

הדוגמה הבאה תואמת ל-`examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// מפצה לדוגמה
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

המפצה שנוצר מעביר את הערך לפונקציית העסק באמצעות `Ext<DeviceId>`; `Ext` מבצע דה־ריפרנס למשך:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ממשקים

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ו-`with_tld_level`; מיישם את `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ו-`fixed`; מחזיר `CookieErr::BadDomain` כאשר השם פסול.
- `CookieErr`: שם או דומיין פסולים, או שמספר התוויות בדומיין הראשי האוטומטי קטן מ-2.
- `DeviceId`: `bin`, `as_b64`, `is_new` ו-`is_renew`; מיישם את `Extract`.
- `DEVICE_ID_LEN`: אורך המזהה המקורי בבתים.
