[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![ፈቃድ](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![እንግሊዝኛ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ቀላል ቺናኛ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

ለ[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) የካፕቻ እንደገና ሙከራ መረጃ ማውጫ።

አንድ ጥሪ የካፕቻ ሁኔታ ከመለሰ በኋላ፣ ብራውዘሩ በ`c` ሄደር ውስጥ ያለውን የማረጋገጫ መረጃ በመጠቀም እንደገና ይሞክራል። ማውጫው ይህን ሄደር ወደ `CaptchaToken` በመተርጎም ያውጣል፤ ስለዚህ የRPC ከርነል ይህን የንግድ መስክ መረዳት አያስፈልገውም።

## ዋና ባህሪያት

- የ`c` ሄደርን እንደ ፓዲንግ የሌለበት base64url በመተርጎም ያውጣል፤ ፓዲንግን፣ ውጫዊ ፊደላትን እና ከዜሮ የተለዩ የመጨረሻ ቢቶችን ይከላከላል።
- ሄደሩ ሲጠፋ፣ ማውጫው የ"ለም" ማሳያ ይሰጣል፤ ሄደሩ ሲኖር ግን ባዶ ወይም ተሳስቶ ሲሆን `State::ArgsInvalid`ን ይመልሳል — ሁለቱ ሁኔታ
- `require` ምንም መረጃ ማረጋገጫ በሌለበት ጊዜ `State::Captcha`ን ይመልሳል፤ ይህ የሁኔታ ስህተት በ`?` አማካይነት ወደ ማንኛውም የንግድ ውጤት ሊለወጥ ይችላል።
- `CAPTCHA_HEADER` ለCORS `allow_header` እና ለሙከራዎች ለመጠቀም የሚያስፈልገውን የሄደር ስም ይሰጣል።

## አጠቃቀም

ከታች ያሉት ምሳሌዎች `examples/captcha.rs` ጋር ይዛመዳሉ።

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// የምሳሌ ዳይስፓችር
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// የንግድ ተግባር፦ መረጃ ማረጋገጫውን በ`?` አማካይነት ያስተላልፍ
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

የተፈጠረው ዳይስፓችር መረጃ ማረጋገጫውን በ`Ext<CaptchaToken>` አማካይነት ወደ የንግድ ተግባሩ ያስተላልፋል፦

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`ን ሲጫኑ፣ የዳግም ጥያቄ ሄደርን ለመፍቀድ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`ን ይጠቀሙ።

## API

- `CaptchaToken`: `from_head`፣ `none`፣ `as_ref`፣ `is_some`፣ እና `require`፤ `Extract`ን ይተግብራል።
- `CAPTCHA_HEADER`: የጥያቄ ሄደር ስም።
