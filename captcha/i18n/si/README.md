[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ඉංග්‍රීසි](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![සරල චීන](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) සඳහා කැප්චා ප්‍රති-උත්සාහ සහතික ව්‍යුත්පාදකය.

ඇමතුමෙන් කැප්චා තත්ත්වය ආපසු ලැබීමෙන් පසු, බ්‍රවුසරය සත්‍යාපන සහතිකය `c` හෙඩරයට ඇතුළත් කර නැවත උත්සාහ කරයි. ව්‍යුත්පාදකය එම හෙඩරය `CaptchaToken` ලෙස විකේතනය කරයි; RPC හරයට මෙම ව්‍යාපාරික ක්ෂේත්‍රය හඳුනාගත යුතු නැත.

## ප්‍රධාන ලක්ෂණ

- `c` හෙඩරය පූරණයකින් තොර base64url අනුව විකේතනය කරයි; පූරණය, විෂම අක්ෂර සහ ශුන්‍ය නොවන අවසාන බිටු ප්‍රතික්ෂේප කරයි.
- එම හෙඩරය නොමැති විට හිස් සංකේතයක් ලෙස ව්‍යුත්පාදනය කරයි; හෙඩරය පවතින නමුත් හිස් හෝ අවලංගු විට `State::ArgsInvalid` ආපසු ලබා දෙයි. මෙම අවස්ථා දෙක වෙන්කර හඳුනාගත හැක.
- සහතිකයක් නොමැති විට `require` විසින් `State::Captcha` ආපසු ලබා දෙයි; මෙම තත්ත්ව දෝෂය `?` භාවිතයෙන් ඕනෑම ව්‍යාපාරික ප්‍රතිඵලයක් තුළට පරිවර්තනය කළ හැක.
- `CAPTCHA_HEADER` හෙඩරයේ නම සපයයි; එය CORS හි `allow_header` සහ පරීක්ෂණ සඳහා පහසුකම් සලකුණු කරයි.

## භාවිතය

පහත නිදර්ශනය `examples/captcha.rs` ට අනුරූප වේ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// නිදර්ශන ව්‍යාප්තිකරණය
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ව්‍යාපාරික ශ්‍රිතය: `?` මගින් සහතිකය සිද්ධිමාර්ගයෙන් ගෙන යාම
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

සෑදුණු ව්‍යාප්තිකරණය `Ext<CaptchaToken>` භාවිතයෙන් සහතිකය ව්‍යාපාරික ශ්‍රිතයට භාර දෙයි:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` සවි කරන විට `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` භාවිතයෙන් ප්‍රති-උත්සාහ ඉල්ලීම් හෙඩරයට අවසර දෙන්න.

## අතුරුමුහුණත

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` සහ `require`; `Extract` ක්‍රියාත්මක කරයි.
- `CAPTCHA_HEADER`: ඉල්ලීම් හෙඩරයේ නම.
