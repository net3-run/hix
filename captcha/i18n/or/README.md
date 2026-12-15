[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ଇଂରାଜୀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![ସରଳୀକୃତ ଚୀନୀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ପାଇଁ କ୍ୟାପ୍ଚା ପୁନଃପ୍ରୟାସ କ୍ରେଡେନ୍ସିଆଲ୍ ଏକ୍ସଟ୍ରାକ୍ଟର୍।

କୌଣସି କଲ୍ କ୍ୟାପ୍ଚା ସ୍ଥିତି ଫେରାଇବା ପରେ, ବ୍ରାଉଜର୍ `c` ହେଡର୍‌ରେ ଥିବା ସତ୍ୟାପନ କ୍ରେଡେନ୍ସିଆଲ୍ ଦ୍ୱାରା ପୁନଃପ୍ରୟାସ କରେ। ଏକ୍ସଟ୍ରାକ୍ଟର୍ ସେହି ହେଡର୍‌କୁ `CaptchaToken` ରୂପେ ଡିକୋଡ୍ କରେ, ତେଣୁ RPC କର୍ଣ୍ଣେଲ୍‌କୁ ଏହି ବ୍ୟବସାୟିକ ଫିଲ୍ଡ ବିଷୟରେ ଜାଣିବା ଆବଶ୍ୟକ ନୁହେଁ।

## ମୂଳ ବୈଶିଷ୍ଟ୍ୟ

- `c` ହେଡର୍‌କୁ ଅପ୍ୟାଡେଡ୍ base64url ଭାବେ ଡିକୋଡ୍ କରେ; padding, ବିଦେଶୀ ଅକ୍ଷର, ଏବଂ ଅଶୂନ୍ୟ ଶେଷ ବିଟ୍‌କୁ ଗ୍ରହଣ କରେ ନାହିଁ।
- ହେଡର୍ ଅନୁପସ୍ଥିତ ଥିଲେ ଏକ୍ସଟ୍ରାକ୍ସନ୍ ଏକ none ମାର୍କର୍ ଦେଇଥାଏ; ହେଡର୍ ଉପସ୍ଥିତ ହୋଇ ମଧ୍ୟ ଖାଲି କିମ୍ବା ଅସଙ୍ଗତ ଥିଲେ ଏହା `State::ArgsInvalid` ଫେରାଇଥାଏ — ଏହି ଦୁଇ କ୍ଷେତ୍ର ପୃଥକ।
- `require` କ୍ରେଡେନ୍ସିଆଲ୍ ଅନୁପସ୍ଥିତ ଥିଲେ `State::Captcha` ଫେରାଇଥାଏ; ଏହି ସ୍ଥିତି ତ୍ରୁଟିକୁ `?` ମାଧ୍ୟମରେ ଯେକୌଣସି ବ୍ୟବସାୟିକ ଫଳାଫଳରେ ରୂପାନ୍ତର କରାଯାଇପାରେ।
- `CAPTCHA_HEADER` CORS `allow_header` ଏବଂ ପରୀକ୍ଷଣରେ ବ୍ୟବହାର ପାଇଁ ହେଡର୍ ନାମ ପ୍ରଦାନ କରେ।

## ବ୍ୟବହାର

ନିମ୍ନଲିଖିତ ଉଦାହରଣଗୁଡ଼ିକ `examples/captcha.rs` ସହିତ ସମ୍ବନ୍ଧିତ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ଡେମୋ ଡିସ୍ପାଚର୍
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// ବ୍ୟବସାୟିକ ଫଙ୍କସନ୍: `?` ମାଧ୍ୟମରେ କ୍ରେଡେନ୍ସିଆଲ୍ ପାସ୍ କରନ୍ତୁ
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

ଜେନେରେଟ୍ ହୋଇଥିବା ଡିସ୍ପାଚର୍ `Ext<CaptchaToken>` ମାଧ୍ୟମରେ କ୍ରେଡେନ୍ସିଆଲ୍‌କୁ ବ୍ୟବସାୟିକ ଫଙ୍କସନ୍‌କୁ ହସ୍ତାନ୍ତର କରେ:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` ମାଉଣ୍ଟ କରିବାବେଳେ, ପୁନଃପ୍ରୟାସ ଅନୁରୋଧ ହେଡର୍‌କୁ ଅନୁମତି ଦେବା ପାଇଁ `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` ବ୍ୟବହାର କରନ୍ତୁ।

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, ଏବଂ `require`; `Extract` କୁ କାର୍ଯ୍ୟାନ୍ୱିତ କରେ।
- `CAPTCHA_HEADER`: ଅନୁରୋଧ ହେଡର୍‌ର ନାମ।
