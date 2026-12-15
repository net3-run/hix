[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

الوسيط الخاص بكوكي الجهاز وأداة استخلاص `DeviceId` لـ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)

يحصل الجهاز على هوية عشوائية مستقرة حتى بدون تسجيل الدخول. يقوم الوسيط بحل الهوية قبل التوجيه، ويعيد إصدارها عندما يتجاوز تاريخ الإصدار فترة التجديد، ويكتب النتيجة في سمات الطلب لقراءتها بواسطة أداة الاستخلاص.

## الميزات الأساسية

- يُستخدم كوكي واحد `i`، بقيمة ترميز base64url غير محشوة لمعرّف بحجم 16 بايت متبوعًا بتاريخ إصدار بحجم 3 بايت، بدون فاصل. القيمة دائمًا 26 حرفًا؛ يظل بادئة المعرّف دون تغيير عند التجديد، مما يسمح لوكلاء الحافة بتثبيت الجهاز على نفس الخلفية.
- يُستبدل المعرّف المفقود أو غير الصالح ببايتات عشوائية. يحافظ تاريخ الإصدار المفقود أو المتلف على المعرّف ويطلق فقط إعادة الإصدار؛ التلف في الذيل لا يفقد الهوية.
- يتمتع الكوكي بفترة صلاحية 400 يوم مع `HttpOnly` و`Secure` و`Path=/` و`Partitioned`. خلال فترة التجديد، يُعاد استخدامه دون كتابة رؤوس الاستجابة.
- تدعم سياسة النطاق تلقائيًا eTLD+1، ونطاقًا ثابتًا مُتحققًا منه، ونطاقًا مخصصًا للمضيف فقط.
- تُنفذ `DeviceId` واجهة `hio_api_core::Extract`، وتقرأ المعرّف والعلامات عبر `Ctx::attr`؛ عندما لا يتم تثبيت الوسيط، يتم إنشاء هوية جديدة ولا تُوثق الكوكيات التي يقدمها العميل.

## الاستخدام

يتوافق المثال التالي مع `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// مُوزِّع تجريبي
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

يمرر الموزِّع المُنشأ القيمة إلى الوظيفة التجارية عبر `Ext<DeviceId>`؛ حيث يتم فك مرجع `Ext` إلى المستخرج:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, و`with_tld_level`؛ تنفذ `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, و`fixed`؛ تُرجع `CookieErr::BadDomain` عندما يكون الاسم غير صالح.
- `CookieErr`: تُثار عندما يكون الاسم أو النطاق غير صالح، أو عندما يحتوي eTLD+1 التلقائي على أقل من علامتين.
- `DeviceId`: `bin`, `as_b64`, `is_new`, و`is_renew`؛ تنفذ `Extract`.
- `DEVICE_ID_LEN`: طول المعرّف الخام بالبايتات.
