[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![లైసెన్స్](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ఆంగ్లం](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![సరళీకృత చైనీస్](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) కోసం క్యాప్చా పునఃప్రయత్న క్రెడెన్షియల్ ఎక్స్‌ట్రాక్టర్.

ఒక పిలుపు కాపట్చా స్థితిని సమర్పించిన తర్వాత, బ్రౌజర్ `c` హెడ్డర్‌లో నిర్ధారణ పత్రంతో మళ్లీ ప్రయత్నిస్తుంది. ఎక్స్ట్రాక్టర్ ఆ హెడ్డర్‌ను `CaptchaToken` గా డీకోడ్ చేస్తుంది, కాబట్టి RPC కెనెల్‌కు ఈ వ్యాపార ఫీల్డ్‌ గురించి అవగాహన అవసరం లేదు.

## ప్రధాన లక్షణాలు

- `c` హెడ్డర్‌ను పాడింగ్ లేని base64url గా డీకోడ్ చేస్తుంది, పాడింగ్, అపరిచిత అక్షరాలు, మరియు సున్నా కాని తుది బిట్లను అస్वीకరిస్తుంది.
- హెడ్డర్ లేనప్పుడు, ఎక్స్ట్రాక్షన్ none మార్కర్‌ను ఇస్తుంది; హెడ్డర్ ఉన్నప్పటికీ ఖాళీ లేదా తప్పుడు ఆకారంలో ఉన్నప్పుడు, `State::ArgsInvalid` తిరిగి ఇస్తుంది — ఈ రెండు సందర్భాలు వేరు చేయగలవు.
- `require` పత్రం లేనప్పుడు `State::Captcha` తిరిగి ఇస్తుంది; ఈ స్థితి లోపాన్ని `?` ద్వారా ఏ వ్యాపార ఫలితానికైనా మార్చవచ్చు.
- `CAPTCHA_HEADER` CORS `allow_header` మరియు పరీక్షలలో ఉపయోగించడానికి హెడ్డర్ పేరును అందిస్తుంది.

## వినియోగం

క్రింద ఉదాహరణలు `examples/captcha.rs` కి అనుగుణంగా ఉన్నాయి.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// డెమో డిస్పాట్చర్
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// వ్యాపార ఫంక్షన్: `?` ద్వారా పత్రాన్ని గుండా పంపించండి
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

ఉత్పత్తి చేయబడిన డిస్పాట్చర్ `Ext<CaptchaToken>` ద్వారా వ్యాపార ఫంక్షన్‌కు పత్రాన్ని అందిస్తుంది:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` మౌంట్ చేసేటప్పుడు, రి-ట్రీ రిక్వెస్ట్ హెడర్‌ను అనుమతించడానికి `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ఉపయోగించండి.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, మరియు `require`; `Extract` అమలు చేస్తుంది.
- `CAPTCHA_HEADER`: రిక్వెస్ట్ హెడర్ పేరు.
