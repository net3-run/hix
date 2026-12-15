# hio_api_core

נבנה על גבי רנטימון הליבה היחידה של hio ועל גבי ליבת ה-RPC הזורמת והמקובצת של [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), המבוססת על [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

בקשת PUT יחידה נושאת מקבץ של קריאות המקודדות ב-icode. השרת מבצע במקביל את כל הקריאות המשנה על הליבה שקיבלה את החיבור, וכותב את התוצאות לזרם תגובה המסומן במסגרות מפורשות לפי סדר השלמתן; קריאות בודדות יכולות גם לדחוף נתונים ברציפות. כאשר המקבץ כולל קריאות הכותבות כותרות תגובה, הכותרות ננעלות עד שהקריאה האחרונה הכותבת כותרת מסתיימת, ואז נשלחות יחד.

## תכונות מרכזיות

- גוף הבקשה הוא `CallLi`; רשימות מקבילות מספקות, בהתאמה, את מספר הרצף של הקריאה, מזהה הפונקציה ואת ארגומנטי הקלט המקודדים ב-icode; במהלך הפענוח יש לוודא שהאורכים תואמים, שמספרי הרצף אינם אפס וייחודיים, וכי מספר הקריאות במקבץ וגבול הבתים נשמרים; גוף בקשה החורג מהגבול נדחה לפני שהפענוח העמודתי מקצה זיכרון.
- זרם התגובה משתמש במסגרות מפורשות בתוך גוף ה-HTTP המקוטע: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; מספרי הרצף של הקריאות מתחילים מ-1, כאשר 0 שמור לשגיאות פרוטוקול ברמת המקבץ; הפענוח אינו תלוי בגבולות החבילות בשכבת ההעברה; מספרים שלמים באורך משתנה משתמשים ב-LEB128 המרוכז, וקידודים שאינם מינימליים, החורגים מרוחב המספר השלם או השתמשים בבתים מיותרים, נדחים כשגיאות פרוטוקול.
- פענוח המסגרות משאיל את מטמון התגובה ישירות ללא העתקת מטענים, ומאפשר למזמינים לקרוא מסגרות בסדר הגעתן. במקרה של כישלון פענוח, הסמן של המזמין אינו מתקדם.
- קודי הסטטוס כוללים הצלחה, כניסה לזרימה, סיום זרימה, שגיאה עסקית, קוד אימות, לא-מאומת, לא-מוסמך, מגבלת קצב, פונקציה לא נמצאה, קלט פגום, חריגה מגביל המקבץ, שגיאה פנימית ושגיאת תוכנה-ביניים.
- מודל השגיאות מבחין בין סטטוס של המסגרת לשגיאות עסקיות בעלות טיפוס חזק. שגיאות עסקיות ניתנות להמרה אוטומטית באמצעות `?`; קודי סטטוס ניתנים להחזרה כהם או עם מטען מקודד. סטטוס המוחזר על ידי החולצים ניתן גם להמרה לכל סוג שגיאה עסקית.
- קריאות משנה מקביליות באותו מקבץ משתפות את הקשר הבקשה. מפיקים מותאמים אישית מאוחסנים במטמון לפי סוג: כאשר קריאות משנה רבות מפיקות את אותו הסוג בו-זמנית, `from_ctx` מתבצע פעם אחת בלבד והשאר ממתינים לשימוש מחדש בתוצאה. כשלונות משותפים באופן דומה; אם משימת ההפקה בוטלה, הממתינים מקבלים את השגיאה במקום להיתקע ללא הגבלת זמן.
- `Ctx::attr` חושף תכונות בקשה שהותקנו על ידי מדרגת ביניים, כך שיישומי `Extract` חיצוניים יכולים לקרוא אותם ללא צורך בליבה לדעת על שדות עסקיניים כלשהם. עוגיות התקן, קודי אימות וכתובות IP אמינות של לקוחות מסופקות באמצעות [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) ו-[hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) בהתאמה.
- מחסום כתיבת כותרות מסומן בזמן תכנון לפי חתימה: אם המקבץ אינו מכיל קריאות כתיבת כותרות, כותרות התגובה נשלחות מיד. אם כן, כל קריאות המשנה מונצות תחילה במקביל, מסגרות התוצאה מקריאות רגילות נשמרות, וכאשר הקריאה האחרונה שכותבת כותרות מסתיימת, הכותרות מוחדרות ומוגשות בבת אחת. המחסום נפתר באמצעות `Drop` של שולח הקריאה, כך שהכותרות עדיין מוגשות אף אם קריאת כתיבת כותרות מתקפלת או מבוטלת.
- קריאה נסגרת לאחר מסגרת הסיום שלה; שליחויות כפולות שמתבצעות לאחר מכן מוזנחות.
- ממשק הזרמה בצד השרת שולח רשומות ברצף באמצעות `StreamTx`; כאשר ניתוק לקוח סוגר את הערוץ הבסיסי, השליחה מחזירה שגיאה מיד, ומאפשרת למשימה העסקית לצאת.
- כל המצב משתמש ב-`Rc`, `Cell` ו-`RefCell`; לא נוספות נעילות בין-ליבה, פעולות אטומיות או עתידים מעוטפים ב-Box.

## שימוש

הדוגמה להלן תואמת ל-`examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// מציג את המפציל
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
        let _ = tx.ok(&"נכנס").await;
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
        הערך _ מוגדר באמצעות tx.reply(profile(&ctx).await).await;
      }
      _ => {
        הערך _ מוגדר באמצעות tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// מופיע המשתמש המחובר פעם אחת בכל מקבץ
מבנה AuthUser {
  שם: String,
}

יישום Extract עבור AuthUser {
  פונקציה אסינכרונית from_ctx(ctx: &Ctx) -> Result<Self> {
    אם יש שם (Some(name)) מתוך ctx.header("x-user") אחרת {
      החזר Err(State::NeedSignin.into());
    };
    Ok(Self {
      שם: name.to_owned(),
    })
  }
}

// מדגים שגיאות עסקיות
#[derive(Debug, icode::Encode)]
אנימציה BizErr {
  נעול,
}

// פונקציה עסקית: `?` מעביר את מצב המופיע ל-`Result<_, BizErr>`
פונקציה אסינכרונית profile(ctx: &Ctx) -> Result<String, BizErr> {
  המשתמש user = ctx.extract::<AuthUser>().await?;
  אם user.name ריק {
    החזר Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// מחזיר פרמטר UTF-8
פונקציה echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

פונקציה main() -> hio::IoResult<()> {
  הערך rt = Runtime::new()?;
  rt.block_on(async {
    הערך app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` מחזיר את `Result` של המסגרת; `Ctx::extract` מחזיר `StatusErr`. שתי ההמרות מאפשרות לפונקציה עסקית להשתמש ב-`?` כדי להעביר שגיאות ישירות, בין אם היא מחזירה `Result<T>` או `Result<T, BizErr>`.

## ממשקים

- `RpcHandler`: `writes_head` ו-`call`; הקוד המיוצר מיישם הפצה לכל קבוצת פונקציות.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; מיישם `Handler` וניתן להתקין ישירות על `Router::put` עם שכבות מידלואר נוספות.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` ו-`Ext`: החוזה עבור מופיעים מותאמים וסוג עטיפה לפונקציות עסקיות.
- `SetHeader`: מוסיף כותרות תגובה ומחליף את קוד המצב. `SetCookie`: מוסיף עוגייה.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, ששולח מסגרת `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: קודי מצב, נשאי שגיאות, מצב המופיע וברירות מחדש לתוצאות.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, ו-`decode_frame_li`: קידוד/פירוק מסגרות תגובה, כאשר `FrameRef` שואב את המערכת המקורית ללא העתקה.
- `CallLi` ו-`RpcCfg`: מקבץ בקשות עם הגבלות על מספר הקריאות, אורך ונפח גוף הבקשה.
