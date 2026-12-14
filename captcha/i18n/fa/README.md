[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![انگلیسی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![چینی ساده‌شده](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

استخراج‌کنندهٔ اعتبارنامهٔ تلاش مجدد کد تأیید برای [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

پس از آنکه فراخوانی وضعیت کد تأیید را برگرداند، مرورگر اعتبارنامهٔ تأیید را در سر `c` قرار می‌دهد و درخواست را دوباره ارسال می‌کند. استخراج‌کننده این سر را به `CaptchaToken` رمزگشایی می‌کند؛ بنابراین هستهٔ RPC نیازی ندارد این فیلد تجاری را بشناسد.

## ویژگی‌های اصلی

- سر `c` را به‌صورت base64url بدون پرکننده رمزگشایی می‌کند و پرکننده‌ها، کاراکترهای ناهمگون و بیت‌های پایانی غیرصفر را رد می‌کند.
- در صورت نبود این سر، یک نشانگر خالی استخراج می‌کند؛ اگر سر موجود باشد اما خالی یا نامعتبر باشد، `State::ArgsInvalid` را برمی‌گرداند و این دو حالت قابل تمایزند.
- وقتی اعتبارنامه‌ای وجود نداشته باشد، `require` مقدار `State::Captcha` را برمی‌گرداند؛ این خطا را می‌توان با `?` به هر نتیجهٔ تجاری تبدیل کرد.
- `CAPTCHA_HEADER` نام سر را در اختیار می‌گذارد تا برای `allow_header` در CORS و همچنین تست‌ها کاربرد داشته باشد.

## استفاده

مثال‌های زیر متناظر با `examples/captcha.rs` هستند.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// توزیع‌کنندهٔ نمایشی
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// تابع تجاری: استفاده از `?` برای عبور دادن اعتبارنامه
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

توزیع‌کنندهٔ تولیدشده اعتبارنامه را در قالب `Ext<CaptchaToken>` به تابع تجاری می‌دهد:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

هنگام نصب `hio_srv_mw::Cors`، از `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` برای مجوز دادن به سر درخواست‌های تلاش مجدد استفاده کنید.

## رابط

- `CaptchaToken`: شامل `from_head`، `none`، `as_ref`، `is_some` و `require`؛ همچنین `Extract` را پیاده‌سازی می‌کند.
- `CAPTCHA_HEADER`: نام سر درخواست.
