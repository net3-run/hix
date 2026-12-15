[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) کے لیے کیپچا دوبارہ کوشش کے تصدیقی اہل کا استخراج کنندہ۔

جب کوئی کال کیپچا کی حالت واپس کرتی ہے تو براؤزر `c` ہیڈر میں موجود تصدیقی اہل کے ساتھ دوبارہ کوشش کرتا ہے۔ استخراج کنندہ اس ہیڈر کو ڈیکوڈ کرکے ایک `CaptchaToken` میں تبدیل کرتا ہے، اس لیے RPC کرنل کو اس کاروباری شعبے کی آگاہی کی ضرورت نہیں ہوتی۔

## بنیادی خصوصیات

- `c` ہیڈر کو بغیر پَیڈنگ والے base64url کے طور پر ڈیکوڈ کرتا ہے، اور پَیڈنگ، غیر متعلقہ حروف، اور غیر صفر اختتامی بٹس کو مسترد کرتا ہے۔
- جب ہیڈر موجود نہ ہو تو استخراج ایک خالی نشان واپس کرتی ہے؛ جب ہیڈر موجود ہو مگر خالی یا غلط ساخت کا ہو تو `State::ArgsInvalid` واپس کرتا ہے — دونوں صورتیں ایک دوسرے سے الگ کی جا سکتی ہیں۔
- جب کوئی تصدیقی اہل موجود نہ ہو تو `require` فنکشن `State::Captcha` واپس کرتا ہے؛ اس حالت کی غلطی کو `?` کے ذریعے کسی بھی کاروباری نتیجے میں تبدیل کیا جا سکتا ہے۔
- `CAPTCHA_HEADER` CORS کے `allow_header` اور ٹیسٹس میں استعمال کے لیے ہیڈر کا نام فراہم کرتا ہے۔

## استعمال

ذیل کی مثالیں `examples/captcha.rs` سے مطابقت رکھتی ہیں۔

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ڈیمو ڈسپیچر
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// کاروباری فنکشن: `?` کے ذریعے تصدیقی اہل کو آگے بھجوایں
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

تیار کردہ ڈسپیچر تصدیقی اہل کو `Ext<CaptchaToken>` کے ذریعے کاروباری فنکشن تک پہنچاتا ہے:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` کا ماؤنٹ کرنے پر، ریٹرائی ریکویسٹ ہیڈر کی اجازت دینے کے لیے `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` استعمال کریں۔

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` اور `require`; `Extract` کو عملی شکل دیتا ہے۔
- `CAPTCHA_HEADER`: ریکویسٹ ہیڈر کا نام۔
