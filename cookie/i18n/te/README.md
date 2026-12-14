[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ఆంగ్లం](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![సరళీకృత చైనీస్](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) యొక్క డివైస్ Cookie మిడిల్‌వేర్ మరియు `DeviceId` ఎక్స్‌ట్రాక్టర్.

డివైస్ లాగిన్ అవ్వకుండానే స్థిరమైన యాదృచ్ఛిక గుర్తింపును పొందగలదు. మిడిల్‌వేర్ రూటింగ్‌కు ముందు గుర్తింపును విశ్లేషిస్తుంది, జారీ తేదీ పునర్నవీకరణ అంతరాన్ని దాటినప్పుడు మళ్లీ పంపుతుంది, ఫలితాన్ని అభ్యర్థన లక్షణాలలోకి రాసి ఎక్స్‌ట్రాక్టర్ చదవగలిగేలా చేస్తుంది.

## ప్రధాన లక్షణాలు

- ఒకే ఒక్క `i` Cookieను మాత్రమే ఉపయోగిస్తుంది; విలువ ప్యాడింగ్ లేని base64url ఎన్‌కోడింగ్‌లో పద్నాలుగు బైట్ల గుర్తింపు, దాని వెంట మూడు బైట్ల జారీ తేదీ, విభజకం లేదు. విలువ స్థిరంగా ఇరవై ఆరు అక్షరాలుగా ఉంటుంది; పునర్నవీకరణ సమయంలో గుర్తింపు ప్రీఫిక్స్ మారదు. దీని ఆధారంగా ఎడ్జ్ ప్రాక్సీ ఒక డివైస్‌ను అదే బ్యాకెండ్‌కు స్థిరంగా అనుసంధానిస్తుంది.
- గుర్తింపు లేకపోయినా లేదా చెల్లుబాటు కానట్టుగా ఉన్నా యాదృచ్ఛిక బైట్లతో భర్తీ చేస్తుంది. జారీ తేదీ లేకపోయినా లేదా దెబ్బతిందానా గుర్తింపును సంరక్షించి, మళ్లీ పంపడం మాత్రమే ప్రారంభిస్తుంది; చివరి భాగం దెబ్బతింటే కూడా గుర్తింపు కోల్పోదు.
- Cookie వైధ్యత నాలుగు వందల రోజులు; `HttpOnly`, `Secure`, `Path=/` మరియు `Partitioned` లక్షణాలతో ఉంటుంది. పునర్నవీకరణ అంతరంలో మళ్లీ ఉపయోగించినప్పుడు ప్రతిస్పందన హెడర్‌లో రాస్తుండదు.
- డొమెయిన్ విధానం స్వయంచాలక ప్రధాన డొమెయిన్, ధృవీకరించిన స్థిర డొమెయిన్ మరియు హోస్ట్-మాత్రమే విధానాలను మద్దతు ఇస్తుంది.
- `DeviceId` అమలు `hio_api_core::Extract`ను అమలు చేస్తుంది; `Ctx::attr` ద్వారా గుర్తింపు మరియు ఫ్లాగ్‌లను చదువుతుంది. మిడిల్‌వేర్ అమర్చనప్పుడు కొత్త గుర్తింపును సృష్టిస్తుంది, క్లయింట్ Cookieను నమ్మదు.

## ఉపయోగం

కింది ఉదాహరణ `examples/cookie.rs`కు అనుగుణంగా ఉంటుంది.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ప్రదర్శన డిస్‌పాచ్‌అర్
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

సృష్టించిన డిస్‌పాచ్‌అర్ `Ext<DeviceId>` ద్వారా విలువను వ్యాపార ఫంక్షన్‌కు అందిస్తుంది; `Ext` దానిని ఎక్స్‌ట్రాక్టర్‌కు డీరెఫరెన్స్ చేస్తుంది:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ఇంటర్‌ఫేస్‌లు

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` మరియు `with_tld_level`; `hio_srv::Layer`ను అమలు చేస్తుంది.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` మరియు `fixed`; పేరు చెల్లుబాటు కానట్టుగా ఉంటే `CookieErr::BadDomain`ను తిరిగి ఇస్తుంది.
- `CookieErr`: పేరు లేదా డొమెయిన్ చెల్లుబాటు కానట్టుగా ఉండటం, లేదా స్వయంచాలక ప్రధాన డొమెయిన్‌లో ట్యాగ్‌ల సంఖ్య 2 కంటే తక్కువగా ఉండటం.
- `DeviceId`: `bin`, `as_b64`, `is_new` మరియు `is_renew`; `Extract`ను అమలు చేస్తుంది.
- `DEVICE_ID_LEN`: మూల గుర్తింపు యొక్క బైట్ పొడవు.
