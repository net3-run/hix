# hio_api_core

نواة RPC للمعالجة الدفعية المتدفقة مبنية على وقت تشغيل hio أحادي النواة مع [icode](https://atomgit.com/i18n-site/rs/tree/main/icode)، وتعمل فوق [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

يحمل كل طلب PUT دفعةً من استدعاءات مشفرة بـ icode. ينفذ الخادم جميع الاستدعاءات الفرعية بالتوازي على النواة التي تقبل الاتصال، ويكتب النتائج في تدفق استجابة مقسّم إلى إطارات صريحة وفقًا لترتيب اكتمالها؛ كما يمكن للاستدعاء الواحد الاستمرار في دفع البيانات. إذا احتوت الدفعة على استدعاء لكتابة ترويسة الاستجابة، تُحتجز الترويسة حتى انتهاء آخر استدعاء لكتابة الترويسة ثم تُرسل دفعةً واحدة.

## الميزات الأساسية

- جسم الطلب من نوع `CallLi`، حيث تُدرج القائمة المتوازية لكل استدعاء: رقم التسلسل، رقم الدالة، والوسائط المدخلة المشفرة بـ icode. عند فك الترميز، يتم التحقق من تطابق الأطوال، وأن يكون رقم تسلسل الاستدعاء غير صفري وغير مكرر، وكذلك من حد عدد الدفعات والحد الأقصى بالبايتات. تُرفض أجسام الطلبات المتجاوزة لهذه الحدود قبل تخصيص الذاكرة لفك ترميز القائمة.
- يستخدم تدفق الاستجابة داخل جسم HTTP المقسّم إطارات صريحة `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`، حيث يبدأ رقم تسلسل الاستدعاء من 1 وتُحتفظ القيمة 0 لأخطاء البروتوكول على مستوى الدفعة؛ لا يعتمد التحليل على حدود تقسيم الحزم في طبقة النقل. تُستخدم الأعداد الصحيحة متغيرة الطول بصيغة LEB128 المدمجة، ويُرفض أي ترميز يتجاوز عرض العدد الصحيح أو يستخدم بايتات زائدة (أي غير الترميز الأدنى) باعتباره خطأً في البروتوكول.
- يستعير تحليل الإطارات المخزن المؤقت للاستجابة مباشرة دون نسخ الحمولة، ويمكن للمستدعي قراءة الإطارات تباعًا حسب وصولها. عند فشل فك الترميز، لا يتحرك مؤشر المستدعي.
- تغطي رموز الحالة: النجاح، عنصر التدفق، نهاية التدفق، الخطأ التجاري، رمز التحقق، عدم تسجيل الدخول، عدم الصلاحية، تقييد المعدل، غياب الدالة، خطأ الوسائط المدخلة، تجاوز حد الدفعة، الخطأ الداخلي، وخطأ البرمجيات الوسيطة.
- يميّز نموذج الأخطاء بين حالة الإطار والأخطاء التجارية قوية النوع؛ يمكن تحويل الأخطاء التجارية تلقائيًا باستخدام `?`، ويمكن إرجاع رموز الحالة مباشرة أو مع حمولة مشفرة، كما يمكن تحويل الحالة التي تُرجعها أداة الاستخراج إلى أي نوع من الأخطاء التجارية.
- تتشارك الاستدعاءات الفرعية المتوازية ضمن الدفعة نفسها سياق الطلب. تُخزَّن أدوات الاستخراج المخصصة مؤقتًا حسب النوع؛ عند استخراج عدة استدعاءات فرعية للنفس النوع في آنٍ واحد، يُنفَّذ `from_ctx` مرةً واحدة فقط بينما تنتظر البقية وتُعيد استخدام النتيجة. يُعاد استخدام النتيجة حتى عند الفشل، وعند إلغاء مهمة الاستخراج يتلقى المنتظرون خطأً بدلًا من البقاء معلقين.
- يُعرض `Ctx::attr` خصائص الطلب المثبتة بواسطة البرمجيات الوسيطة، مما يتيح لتنفيذات `Extract` الخارجية قراءة هذه الخصائص دون حاجة النواة إلى معرفة أي حقول تجارية. تُخزَّن ملفات تعريف الارتباط الخاصة بالأجهزة ورموز التحقق وعناوين IP للعملاء الموثوقين في [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie) و[hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) و[hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) على التوالي.
- تُعلَّم حواجز كتابة الترويسة بالتوقيع المحدد وقت الترجمة: إذا لم تتضمن الدفعة استدعاءً لكتابة الترويسة، تُرسل ترويسة الاستجابة فورًا؛ أما إذا تضمنت، تُنفَّذ جميع الاستدعاءات الفرعية بالتوازي أولًا، وتُخزَّن إطارات نتائج الاستدعاءات العادية مؤقتًا، ثم عند انتهاء آخر استدعاء لكتابة الترويسة تُدمج ترويسة الاستجابة وتُرسل دفعةً واحدة. تُسَوَّى الحاجز بواسطة `Drop` الخاص بمُرسل الاستدعاء، بحيث تظل ترويسة الاستجابة قابلة للإرسال حتى لو حدث panic أو أُلغي استدعاء كتابة الترويسة.
- يُغلق الاستدعاء بعد إطار الإنهاء، وتُتجاهل أي إرسال مكرر لاحق.
- ترسل واجهة التدفق على الخادم العناصر باستمرار عبر `StreamTx`؛ وعند انقطاع العميل وإغلاق القناة الأساسية، تُرجع عملية الإرسال خطأً فورًا مما يتيح لمهام العمل الخروج.
- تُدار جميع الحالات باستخدام `Rc` و`Cell` و`RefCell` دون إدخال أقفال عبر النوى أو عمليات ذرية أو futures مغلفة.

## الاستخدام

يتوافق المثال التالي مع `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// عرض توضيحي للموزّع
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

// استخراج المستخدم المسجَّل مرةً واحدة لكل دفعة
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

// عرض توضيحي للأخطاء التجارية
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// دالة تجارية: تنقل `?` حالة أداة الاستخراج إلى `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// إعادة إرسال معامل UTF-8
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

تُرجع `Extract::from_ctx` نوع `Result` الخاص بالحزمة، بينما تُرجع `Ctx::extract` نوع `StatusErr`. يتيح هذان التحويلان للدوال التجارية استخدام `?` مباشرةً لتمرير النتائج سواء كانت من نوع `Result<T>` أو `Result<T, BizErr>`.

## الواجهات

- `RpcHandler`: تضم `writes_head` و`call`، ويتولى الكود المُولَّد تنفيذ توزيع كل مجموعة من الدوال.
- `RpcService`: تضم `new` و`with_cfg` و`with_batch_limit`؛ تنفّذ `Handler` ويمكن تثبيتها مباشرةً في `Router::put` مع إمكانية إضافة طبقات برمجيات وسيطة.
- `Ctx`: تضم `peer` و`ip` و`attr` و`attr_li` و`method` و`method_str` و`version` و`path` و`target` و`query` و`head` و`header` و`body` و`extract`.
- `Extract` و`Ext`: عقد أدوات الاستخراج المخصصة والأنواع المغلفة للدوال التجارية.
- `SetHeader`: إضافة ترويسات إلى الاستجابة وإعادة تعيين رمز الحالة. `SetCookie`: إضافة ملفات تعريف ارتباط.
- `FrameTx`: تضم `send_state` و`send_status` و`ok` و`reply` و`reply_stream` و`stream_tx`.
- `StreamTx`: تضم `send` لإرسال إطارات `StreamItem`.
- `State` و`ApiErr` و`StatusErr` و`Result`: تُستخدم لرموز الحالة وحاملات الأخطاء وحالات أدوات الاستخراج والبدائل الخاصة بالنتائج.
- `Frame` و`FrameRef` و`FrameReader` و`FrameErr` و`decode_frame_li`: ترميز وفك ترميز إطارات الاستجابة، حيث يستعير `FrameRef` المخزن المؤقت المصدر دون نسخ.
- `CallLi` و`RpcCfg`: دفعات الطلبات وإعدادات RPC بما في ذلك العدد والطول والحد الأقصى لحجم جسم الطلب الأصلي.
