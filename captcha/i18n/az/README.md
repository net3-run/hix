[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![İngiliscə](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Sadələşdirilmiş çincə](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) üçün CAPTCHA təkrar cəhd etimadnaməsi çıxarıcısı.

CAPTCHA vəziyyəti qaytarıldıqdan sonra brauzer yoxlama etimadnaməsini `c` başlığında yerləşdirərək yenidən cəhd edir. Çıxarıcı bu başlığı `CaptchaToken`-a dekod edir; RPC nüvəsinin bu biznes sahəsini tanımasına ehtiyac yoxdur.

## Əsas xüsusiyyətlər

- `c` başlığını doldurulmasız base64url ilə dekod edir; doldurma, qeyri-standart simvollar və sıfırdan fərqli son bitləri rədd edir.
- Bu başlıq olmadıqda boş işarə çıxarır; başlıq mövcud, lakin boş və ya qeyri-düzgün olduqda `State::ArgsInvalid` qaytarır. Bu iki vəziyyəti bir-birindən ayırmaq mümkündür.
- `require` etimadnamə olmadıqda `State::Captcha` qaytarır; bu vəziyyətdəki xəta `?` operatoru ilə istənilən biznes nəticəsinə çevrilə bilər.
- `CAPTCHA_HEADER` başlığın adını təqdim edir; bu, CORS üçün `allow_header` və sınaqlardan istifadəni asanlaşdırır.

## İstifadə

Aşağıdakı nümunə `examples/captcha.rs` faylına uyğundur.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Nümayiş paylayıcısı
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Biznes funksiyası: etimadnaməni `?` ilə ötürür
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

Yaranan paylayıcı etimadnaməni `Ext<CaptchaToken>` vasitəsilə biznes funksiyasına ötürür:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` modulu quraşdırarkən təkrar cəhd sorğularının başlığını icazə vermək üçün `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` istifadə edin.

## Arayüz

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` və `require`; `Extract` interfeysini həyata keçirir.
- `CAPTCHA_HEADER`: sorğu başlığının adı.
