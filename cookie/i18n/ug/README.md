[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ئەنگلىزچە](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ئاددىيلاشتۇرۇلغان خەنزۇچە](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ئۈچۈن ئۈسكۈنە كۇكى ئوتتۇرا قاتلام ۋە `DeviceId` ئېلىپ چىقىشچى.

ئۈسكۈنە كىرىش قىلمىسىمۇ مۇقىم تاسادىپىي شەخسىيەت ئالىدۇ. ئوتتۇرا قاتلام يول تاشلاشتىن بۇرۇن شەخسىيەتنى ئېنىقلايدۇ، چىقىرىش ۋاقتى يېڭىلاش ئارىلىقىدىن ئېشىپ كەتكەندە قايتا چىقىرىدۇ، نەتىجىنى سورۇن ئاساسلىرىغا يېزىپ ئېلىپ چىقىشچىنىڭ ئوقۇشىغا يول قويىدۇ.

## ئاساسىي ئىقتىدارلار

- پەقەت بىر دانە `i` كۇكى ئىشلىتىلىدۇ، قىممىتى 16 بايتلىق تونۇغۇچنىڭ قوشۇلمىسىز base64url كودلىنىشىغا 3 بايتلىق چىقىرىش ۋاقتى قوشۇلغان بولىدۇ، ئاجرىلغۇچ يوق. قىممەت ھەمىشە 26 خەت بولىدۇ؛ تونۇغۇچنىڭ ئالدى قىسمى يېڭىلانغاندا ئۆزگەرمەيدۇ، شۇڭا چېگرا پروكسىلىرى ئۈسكۈنىنى ئوخشاش ئارقا كېسەلگە باغلاپ تۇرالايدۇ.
- يوق ياكى نۆۋەتسىز تونۇغۇچ تاسادىپىي بايت بىلەن ئالماشتۇرۇلىدۇ. يوق ياكى بۇزۇلغان چىقىرىش ۋاقتى تونۇغۇچنى ساقلاپ قالىدۇ ۋە پەقەت قايتا چىقىرىشنى قوزغىتىدۇ؛ ئاخىر قىسمىنىڭ بۇزۇلۇشى شەخسىيەتنى يوقىتتىرمەيدۇ.
- كۇكىنىڭ 400 كۈنلۈك ۋاقتى بار، `HttpOnly`، `Secure`، `Path=/` ۋە `Partitioned` ئاتالغۇلىرىغا ئىگە. يېڭىلاش ئارىلىقى ئىچىدە ئۇ قايتا ئىشلىتىلىدۇ، جاۋاب تەرتىپلىرى يېزىلمەيدۇ.
- دومېن سىياسىتى ئاپتوماتىك eTLD+1، تەكشۈرۈلگەن مۇقىم دومېن ۋە پەقەت مېزباننى قوللايدۇ.
- `DeviceId` `hio_api_core::Extract` نى ئەمەلگە ئاشۇرۇپ، `Ctx::attr` ئارقىلىق تونۇغۇچ ۋە بەلگىلەرنى ئوقۇيدۇ؛ ئوتتۇرا قاتلام ئورنىتىلمىغاندا يېڭى شەخسىيەت ھاسىل قىلىنىدۇ ۋە خېرىدار تەمىنلىگەن كۇكىلەرگە ئىشەنچ بېرىلمەيدۇ.

## ئىشلىتىش

تۆۋەندىكى مىسال `examples/cookie.rs` غا ماس كېلىدۇ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// سىناق يۆنىلتۈرگۈچ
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

ياراتىلغان دىسپاتچېر قىممەتنى `Ext<DeviceId>` ئارقىلىق سودا فۇنكسىيەسىگە ئۆتكۈزىدۇ؛ `Ext` ئېكستراكتورغا دېرېفېرېنسلانغان ھالەتتە ئىشلىتىلىدۇ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`، `with_name`، `with_domain`، `with_fixed_domain`، `with_renew_sec` ۋە `with_tld_level`؛ `hio_srv::Layer` نى ئەمەلگە ئاشۇرىدۇ.
- `CookieDomain`: `AUTO_TLD`، `HOST_ONLY` ۋە `fixed`؛ نام نۆۋەتتىكى بولمىسا `CookieErr::BadDomain` نى قايتۇرىدۇ.
- `CookieErr`: نام ياكى دومېن نۆۋەتتىكى بولسا، ياكى ئاپتوماتىك eTLD+1 دە 2 دىن ئاز بەلگە بولسا كۆتۈرۈلىدۇ.
- `DeviceId`: `bin`، `as_b64`، `is_new` ۋە `is_renew`؛ `Extract` نى ئەمەلگە ئاشۇرىدۇ.
- `DEVICE_ID_LEN`: خام ئىدېنتىفىكاتورنىڭ بايت ئۇزۇنلۇقى.
