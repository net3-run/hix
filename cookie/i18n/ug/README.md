[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ئىنگلىزچە](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ئاددىيلاشتۇرۇلغان خەنزۇچە](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) نىڭ ئۈسكۈنە Cookie ئوتتۇرا قاتلام پروگراممىسى ۋە `DeviceId` ئايرىغۇچىسى.

ئۈسكۈنە كىرمەگەن ھالدا بولسىمۇ مۇقىم بىر تاسادىپىي سالاھىيەت نۆۋەتلىرىگە ئىگە بولالايدۇ. ئوتتۇرا قاتلام پروگراممىسى يول تەقسىمىدىن بۇرۇن سالاھىيەتنى تەھلىل قىلىدۇ، چىقىرىلغان كۈن يېڭىلاش ئارىلىقىدىن ئېشىپ كەتسە قايتا يوللايدۇ ۋە نەتىجىنى تەلەپ خاسلىقىغا يېزىپ، ئايرىغۇچنىڭ ئوقۇشىغا تەييارلايدۇ.

## ئاساسىي ئالاھىدىلىكلەر

- پەقەت بىرلا `i` Cookie ئىشلىتىلىدۇ؛ ئۇنىڭ قىممىتى ئون ئالتە بايتلىق سالاھىيەت نۆۋەتلىرىنىڭ تولدۇرۇلمىغان base64url كودلىنىشى بولۇپ، ئۇنىڭدىن كېيىن ئۈچ بايتلىق چىقىرىلغان كۈن كېلىدۇ، ئايرىغۇچ بەلگىسى يوق. قىممەت مۇقىم ھالدا يىگىرمە ئالتە خەت بولىدۇ؛ سالاھىيەت ئالدىقى قىسمى يېڭىلاش ۋاقتىدا ئۆزگەرمەيدۇ، شۇنىڭ بىلەن چېتكى ۋاكالەتچى بىر ئۈسكۈنىنى ئوخشاش ئارقا قاتلامغا مۇقىملاشتۇرالايدۇ.
- سالاھىيەت نۆۋەتلىرى يوق ياكى قانۇنسىز بولسا تاسادىپىي بايتلار بىلەن ئالماشتۇرۇلىدۇ. چىقىرىلغان كۈن يوق ياكى بۇزۇلغان بولسا، سالاھىيەت نۆۋەتلىرى ساقلىنىپ قالىدۇ ۋە پەقەت قايتا يوللاش قوزغىتىلىدۇ؛ ئاخىرقى قىسىم بۇزۇلسىمۇ سالاھىيەت يوقىلىپ قالمايدۇ.
- Cookie نىڭ كۈچكە ئىگە بولۇش مۇددىتى تۆت يۈز كۈن بولۇپ، `HttpOnly`، `Secure`، `Path=/` ۋە `Partitioned` بەلگىلىرىگە ئىگە. يېڭىلاش ئارىلىقى ئىچىدە قايتا ئىشلىتىلگەندە جاۋاب باشقىسىغا يېزىلمايدۇ.
- دامېن سىياسىتى ئاپتوماتىك ئاساسىي دامېن، تەكشۈرۈلگەن مۇقىم دامېن ۋە پەقەت ئۇستاز نامىنى قوللايدۇ.
- `DeviceId`، `hio_api_core::Extract` نى ئەمەلگە ئاشۇرۇپ، `Ctx::attr` ئارقىلىق سالاھىيەت نۆۋەتلىرى ۋە بەلگىلەرنى ئوقۇيدۇ؛ ئوتتۇرا قاتلام پروگراممىسى ئورنىتىلمىغاندا يېڭى سالاھىيەت ھاسىل قىلىنىدۇ ۋە خېرىدار تەرەپنىڭ Cookie سىغا ئىشەنمەيدۇ.

## ئىشلىتىش

تۆۋەندىكى مىسال `examples/cookie.rs` غا ماس كېلىدۇ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// كۆرسەتمە تارقىتىشچى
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

ھاسىل قىلىنغان تارقىتىشچى `Ext<DeviceId>` ئارقىلىق قىممەتنى سودا فۇنكسىيەسىگە ئۆتكۈزىدۇ، `Ext` ئايرىغۇچقا بىۋاسىتە ئىشارەتلىنىدۇ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ئارايۈز

- `CookieI`: `new`، `with_name`، `with_domain`، `with_fixed_domain`، `with_renew_sec` ۋە `with_tld_level`؛ `hio_srv::Layer` نى ئەمەلگە ئاشۇرىدۇ.
- `CookieDomain`: `AUTO_TLD`، `HOST_ONLY` ۋە `fixed`؛ نام قانۇنسىز بولسا `CookieErr::BadDomain` قايتۇرىدۇ.
- `CookieErr`: نام ياكى دامېن قانۇنسىز، ياكى ئاپتوماتىك ئاساسىي دامېننىڭ ئەسۋاب سانى 2 دىن ئاز.
- `DeviceId`: `bin`، `as_b64`، `is_new` ۋە `is_renew`؛ `Extract` نى ئەمەلگە ئاشۇرىدۇ.
- `DEVICE_ID_LEN`: ئەسلى سالاھىيەت نۆۋەتلىرىنىڭ بايت ئۇزۇنلۇقى.
