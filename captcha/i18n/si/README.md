[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![ලායිසන්ස](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ඉංග්‍රීසි](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![සරලීකරණය කළ චීන](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) සඳහා කැප්චා ප්‍රතිසාධන සත්‍යාපන තොරතුරු ව්‍යුත්පාදකය.

ඇමතුමක් කැප්චා තත්ත්වයක් ආපසු ලබා දුන් පසු, බ්‍රවුසරය `c` හෙඩරයේ සත්‍යාපන තොරතුරු සමඟ නැවත උත්සාහ කරයි. ව්‍යුත්පාදකය එම හෙඩරය `CaptchaToken` ඒකකයක් බවට විකේතනය කරන බැවින්, RPC කර්නලයට මෙම ව්‍යාපාරික ක්ෂේත්‍රය පිළිබඳ දැනුවත්වීමක් අවශ්‍ය නොවේ.

## ප්‍රධාන විශේෂාංග

- `c` හෙඩරය පෑඩින් රහිත base64url ලෙස විකේතනය කරන අතර, පෑඩින්, අසම්බන්ධ අක්ෂර සහ ශුන්‍ය නොවන අවසාන බිටු ප්‍රතික්ෂේප කරයි.
- හෙඩරය නොමැති විට, ව්‍යුත්පාදනය none සංඥාවක් ලබා දෙයි; හෙඩරය පවතින නමුත් හිස් හෝ වැරදි ලෙස සකසා ඇති විට, එය `State::ArgsInvalid` ආපසු ලබා දෙයි — මෙම අවස්ථා දෙක වෙන්කර හඳුනාගත හැකිය.
- `require` මඟින් සත්‍යාපන තොරතුරු නොමැති විට `State::Captcha` ආපසු ලබා දෙයි; මෙම තත්ත්ව දෝෂය `?` මඟින් ඕනෑම ව්‍යාපාරික ප්‍රතිඵලයක් බවට පරිවර්තනය කළ හැකිය.
- `CAPTCHA_HEADER` මඟින් CORS `allow_header` සහ පරීක්ෂණවල භාවිත කිරීම සඳහා හෙඩර් නාමය සපයයි.

## භාවිතය

පහත නිදර්ශන `examples/captcha.rs` සමඟ අනුරූප වේ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// නිදර්ශන විසරණකර්තාව
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ව්‍යාපාරික ක්‍රියාවලිය: `?` මඟින් සත්‍යාපන තොරතුරු සම්ප්‍රේෂණය කරන්න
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

සෑදුණු විසරණකර්තාව `Ext<CaptchaToken>` මඟින් සත්‍යාපන තොරතුරු ව්‍යාපාරික ක්‍රියාවලියට භාර දෙයි:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` සවි කරන විට, ප්‍රතිසාධන ඉල්ලීමේ හෙඩරයට අවසර දීම සඳහා `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` භාවිතා කරන්න.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, සහ `require`; `Extract` ක්‍රියාත්මක කරයි.
- `CAPTCHA_HEADER`: ඉල්ලීමේ හෙඩරයේ නම.
