[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![الإنجليزية](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![الصينية المبسطة](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

مستخرج بيانات اعتماد إعادة المحاولة لرمز التحقق في [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

بعد أن تُرجع الاستدعاءات حالة رمز التحقق، يضع المتصفح بيانات الاعتماد في رأس `c` لإعادة المحاولة. يترجم المستخرج هذا الرأس إلى `CaptchaToken`، دون حاجة نواة RPC إلى معرفة هذا الحقل.

## الميزات الأساسية

- يترجم رأس `c` بتقنية base64url دون حشو، ويرفض الحروف غير القياسية والبتات النهائية غير الصفرية.
- عند غياب الرأس تكون النتيجة علامة فارغة؛ وعند وجوده فارغًا أو غير صالح يُرجع `State::ArgsInvalid`. يمكن التمييز بين الحالتين.
- تُرجع `require` الحالة `State::Captcha` عند غياب بيانات الاعتماد، ويمكن تحويل هذا الخطأ إلى أي نتيجة خاصة بالعملية باستخدام `?`.
- يحدّد `CAPTCHA_HEADER` اسم الرأس، مما يسهّل استخدامه مع `allow_header` في CORS وفي الاختبارات.

## الاستخدام

تتوافق الأمثلة التالية مع `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// موزّع تجريبي
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// دالة العملية: تمرير بيانات الاعتماد شفافةً باستخدام `?`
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

يسلّم الموزّع المُنشئ بيانات الاعتماد إلى دالة العملية عبر `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

عند تثبيت `hio_srv_mw::Cors`، استخدم `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` للسماح برأس إعادة المحاولة.

## الواجهة

- `CaptchaToken`: `from_head` و`none` و`as_ref` و`is_some` و`require`؛ تنفّذ `Extract`.
- `CAPTCHA_HEADER`: اسم رأس الطلب.
