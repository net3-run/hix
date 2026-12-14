[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngilizce](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Basitleştirilmiş Çince](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) doğrulama kodu yeniden deneme kimlik bilgisi çıkarıcısı.

Çağrı doğrulama kodu durumunu döndürdükten sonra tarayıcı, doğrulama kimlik bilgilerini `c` başlığına yerleştirerek yeniden dener. Çıkarıcı bu başlığı `CaptchaToken` olarak çözer; RPC çekirdeğinin bu iş alanı alanını tanımasına gerek yoktur.

## Temel Özellikler

- `c` başlığını eklemesiz base64url biçiminde çözer; ekleme karakterlerini, yabancı karakterleri ve sıfır olmayan son bitleri reddeder.
- Başlık eksikse boş bir belirteç çıkarır; başlık mevcut ancak boş veya geçersizse `State::ArgsInvalid` döndürür, bu iki durum ayırt edilebilir.
- `require`, kimlik bilgisi olmadığında `State::Captcha` döndürür; bu durum hatası `?` ile herhangi bir iş alanı sonucuna dönüştürülebilir.
- `CAPTCHA_HEADER`, başlık adını sağlar; CORS `allow_header` ayarı ve testlerde kullanımı kolaylaştırır.

## Kullanım

Aşağıdaki örnek `examples/captcha.rs` dosyasına karşılık gelir.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dağıtıcı gösterimi
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// İş alanı fonksiyonu: Kimlik bilgilerini `?` ile şeffaf biçimde iletir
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

Oluşturulan dağıtıcı, kimlik bilgilerini `Ext<CaptchaToken>` üzerinden iş alanı fonksiyonuna iletir:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` bileşenini bağlarken, yeniden deneme isteği başlığını izin vermek için `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` kullanın.

## Arayüz

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ve `require`; `Extract` arayüzünü uygular.
- `CAPTCHA_HEADER`: İstek başlığı adı.
