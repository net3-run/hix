# hio_api_core

مبنية على بيئة تشغيل hio أحادية النواة ونواة استدعاءات الدوال عن بُعد (RPC) المجمّعة بالبث المتدفق من [icode](https://atomgit.com/i18n-site/rs/tree/main/icode)، فوق [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

تحمل طلب PUT واحد دفعةً من الاستدعاءات المُرمَّزة بتنسيق icode. ينفّذ الخادم جميع الاستدعاءات الفرعية بالتوازي على النواة التي قبلت الاتصال، ويكتب النتائج في تيار استجابة بإطارات صريحة حسب ترتيب الإكمال؛ كما يمكن للاستدعاءات الفردية دفع البيانات باستمرار. عندما تتضمن الدفعة استدعاءات تكتب ترويسات الاستجابة، تُحتجز الترويسات حتى انتهاء استدعاء كتابة الترويسة الأخير، ثم تُرسل معًا.

## الميزات الرئيسية

- جسم الطلب هو `CallLi`؛ توفّر القوائم المتوازية على التوالي رقم تسلسل الاستدعاء، ومعرّف الدالة، والموارد المُدخلة المُرمَّزة بتنسيق icode؛ أثناء فك الترميز، يُتحقَّق من تطابق الأطوال، وأن أرقام التسلسل غير صفرية وفريدة، وأن عدد الدفعة وحدّة البايتات محترَمة؛ يُرفض جسم الطلب المتجاوز للحدّ قبل أن يحجز فك الترميز العمودي الذاكرة.
- يستخدم تيار الاستجابة إطارات صريحة داخل جسم HTTP المقطَّع: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`؛ تبدأ أرقام تسلسل الاستدعاء من 1، مع حجز 0 لأخطاء البروتوكول على مستوى الدفعة؛ لا يعتمد التحليل على حدود حزم طبقة النقل؛ تستخدم الأعداد الصحيحة متغيّرة الطول صيغة LEB128 المُدمجة، وتُرفض الترميزات غير المُصغَّرة التي تتجاوز عرض العدد الصحيح أو تستخدم بايتات زائدة كأخطاء بروتوكول.
- يقترض تحليل الإطارات مخزن الاستجابة مباشرةً دون نسخ حمولة البيانات، مما يتيح للمُستدعين قراءة الإطارات حسب ترتيب الوصول. عند فشل فك الترميز، لا يتقدّم مؤشر المُستدعي.
- تغطي رموز الحالة: النجاح، دخول البث، نهاية التيار، خطأ العمل، رمز التحقق، غير مُصادَق، غير مُصرَّح له، محجوب بسبب حدّ المعدل، الدالة غير موجودة، إدخال غير صالح، تجاوز حدّ الدفعة، خطأ داخلي، وخطأ الطبقة الوسطى.
- يُميّز نموذج الأخطاء بين حالة الإطار وأخطاء العمل ذات الأنواع القوية. يمكن تحويل أخطاء العمل تلقائيًا باستخدام `?`؛ ويمكن إرجاع رموز الحالة عارية أو محمّلة بحمولة مُرمَّزة. يمكن أيضًا تحويل الحالة المُرجعة من المُستخرجات إلى أيّ نوع من أخطاء العمل.
- تتشارك الاستدعاءات الفرعية المتزامنة داخل نفس الدفعة سياق الطلب. تُخزَّن المستخلصات المخصصة مؤقتًا حسب النوع: عندما تستخلص عدة استدعاءات فرعية نفس النوع في آنٍ واحد، يُنفَّذ `from_ctx` مرة واحدة فقط، بينما ينتظر الباقون لإعادة استخدام النتيجة. تُشارك الفشل بالطريقة نفسها؛ فإذا أُلغيت مهمة الاستخلاص، يتلقى المنتظرون الخطأ بدلاً من الانتظار إلى ما لا نهاية.
- تُتيح `Ctx::attr` سمات الطلب التي تثبّتها البرمجيات الوسيطة، بحيث يمكن لتنفيذات `Extract` الخارجية قراءتها دون أن تحتاج النواة إلى معرفة أي حقول أعمال. تُوفَّر ملفات تعريف الجهاز، ورموز التحقق، وعناوين IP للعملاء الموثوقين عبر [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie) و[hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) و[hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) على التوالي.
- يُحدَّد حاجز كتابة الرأس وقت التجميع حسب التوقيع: إذا لم تحتوِ الدفعة على أي استدعاءات لكتابة الرأس، تُرسَل رؤوس الاستجابة فورًا. أما إذا احتوت، تُنفَّذ جميع الاستدعاءات الفرعية أولًا بالتوازي، وتُحجَز إطارات النتائج من الاستدعاءات العادية، وعندما ينتهي آخر استدعاء يكتب الرأس، تُدمَج الرؤوس وتُرسَل دفعة واحدة. يُستوفى الحاجز عند إسقاط مُرسِل الاستدعاء `Drop`، لذا تُرسَل الرؤوس حتى لو حدث انهيار أو أُلغي استدعاء يكتب الرأس.
- يُغلق الاستدعاء بعد إطار الإنهاء؛ وتُتجاهل الإرسالات المكررة اللاحقة.
- تُرسِل واجهة البث من جانب الخادم الإدخالات باستمرار عبر `StreamTx`؛ وعندما يقطع العميل فيُغلق القناة الأساسية، تُرجع عملية الإرسال خطأً فورًا، مما يمكّن مهمة العمل من الخروج.
- تستخدم جميع الحالات `Rc` و`Cell` و`RefCell`؛ ولا تُدخَل أقفال عبر النوى أو عمليات ذرية أو مستقبلات معبأة.

## الاستخدام

يتوافق المثال أدناه مع `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// تُظهر الموزِّع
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
        let _ = tx.ok(&"تم تسجيل الدخول").await;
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

// تستخرج المستخدم المسجل الدخول مرة واحدة لكل دفعة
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

// تُظهر أخطاء الأعمال
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// دالة الأعمال: `?` تنقل حالة المستخرج إلى `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// تُعيد معامل UTF-8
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

`Extract::from_ctx` تُرجع نتيجة `Result` الخاصة بالحاوية؛ بينما تُرجع `Ctx::extract` `StatusErr`. كلا التحويلين يسمحان لدالة الأعمال باستخدام `?` لنقل الأخطاء مباشرة، سواء كانت تُرجع `Result<T>` أو `Result<T, BizErr>`.

## الواجهات

- `RpcHandler`: `writes_head` و`call`؛ الكود المُنشئ ينفذ التوجيه لكل مجموعة دوال.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`؛ تنفذ `Handler` ويمكن تثبيتها مباشرة على `Router::put` مع طبقات وسيطة إضافية مكدسة فوقها.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` و`Ext`: العقد الخاص بالمستخلصات المخصصة ونوع غلاف للدوال التجارية.
- `SetHeader`: تُضيف رؤوس الاستجابة وتُعيد تعيين رمز الحالة. `SetCookie`: تُضيف ملف تعريف ارتباط.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`، الذي يرسل إطار `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: رموز الحالة، وحاملات الأخطاء، وحالة المستخرج، والبدائل للنتائج.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, و`decode_frame_li`: ترميز/فك ترميز إطارات الاستجابة، حيث يستعير `FrameRef` المخزن المؤقت المصدر بدون نسخ.
- `CallLi` و`RpcCfg`: دفعة الطلبات مع حدود على عدد الاستدعاءات، والطول، وحجم جسم الطلب الخام.
