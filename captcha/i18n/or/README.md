[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ଇଂରାଜୀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ସରଳ ଚୀନା](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ପାଇଁ କ୍ୟାପ୍ଚା ପୁନଃପ୍ରୟାସ ପ୍ରମାଣପତ୍ର ନିଷ୍କାସକ।

ଅନୁରୋଧ କ୍ୟାପ୍ଚା ଅବସ୍ଥା ଫେରାଇବା ପରେ, ବ୍ରାଉଜର୍ ପୁନଃପ୍ରୟାସ ପାଇଁ ସତ୍ୟାପନ ପ୍ରମାଣପତ୍ରକୁ `c` ହେଡର୍‌ରେ ରଖେ। ନିଷ୍କାସକ ଏହି ହେଡର୍‌କୁ `CaptchaToken` ଭାବେ ଡିକୋଡ୍ କରେ; RPC କର୍‌ନେଲ୍‌କୁ ଏହି ବ୍ୟବସାୟିକ ଫିଲ୍ଡକୁ ଜାଣିବା ଆବଶ୍ୟକ ନୁହେଁ।

## ମୁଖ୍ୟ ବୈଶିଷ୍ଟ୍ୟ

- `c` ହେଡର୍‌କୁ ପ୍ୟାଡିଂବିହୀନ base64url ଭାବେ ଡିକୋଡ୍ କରେ, ପ୍ୟାଡିଂ, ଅସଙ୍ଗତ ଅକ୍ଷର ଓ ଅଶୂନ୍ୟ ଶେଷ ବିଟ୍‌କୁ ପ୍ରତ୍ୟାଖ୍ୟାନ କରେ।
- ଏହି ହେଡର୍ ଅନୁପସ୍ଥିତ ଥିଲେ ଖାଲି ଟୋକେନ୍ ନିଷ୍କାସ କରେ; ହେଡର୍ ଥିଲେ ମଧ୍ୟ ଖାଲି କିମ୍ବା ଅବୈଧ ଥିଲେ `State::ArgsInvalid` ଫେରାଏ, ଯାହାଦ୍ୱାରା ଏହି ଦୁଇ ପରିସ୍ଥିତିକୁ ପୃଥକ କରାଯାଇପାରେ।
- ପ୍ରମାଣପତ୍ର ନଥିଲେ `require` `State::Captcha` ଫେରାଏ; ଏହି ଅବସ୍ଥାଗତ ତ୍ରୁଟିକୁ `?` ମାଧ୍ୟମରେ ଯେକୌଣସି ବ୍ୟବସାୟିକ ଫଳାଫଳକୁ ରୂପାନ୍ତର କରାଯାଇପାରେ।
- `CAPTCHA_HEADER` ହେଡର୍‌ର ନାମ ପ୍ରଦାନ କରେ, ଯାହା CORSର `allow_header` ଏବଂ ପରୀକ୍ଷଣ ପାଇଁ ସୁବିଧାଜନକ।

## ବ୍ୟବହାର

ନିମ୍ନଲିଖିତ ଉଦାହରଣଟି `examples/captcha.rs` ସହ ସମ୍ପୃକ୍ତ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ଡିଷ୍ଟ୍ରିବ୍ୟୁଟର୍ ପ୍ରଦର୍ଶନ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ବ୍ୟବସାୟିକ ଫଙ୍କସନ୍: `?` ବ୍ୟବହାର କରି ପ୍ରମାଣପତ୍ରକୁ ପାରଦର୍ଶୀ ଭାବେ ପଠାଅ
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

ତିଆରି ହୋଇଥିବା ଡିଷ୍ଟ୍ରିବ୍ୟୁଟର୍ `Ext<CaptchaToken>` ମାଧ୍ୟମରେ ପ୍ରମାଣପତ୍ରକୁ ବ୍ୟବସାୟିକ ଫଙ୍କସନ୍‌କୁ ଦିଏ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ମାଉଣ୍ଟ କରିବାବେଳେ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ବ୍ୟବହାର କରି ପୁନଃପ୍ରୟାସ ଅନୁରୋଧର ହେଡର୍‌କୁ ଅନୁମତି ଦିଅ।

## ଇଣ୍ଟରଫେସ୍

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` ଏବଂ `require`; `Extract` କୁ କାର୍ଯ୍ୟାନ୍ୱୟନ କରେ।
- `CAPTCHA_HEADER`: ଅନୁରୋଧ ହେଡର୍‌ର ନାମ।
