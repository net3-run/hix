[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![انگلیسی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![چینی ساده‌شده](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

استخراج‌کنندهٔ اعتبارنامهٔ تلاش مجدد کپچا برای [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

پس از آنکه یک فراخوانی وضعیت کپچا را برمی‌گرداند، مرورگر با اعتبارنامهٔ تأیید در هدر `c` تلاش مجدد می‌کند. استخراج‌کنندهٔ آن هدر را به یک `CaptchaToken` رمزگشایی می‌کند، بنابراین هستهٔ RPC به این میدان کسب‌وکار آگاهی ندارد.

## ویژگی‌های اصلی

- هدر `c` را به‌عنوان base64url بدون پرش رمزگشایی می‌کند؛ پرش، کاراکترهای بیگانه و بیت‌های انتهایی غیرصفر را رد می‌کند.
- هنگام غیاب هدر، استخراج نشانگر «هیچ» تولید می‌کند؛ هنگام حضور هدر به‌صورت خالی یا ناسازگار، `State::ArgsInvalid` برمی‌گرداند — این دو حالت قابل تمایزند.
- `require` در صورت غیاب اعتبارنامه، `State::Captcha` برمی‌گرداند؛ این خطای وضعیت می‌تواند از طریق `?` به هر نتیجهٔ کسب‌وکاری تبدیل شود.
- `CAPTCHA_HEADER` نام هدر را برای استفاده با `allow_header` CORS و در تست‌ها فراهم می‌کند.

## استفاده

نمونه‌های زیر متناظر با `examples/captcha.rs` است.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// دیسپچر نمونه
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// تابع کسب‌وکار: عبور اعتبارنامه از طریق `?`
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

دیسپچر تولیدشده، اعتبارنامه را از طریق `Ext<CaptchaToken>` به تابع کسب‌وکار می‌رساند:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

هنگام نصب `hio_srv_mw::Cors`، از `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` برای مجاز‌سازی هدر درخواست تکراری استفاده کنید.

## API

- `CaptchaToken`: `from_head`، `none`، `as_ref`، `is_some` و `require`؛ پیاده‌سازی‌کننده `Extract`.
- `CAPTCHA_HEADER`: نام هدر درخواست.
