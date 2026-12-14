[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ఆంగ్లం](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![సరళ చైనీస్](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) యొక్క క్యాప్చా పునఃప్రయత్న ప్రమాణపత్ర ఎక్స్‌ట్రాక్టర్.

క్యాప్చా స్థితి తిరిగి వచ్చిన తర్వాత, బ్రౌజర్ ప్రమాణపత్రాన్ని `c` హెడర్‌లో ఉంచి పునఃప్రయత్నిస్తుంది. ఎక్స్‌ట్రాక్టర్ ఆ హెడర్‌ను `CaptchaToken`గా డీకోడ్ చేస్తుంది; RPC కోర్‌కు ఈ వ్యాపార ఫీల్డ్ తెలియనక్కరలేదు.

## ప్రధాన లక్షణాలు

- `c` హెడర్‌ను ప్యాడింగ్ లేని base64url పద్ధతిలో డీకోడ్ చేసి, ప్యాడింగ్‌ను, విదేశీ అక్షరాలను, సున్నా కాని చివరి బిట్‌లను తిరస్కరిస్తుంది.
- ఈ హెడర్ లేకపోతే ఖాళీ మార్కర్‌గా సంగ్రహిస్తుంది; హెడర్ ఉండి ఖాళీగా లేదా అక్రమంగా ఉంటే `State::ArgsInvalid` తిరిగి ఇస్తుంది. ఈ రెండు సందర్భాలు వేరుబడి ఉంటాయి.
- ప్రమాణపత్రం లేనప్పుడు `require` `State::Captcha` తిరిగి ఇస్తుంది; ఆ స్థితి దోషాన్ని `?` ద్వారా ఏ వ్యాపార ఫలితంగానైనా మార్చవచ్చు.
- `CAPTCHA_HEADER` హెడర్ పేరును ఇస్తుంది; CORS యొక్క `allow_header`కు, అలాగే పరీక్షలకు ఉపయోగకరం.

## ఉపయోగం

కింది ఉదాహరణ `examples/captcha.rs`కు అనుగుణం.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// పంపిణీదారు డెమో
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// వ్యాపార ఫంక్షన్: `?` ద్వారా ప్రమాణపత్రాన్ని ప్రసారం చేయడం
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

నిర్మించిన పంపిణీదారు `Ext<CaptchaToken>` ద్వారా ప్రమాణపత్రాన్ని వ్యాపార ఫంక్షన్‌కు అందిస్తుంది:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`ను అమర్చేటప్పుడు `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`తో పునఃప్రయత్న అభ్యర్థన హెడర్‌ను అనుమతించండి.

## ఇంటర్‌ఫేస్

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` మరియు `require`; `Extract`ను అమలు చేస్తుంది.
- `CAPTCHA_HEADER`: అభ్యర్థన హెడర్ పేరు.
