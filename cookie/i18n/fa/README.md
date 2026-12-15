[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

میدل‌ویر کوکی دستگاه و استخراج‌کننده `DeviceId` برای [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

یک دستگاه حتی بدون ورود به سیستم، یک شناسه تصادفی پایدار به دست می‌آورد. میدل‌ویر پیش از مسیریابی، شناسه را حل می‌کند، در صورتی‌که تاریخ صدور از بازه تجدید عبور کند، آن را دوباره صادر می‌کند و نتیجه را در ویژگی‌های درخواست می‌نویسد تا استخراج‌کننده بتواند آن را بخواند.

## ویژگی‌های اصلی

- از یک کوکی `i` استفاده می‌شود که مقدار آن کدگذاری base64url بدون پرکننده یک شناسه 16 بایتی است که پس از آن تاریخ صدور 3 بایتی پیوسته است، بدون هیچ جداکننده‌ای. مقدار همیشه 26 کاراکتر است؛ پیشوند شناسه هنگام تجدید بدون تغییر باقی می‌ماند، به‌طوری‌که پروکسی‌های لبه می‌توانند یک دستگاه را به همان بک‌اند متصل نگه دارند.
- شناسه گمشده یا نامعتبر با بایت‌های تصادفی جایگزین می‌شود. تاریخ صدور گمشده یا خراب، شناسه را حفظ می‌کند و صرفاً صدور مجدد را تحریک می‌کند؛ خرابی در انتهای داده باعث از دست رفتن شناسه نمی‌شود.
- این کوکی دارای دوره اعتبار 400 روزه با `HttpOnly`، `Secure`، `Path=/` و `Partitioned` است. درون بازه تجدید بدون نوشتن سره‌های پاسخ مجدداً استفاده می‌شود.
- سیاست دامنه از eTLD+1 خودکار، دامنه ثابت تأییدشده و فقط‌میزبان (host-only) پشتیبانی می‌کند.
- `DeviceId` تابع `hio_api_core::Extract` را پیاده‌سازی می‌کند و شناسه و پرچم‌ها را از طریق `Ctx::attr` می‌خواند؛ در صورتی‌که میدل‌ویر نصب نشده باشد، شناسه جدیدی تولید می‌شود و کوکی‌های ارسالی توسط کلاینت قابل اعتماد فرض نمی‌شوند.

## استفاده

نمونه زیر متناظر با `examples/cookie.rs` است.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// نمونه توزیع‌کننده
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

Dispatcher تولیدشده مقدار را از طریق `Ext<DeviceId>` به تابع کسب‌وکار منتقل می‌کند؛ `Ext` به استخراج‌کننده اشاره می‌کند:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` و `with_tld_level`؛ `hio_srv::Layer` را پیاده‌سازی می‌کند.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` و `fixed`؛ در صورت نامعتبر بودن نام، `CookieErr::BadDomain` را برمی‌گرداند.
- `CookieErr`: زمانی ایجاد می‌شود که نام یا دامنه نامعتبر باشد، یا eTLD+1 خودکار کمتر از 2 برچسب داشته باشد.
- `DeviceId`: `bin`, `as_b64`, `is_new` و `is_renew`؛ `Extract` را پیاده‌سازی می‌کند.
- `DEVICE_ID_LEN`: طول بایتی شناسه خام.
