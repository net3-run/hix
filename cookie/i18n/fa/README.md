[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![انگلیسی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![چینی ساده‌شده](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

میان‌افزار کوکی دستگاه و استخراج‌کنندهٔ `DeviceId` در [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

دستگاه حتی بدون ورود به سیستم می‌تواند هویت تصادفی پایدار دریافت کند. میان‌افزار پیش از مسیریابی، هویت را تجزیه می‌کند؛ اگر تاریخ صدور از فاصلهٔ تمدید عبور کرده باشد، کوکی را دوباره ارسال می‌کند و نتیجه را در ویژگی‌های درخواست می‌نویسد تا استخراج‌کننده بتواند بخواند.

## ویژگی‌های اصلی

- فقط از یک کوکی `i` استفاده می‌شود؛ مقدار آن کدگذاری base64url بدون پرکنندهٔ شناسهٔ شانزده‌بایتی است که پس از آن تاریخ صدور سه‌بایتی پیوسته و بدون جداکننده. مقدار ثابت بیست‌وشش کاراکتر است. پیشوند شناسه هنگام تمدید بدون تغییر باقی می‌ماند و پروکسی لبه بر همین اساس دستگاه را به همان بک‌اند متصل نگه می‌دارد.
- در صورت فقدان یا نامعتبر بودن شناسه، با بایت‌های تصادفی جایگزین می‌شود. اگر تاریخ صدور گم یا آسیب‌دیده باشد، شناسه حفظ می‌شود و فقط ارسال مجدد فعال می‌گردد؛ آسیب بخش انتهایی هویت را از بین نمی‌برد.
- اعتبار کوکی چهارصد روز است و دارای `HttpOnly`، `Secure`، `Path=/` و `Partitioned`. درون فاصلهٔ تمدید، با استفاده مجدد سرآیندی در پاسخ نوشته نمی‌شود.
- سیاست دامنه از دامنهٔ اصلی خودکار، دامنهٔ ثابتِ تأییدشده و حالت فقط میزبان پشتیبانی می‌کند.
- `DeviceId` از `hio_api_core::Extract` پیاده‌سازی می‌کند و شناسه و پرچم‌ها را از طریق `Ctx::attr` می‌خواند؛ وقتی میان‌افزار متصل نباشد، هویت جدیدی تولید می‌کند و به کوکی مشتری اعتماد نمی‌کند.

## استفاده

مثال زیر متناظر با `examples/cookie.rs` است.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// توزیع‌کنندهٔ نمایشی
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

توزیع‌کنندهٔ تولیدشده مقدار را با `Ext<DeviceId>` به تابع کسب‌وکار می‌دهد و `Ext` آن را به استخراج‌کنندهٔ نهایی مرجع می‌کند:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## رابط‌ها

- `CookieI` دربرگیرندهٔ `new`، `with_name`، `with_domain`، `with_fixed_domain`، `with_renew_sec` و `with_tld_level`؛ `hio_srv::Layer` را پیاده‌سازی می‌کند.
- `CookieDomain` شامل `AUTO_TLD`، `HOST_ONLY` و `fixed`؛ هنگام نامعتبر بودن نام، `CookieErr::BadDomain` بازمی‌گرداند.
- `CookieErr` در صورت نامعتبر بودن نام یا دامنه، یا کمتر از ۲ برچسب در دامنهٔ اصلی خودکار.
- `DeviceId` شامل `bin`، `as_b64`، `is_new` و `is_renew`؛ `Extract` را پیاده‌سازی می‌کند.
- `DEVICE_ID_LEN` طول بایتی شناسهٔ خام.
