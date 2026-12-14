[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![الصينية المبسطة](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

برنامج وسيط ملفات تعريف الارتباط للأجهزة في [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ومستخرج `DeviceId`.

يمكن للجهاز الحصول على هوية عشوائية مستقرة حتى دون تسجيل الدخول. يقوم البرنامج الوسيط بتحليل الهوية قبل التوجيه، ويعيد إرسالها عندما يتجاوز تاريخ الإصدار فترة التجديد، ثم يكتب النتيجة في سمات الطلب ليقرأها المستخرج.

## الميزات الأساسية

- يستخدم ملف تعريف ارتباط واحد فقط باسم `i`، قيمة مشفّرة بتنسيق base64url بدون حشو وتتضمن معرّفًا من ستة عشر بايت متبوعًا بتاريخ إصدار من ثلاثة بايتات، من دون أي فواصل. يبلغ طول القيمة ستةً وعشرين حرفًا دائمًا، وتبقى بادئة المعرّف ثابتة عند التجديد، ما يتيح لوكيل الحافة ربط جهازٍ واحد بخادم خلفي ثابت.
- عند غياب المعرّف أو عدم صحته يُستبدل ببايتات عشوائية. وعند غياب تاريخ الإصدار أو تلفه يُحتفظ بالمعرّف مع الاكتفاء بإعادة الإرسال، فلا يُفقد التعريف بسبب تلف الجزء الأخير.
- تبلغ صلاحية ملف تعريف الارتباط أربعمائة يوم، ويحمل السمات `HttpOnly` و`Secure` و`Path=/` و`Partitioned`. ولا يُكتب في رأس الاستجابة عند إعادة الاستخدام ضمن فترة التجديد.
- تدعم سياسة النطاق النطاق الرئيسي التلقائي والنطاق الثابت المُتحقَّق منه وحالة المضيف فقط.
- ينفّذ `DeviceId` الواجهة `hio_api_core::Extract` ويقرأ المعرّف والعلامات عبر `Ctx::attr`؛ وعند عدم تثبيت البرنامج الوسيط يُنشئ هوية جديدة ولا يثق بملفات تعريف الارتباط المرسلة من العميل.

## الاستخدام

يتوافق المثال التالي مع `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// موزِّع تجريبي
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

يسلّم الموزِّع المُنشئ القيمة إلى دالة العمل عبر `Ext<DeviceId>`، حيث يُرجع `Ext` إشارة إلى المستخرج:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## الواجهات

- `CookieI`: تضم `new` و`with_name` و`with_domain` و`with_fixed_domain` و`with_renew_sec` و`with_tld_level`؛ وتنفّذ `hio_srv::Layer`.
- `CookieDomain`: تضم `AUTO_TLD` و`HOST_ONLY` و`fixed`؛ وتُرجع `CookieErr::BadDomain` عند عدم صحة الاسم.
- `CookieErr`: تُستخدم عندما يكون الاسم أو النطاق غير صالح، أو عندما يكون عدد وسوم النطاق الرئيسي التلقائي أقل من 2.
- `DeviceId`: تضم `bin` و`as_b64` و`is_new` و`is_renew`؛ وتنفّذ `Extract`.
- `DEVICE_ID_LEN`: عدد بايتات المعرّف الأصلي.
