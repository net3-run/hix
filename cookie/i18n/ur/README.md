[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![انگریزی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![سادہ چینی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) کا ڈیوائس کوکی مڈل ویئر اور `DeviceId` اخذ کنندہ۔

ڈیوائس بغیر لاگ اِن کے بھی ایک مستحکم تصادفی شناخت حاصل کر سکتی ہے۔ مڈل ویئر روٹنگ سے پہلے شناخت تحلیل کرتا ہے، جب جاری ہونے کی تاریخ تجدید کے وقفے سے آگے نکل جائے تو دوبارہ بھیجتا ہے، اور نتیجہ کو درخواست کی خصوصیات میں لکھتا ہے تاکہ اخذ کنندہ اسے پڑھ سکے۔

## بنیادی خصوصیات

- صرف ایک `i` کوکی استعمال ہوتی ہے، جس کی قدر سولہ بائٹس کی شناخت کے بے پیڈنگ base64url انکوڈنگ کے بعد تین بائٹس کی جاری ہونے کی تاریخ کے ساتھ آتی ہے، کوئی علیحدہ کنٹرول نہیں۔ قدر مستقل طور پر چھبیس کرداروں پر مشتمل ہوتی ہے؛ تجدید کے وقت شناختی پیشگی حصہ بدستور رہتا ہے، جس کی بدولت ایج پراکسی ایک ڈیوائس کو اسی بیک اینڈ سے منسلک رکھتی ہے۔
- شناخت غائب یا غیر قانونی ہو تو اسے تصادفی بائٹس سے بدل دیا جاتا ہے۔ جاری ہونے کی تاریخ غائب یا خراب ہو تو شناخت برقرار رہتی ہے اور صرف دوبارہ ارسال کا عمل شروع ہوتا ہے؛ آخری حصے کی خرابی سے شناخت ضائع نہیں ہوتی۔
- کوکی کی مدتِ اعتبار چار سو دن ہے، اور اس کے ساتھ `HttpOnly`، `Secure`، `Path=/` اور `Partitioned` شامل ہیں۔ تجدید کے وقفے کے دوران دوبارہ استعمال کرنے سے جواب کے ہیڈر میں کوئی تحریر شامل نہیں ہوتی۔
- ڈومین پالیسی خودکار مرکزی ڈومین، تصدیق شدہ مقررہ ڈومین اور صرف ہوسٹ کے اختیارات کی حمایت کرتی ہے۔
- `DeviceId`، `hio_api_core::Extract` کو نافذ کرتا ہے اور `Ctx::attr` کے ذریعے شناخت اور نشان پڑھتا ہے؛ اگر مڈل ویئر منسلک نہ ہو تو نئی شناخت بناتا ہے اور کلائنٹ کی کوکی پر اعتبار نہیں کرتا۔

## استعمال

درج ذیل مثال `examples/cookie.rs` سے مطابقت رکھتی ہے۔

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ڈسپیچر کی نمائش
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

تیار کردہ ڈسپیچر `Ext<DeviceId>` کے ذریعے قدر کو کاروباری فنکشن کو منتقل کرتا ہے، اور `Ext` اسے اخذ کنندہ تک ڈی ریفرنس کر کے پہنچاتا ہے:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## انٹرفیس

- `CookieI`: `new`، `with_name`، `with_domain`، `with_fixed_domain`، `with_renew_sec` اور `with_tld_level`؛ `hio_srv::Layer` کو نافذ کرتا ہے۔
- `CookieDomain`: `AUTO_TLD`، `HOST_ONLY` اور `fixed`؛ نام غیر قانونی ہو تو `CookieErr::BadDomain` واپس کرتا ہے۔
- `CookieErr`: نام یا ڈومین غیر قانونی ہو، یا خودکار مرکزی ڈومین کے لیبلوں کی تعداد 2 سے کم ہو۔
- `DeviceId`: `bin`، `as_b64`، `is_new` اور `is_renew`؛ `Extract` کو نافذ کرتا ہے۔
- `DEVICE_ID_LEN`: اصل شناخت کی بائٹس میں لمبائی۔
