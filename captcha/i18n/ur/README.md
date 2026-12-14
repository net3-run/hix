[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![انگریزی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![سادہ چینی](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) کا کیپچا دوبارہ کوشش کے تصدیقی اثبات اخذ کرنے والا۔

کال کے ذریعے کیپچا کی حالت واپس ملنے کے بعد، براؤزر تصدیقی اثبات کو `c` ہیڈر میں رکھ کر دوبارہ کوشش کرتا ہے۔ اخذ کنندہ اس ہیڈر کو `CaptchaToken` میں ڈیکوڈ کرتا ہے، اس لیے RPC کرنل کو اس کاروباری فیلڈ کو جاننے کی ضرورت نہیں ہوتی۔

## بنیادی خصوصیات

- `c` ہیڈر کو بغیر پَیڈنگ کے base64url کے مطابق ڈیکوڈ کرتا ہے، اور پَیڈنگ، غیر مطابقتی کرداروں اور غیر صفر اختتامی بِٹس کو مسترد کرتا ہے۔
- اگر یہ ہیڈر موجود نہ ہو تو خالی نشان اخذ کیا جاتا ہے؛ اگر ہیڈر موجود ہو مگر خالی یا غیر قانونی ہو تو `State::ArgsInvalid` واپس کیا جاتا ہے، یوں دونوں صورتوں میں فرق کیا جا سکتا ہے۔
- کریڈینشلز نہ ہونے کی صورت میں `require`، `State::Captcha` واپس کرتا ہے؛ اس حالت کی غلطی کو `?` کے ذریعے کسی بھی کاروباری نتیجے میں تبدیل کیا جا سکتا ہے۔
- `CAPTCHA_HEADER` ہیڈر کا نام فراہم کرتا ہے، جو CORS کے `allow_header` اور ٹیسٹنگ کے لیے موزوں ہے۔

## استعمال

درج ذیل مثال `examples/captcha.rs` سے مطابقت رکھتی ہے۔

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// تقسیم کنندہ کا مظاہرہ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// کاروباری فنکشن: `?` کے ذریعے تصدیقی اثبات کو آگے بھجیں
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

تیار شدہ تقسیم کنندہ تصدیقی اثبات کو `Ext<CaptchaToken>` کے ذریعے کاروباری فنکشن کو دیتا ہے:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` لگانے پر دوبارہ کوشش کے درخواست ہیڈر کو اجازت دینے کے لیے `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` استعمال کریں۔

## انٹرفیس

- `CaptchaToken`: `from_head`، `none`، `as_ref`، `is_some` اور `require`؛ `Extract` کو نافذ کرتا ہے۔
- `CAPTCHA_HEADER`: درخواست ہیڈر کا نام۔
