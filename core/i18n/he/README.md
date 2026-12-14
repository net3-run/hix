# hio_api_core

מנוע RPC לזרימה ועיבוד גושתי המבוסס על סביבת הרצה חד-ליבתית של hio ועל [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), הבנוי מעל [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

בקשת PUT יחידה נושאת גוש של קריאות מקודדות ב-icode. צד השרת מריץ במקביל את כל הקריאות המשניות על הליבה שקיבלה את החיבור, וכותב את התוצאות בזרם התגובה המסומן במסגרות מפורשות לפי סדר השלמתן; קריאה יחידה יכולה גם לדחוף נתונים ברציפות. אם הגוש כולל קריאה הכותבת את כותרת התגובה, הכותרת נשלחת כולה רק לאחר השלמת הקריאה האחרונה הכותבת כותרת.

## מאפיינים מרכזיים

- גוף הבקשה הוא `CallLi`; הרשימה המקבילה מציגה לכל קריאה מספר סדר, מזהה פונקציה ופרמטרי כניסה מקודדים ב-icode. בעת הפענוח נבדקים תיאום אורך, שמספרי הסדר אינם 0 ואינם חוזרים, ושמספר הגושים והגבול העליון של הבתים עומדים בתנאים; גוף בקשה החורג מהגבולות נדחה לפני הקצאת זיכרון לפענוח ברשימה.
- זרם התגובה משתמש בתוך גוף החלוקה של HTTP במסגרות מפורשות מהצורה `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; מספרי הסדר מתחילים מ-1, ו-0 שמור לשגיאות פרוטוקול ברמת הגוש; הפענוח אינו תלוי בגבולות החלוקה של שכבת התמסור; מספרים משתני-אורך מקודדים ב-LEB128 דחוס, וקידוד שאינו מינימלי — חורג מרוחב המספר או משתמש בבתים מיותרים — נדחה כשגיאת פרוטוקול.
- פענוח המסגרות משתמש ישירות במטמון התגובה ללא העתקת הנתונים; הצד היוזם יכול לקרוא מסגרת-מסגרת לפי סדר הגעתן; בכישלון פענוח הסמן של הצד היוזם אינו מוזז.
- קודי המצב כוללים: הצלחה, פריט זרימה, סוף זרימה, שגיאת עסק, קוד אימות, אי-התחברות, חוסר הרשאה, הגבלת קצב, פונקציה שאינה קיימת, פרמטרי כניסה שגויים, גוש חורג מהגבול, שגיאה פנימית ושגיאת תוכנת-ביניים.
- מודל השגיאות מבחין בין מצב המסגרת לבין שגיאות עסק מסוגנות; שגיאות עסק ניתנות להמרה אוטומטית באמצעות `?`; קוד מצב ניתן להחזרה ללא נתונים או עם נתונים מקודדים; גם המצב המוחזר על ידי המופק ניתן להמרה לכל סוג של שגיאת עסק.
- הקריאות המשניות המקבילות באותו גוש משתפות את הקשר של הבקשה. מופקים מותאמים אישית נשמרים במטמון לפי סוג; כאשר כמה קריאות משניות מפיקות בו-זמנית אותו סוג, מבוצעת רק פעלה אחת של `from_ctx`, והשאר מחכות ומשתמשות בתוצאה; כישלון אף הוא משותף; כאשר משימת ההפקה מבוטלת, הממתינים מקבלים שגיאה ולא נשארים תלויים ללא הגבלת זמן.
- `Ctx::attr` חושף את מאפייני הבקשה שהותקנו על ידי תוכנת הביניים; יישומי `Extract` חיצוניים קוראים אותם בהתאם, והמנוע אינו נדרש להכיר שום שדה עסקי. Cookie של התקן, קוד אימות וכתובת IP אמينة של לקוח ממוקמים בהתאמה ב-[hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) וב-[hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- מחסום כתיבת הכותרת מסומן לפי חתימה בזמן הקומפילציה: אם הגוש אינו כולל קריאה הכותבת כותרת, כותרת התגובה נשלחת מיד; אם הוא כולל קריאה כזו, כל הקריאות המשניות מרונות תחילה במקביל, מסגרות התוצאה של הקריאות הרגילות נשמרות זמנית, ועם השלמת הקריאה האחרונה הכותבת כותרת כותרות התגובה מאוחדות ונשלחות בבת אחת. המחסום מוסדר על ידי `Drop` של שולח הקריאות; גם אם קריאה הכותבת כותרת מפעילה panic או מבוטלת, כותרת התגובה עדיין נשלחת.
- הקריאה נסגרת לאחר מסגרת הסיום; שליחות חוזרת לאחר מכן מוזנחת.
- ממשק הזרימה בשרת שולח פריטים ברציפות באמצעות `StreamTx`; כאשר ניתוק הלקוח גורם לסגירת הערוץ התחתון, השליחה מחזירה מיד שגיאה, והמשימה העסקית יכולה לצאת.
- כל המצבים משתמשים ב-`Rc`, `Cell` ו-`RefCell`, ללא הצגת נעילות בין-ליבות, פעולות אטומיות או future ארוז.

## שימוש

הדוגמה הבאה תואמת ל-`examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// הדגמת מפצה
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// הפקת המשתמש המחובר פעם אחת בכל גוש
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// הדגמת שגיאת עסק
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// פונקציית עסק: `?` מעביר את מצב המופק כפי שהוא אל `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// החזרת פרמטר UTF-8 כפי שהתקבל
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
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

`Extract::from_ctx` מחזיר את ה-`Result` של המארז, ואילו `Ctx::extract` מחזיר `StatusErr`; שתי ההמרות מאפשרות לפונקציות עסקיות להעביר ישירות באמצעות `?` בין שמחזירות `Result<T>` ובין שמחזירות `Result<T, BizErr>`.

## ממשקים

- `RpcHandler`: `writes_head` ו-`call`; הקוד שנוצר מיישם את הפיצול לכל קבוצת פונקציות.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; מיישם את `Handler`, ניתן להתקנה ישירה ב-`Router::put`, ומאפשר להוסיף שכבות תוכנת-ביניים נוספות.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ו-`Ext`: חוזה למופקים מותאמים אישית וסוגי עטיפה לפונקציות עסקיות.
- `SetHeader`: מוסיף כותרות תגובה ומחליף את קוד המצב. `SetCookie`: מוסיף Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, שולח מסגרת מסוג `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: קוד המצב, עטית השגיאה, מצב המופק וכינוי לתוצאה.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` ו-`decode_frame_li`: קידוד ופענוח של מסגרות התגובה; `FrameRef` משתמש במטמון המקור ללא העתקה.
- `CallLi` ו-`RpcCfg`: גוש הבקשה, מספר הפעולות, אורכן והגבול העליון של גוף הבקשה המקורי.
