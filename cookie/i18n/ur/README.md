[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![لائسنس](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![انگریزی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![آسان چینی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) کے لیے ڈیوائس کوکی مڈل ویئر اور `DeviceId` ایکسٹریکٹر۔

لاگ اِن کیے بغیر بھی ڈیوائس کو ایک مستحکم، تصادفی شناخت مل جاتی ہے۔ مڈل ویئر روٹنگ سے پہلے شناخت کا تعین کرتا ہے، تاریخِ اجرا تجدید کے وقفے سے آگے نکل جائے تو اسے دوبارہ جاری کرتا ہے، اور نتیجہ درخواست کی خصوصیات میں لکھ دیتا ہے تاکہ ایکسٹریکٹر اسے پڑھ سکے۔

## بنیادی خصوصیات

- صرف ایک `i` کوکی استعمال ہوتی ہے، جس کی قدر 16 بائٹ کے شناخت کنندہ کی بغیر پیڈنگ والی base64url انکوڈنگ اور اس کے فوراً بعد 3 بائٹ کی تاریخِ اجرا پر مشتمل ہوتی ہے، اور اس میں کوئی جداکار نہیں ہوتا۔ یہ قدر ہمیشہ 26 حروف کی ہوتی ہے؛ تجدید کے موقع پر شناخت کنندہ کا ابتدائی حصہ تبدیل نہیں ہوتا، جس سے ایج پراکسیز کسی ڈیوائس کو ایک ہی بیک اینڈ سے باندھ سکتی ہیں۔
- غائب یا غلط شناخت کنندہ کو تصادفی بائٹس سے بدل دیا جاتا ہے۔ تاریخِ اجرا غائب یا خراب ہو تو شناخت کنندہ برقرار رہتا ہے اور صرف دوبارہ اجرا شروع ہوتا ہے؛ آخری حصے کی خرابی سے شناخت ضائع نہیں ہوتی۔
- کوکی کی مدتِ اعتبار 400 دن ہے، اور اس میں `HttpOnly`، `Secure`، `Path=/`، اور `Partitioned` شامل ہیں۔ تجدید کے وقفے کے دوران اسے جوابی ہیڈرز لکھے بغیر دوبارہ استعمال کیا جاتا ہے۔
- ڈومین پالیسی خودکار eTLD+1، توثیق شدہ مستقل ڈومین، اور ہوسٹ تک محدود اختیار کی تائید کرتی ہے۔
- `DeviceId`، `hio_api_core::Extract` کو نافذ کرتا ہے اور `Ctx::attr` کے ذریعے شناخت کنندہ اور فلیگز پڑھتا ہے؛ جب مڈل ویئر منسلک نہ ہو تو نئی شناخت تیار کی جاتی ہے اور کلائنٹ کی دی گئی کوکیز پر اعتماد نہیں کیا جاتا۔

## استعمال

مندرجہ ذیل مثال `examples/cookie.rs` سے مطابقت رکھتی ہے۔

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ڈیمو ڈسپیچر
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
      .put("آر پی سی", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

تیار کردہ ڈسپاچر قدر کو کاروباری فنکشن کو `Ext<DeviceId>` کے ذریعے منتقل کرتا ہے؛ `Ext` ایکسٹریکٹر کو ڈیریفرنس کرتا ہے:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, اور `with_tld_level`; `hio_srv::Layer` کو نفاذ کرتا ہے۔
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, اور `fixed`; نام نامعتبر ہو تو `CookieErr::BadDomain` واپس کرتا ہے۔
- `CookieErr`: نام یا ڈومین نامعتبر ہونے، یا خودکار eTLD+1 میں 2 سے کم لیبلز ہونے پر اُٹھایا جاتا ہے۔
- `DeviceId`: `bin`, `as_b64`, `is_new`, اور `is_renew`; `Extract` کو نفاذ کرتا ہے۔
- `DEVICE_ID_LEN`: خام شناخت کنندہ کی بائٹ لمبائی۔
