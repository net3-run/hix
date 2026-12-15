[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngilizce](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Basitleştirilmiş Çince](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Captcha yeniden deneme kimlik bilgisi çıkarıcısı, [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) için.

Bir çağrı captcha durumu döndürdüğünde tarayıcı, `c` başlığındaki doğrulama kimlik bilgisiyle yeniden dener. Çıkarıcı bu başlığı bir `CaptchaToken` olarak çözer, böylece RPC çekirdeğinin bu iş alanından haberi olmaz.

## Temel Özellikler

- `c` başlığını eklenmemiş base64url olarak çözer; dolgu, yabancı karakter ve sıfır olmayan bit sonluğunu reddeder.
- Başlık yoksa çıkarma işlemi bir 'yok' işareti üretir; başlık mevcut ama boş veya biçimsizse `State::ArgsInvalid` döndürür — iki durum ayırt edilebilir.
- `require`, kimlik bilgisi yoksa `State::Captcha` döndürür; bu durum hatası `?` ile herhangi bir iş sonucuna dönüştürülebilir.
- `CAPTCHA_HEADER`, CORS `allow_header` ve testlerde kullanılabilecek başlık adını sağlar.

## Kullanım

Aşağıdaki örnekler `examples/captcha.rs` dosyasıyla eşleşmektedir.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo dağıtıcı
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// İşlev: kimlik bilgisini `?` ile aktar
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

Oluşturulan dağıtıcı, kimlik bilgisini `Ext<CaptchaToken>` üzerinden işlevine iletir:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`'i takarken, yeniden deneme istek başlığını izin vermek için `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` kullanın.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ve `require`; `Extract` uygulamasını gerçekleştirir.
- `CAPTCHA_HEADER`: istek başlığı adı.
