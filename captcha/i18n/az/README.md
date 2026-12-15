[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Captcha təkrar cəhd üçün inandırım sənədi çıxarıcısı [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Müraciət captcha statusunu qaytarandan sonra, brauzer `c` başlığında inandırım sənədini istifadə edərək təkrar cəhd edir. Çıxarıcı həmin başlığı `CaptchaToken`-a dekodlaşdırır, beləliklə RPC kerneli bu biznes sahəsindən xəbərdar olmağa ehtiyac duymur.

## Əsas funksiyalar

- `c` başlığını yaddaşsız base64url kimi dekodlaşdırır; yaddaşı, xarici simvolları və sıfır olmayan son bitləri rədd edir.
- Başlıq mövcud olmadıqda, çıxarılma heç nə işarəsini verir; başlıq mövcud, amma boş və ya düzgün formatda deyilsə, `State::ArgsInvalid` qaytarır — hər iki halı fərqləndirmək mümkündür.
- `require` inandırım sənədi olmadıqda `State::Captcha` qaytarır; bu status səhvini `?` vasitəsilə istənilən biznes nəticəsinə çevirmək olar.
- `CAPTCHA_HEADER` CORS `allow_header` və testlərdə istifadə üçün başlıq adını təmin edir.

## İstifadə

Aşağıdakı nümunələr `examples/captcha.rs`-a uyğundur.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo yönləndirici
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Biznes funksiyası: inandırım sənədini `?` vasitəsilə keçirmək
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

Yaratılan yönləndirici inandırım sənədini `Ext<CaptchaToken>` vasitəsilə biznes funksiyasına ötürür:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` quraşdırarkən, yenidən cəhd sorğusu başlığını icazə vermək üçün `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` istifadə edin.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` və `require`; `Extract`-i həyata keçirir.
- `CAPTCHA_HEADER`: sorğu başlığının adı.
