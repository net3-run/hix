[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) కోసం దవైస్ కోకియ్ middleware మరియు `DeviceId` extractor.

లాగిన్ అవ్వకపోయినా ఒక దవైస్ స్థిరమైన యాదృచ్ఛిక identity ని పొందుతుంది. middleware రూటింగ్ కి ముందు identity ని నిర్ధారిస్తుంది, issue date పునరుత్పాదన అంతరాన్ని అధిగమించినప్పుడు దానిని తిరిగి issue చేస్తుంది, మరియు extractor చదవడానికి ఫలితాన్ని request attributes లోకి రాయడం జరుగుతుంది.

## ప్రధాన ఫీచర్లు

- ఒకే `i` cookie ఉపయోగించబడుతుంది, దీని విలువ 16-బైట్ identifier తర్వాత 3-బైట్ issue date, delimiters లేకుండా, unpadded base64url encoding గా ఉంటుంది. విలువ ఎల్లప్పుడూ 26 అక్షరాలు; పునరుత్పాదన వద్ద identifier prefix మారదు, దీనివల్ల edge proxies ఒక దవైస్ ని అదే backend కి pin చేయవచ్చు.
- వదిపోయిన లేదా అవిధమైన identifier ని యాదృచ్ఛిక bytes తో బదలీకరిస్తారు. వదిపోయిన లేదా దెబ్బతిన్న issue date identifier ని పేరుచేసి reissue ను మాత్రమే ప్రేరేపిస్తుంది; తీగ వద్ద దెబ్బతినడం identity ని కోల్పోవనీయదు.
- దీనికి 400 రోజుల వాలిడిటీ పీరియడ్ ఉంది, `HttpOnly`, `Secure`, `Path=/`, మరియు `Partitioned` తో. పునరుత్పాదన అంతరంలో response headers ని రాయకుండా పునరుపయోగిస్తారు.
- domain policy automatic eTLD+1, validated fixed domain, మరియు host-only ను మద్దతు ఇస్తుంది.
- `DeviceId` `hio_api_core::Extract` ని అమలు చేస్తుంది, `Ctx::attr` ద్వారా identifier మరియు flags ను చదువుతుంది; middleware mount కాలేదు అయితే కొత్త identity ఉత్పత్తి అవుతుంది మరియు client తరఫున ఇచ్చిన cookies ను నమ్మరు.

## ఉపయోగం

క్రింది ఉదాహరణ `examples/cookie.rs` కు సంబంధించినది.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// డెమో డిస్పాచర్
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

ఉత్పత్తి చేసిన డిస్పాచర్ విలువను వ్యాపార ఫంక్షన్‌కు `Ext<DeviceId>` ద్వారా పంపుతుంది; `Ext` డీరెఫరెన్స్ చేసి ఎక్స్‌ట్రాక్టర్‌కు చేరుతుంది:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, మరియు `with_tld_level`; `hio_srv::Layer`ను అమలు చేస్తుంది:
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, మరియు `fixed`; పేరు అమాన్యమైనప్పుడు `CookieErr::BadDomain`ను తిరిగి ఇస్తుంది:
- `CookieErr`: పేరు లేదా డొమైన్ అమాన్యమైనప్పుడు, లేదా స్వయంచాలక eTLD+1లో 2 కంటే తక్కువ లేబుల్‌లు ఉన్నప్పుడు ఎత్తబడుతుంది:
- `DeviceId`: `bin`, `as_b64`, `is_new`, మరియు `is_renew`; `Extract`ను అమలు చేస్తుంది:
- `DEVICE_ID_LEN`: మూల గుర్తింపు యొక్క బైట్ పొడవు:
