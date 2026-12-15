[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

ଡିଭାଇସ୍ କୁକି ମିଡଲୱେୟାର୍ ଏବଂ [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ପାଇଁ `DeviceId` ଏକ୍ସଟ୍ରାକ୍ଟର।

ଲଗିନ୍ କରିବା ବିନା ମଧ୍ୟ ଡିଭାଇସ୍ ଏକ ସ୍ଥାୟୀ ଯାଦୃଚ୍ଛିକ ପରିଚୟ ପାଏ। ମିଡଲୱେୟାର୍ ରାଉଟିଂ ପୂର୍ବରୁ ପରିଚୟକୁ ସମାଧାନ କରେ, ଜାରିକରଣ ତାରିଖ ପୁନର୍ନବୀକରଣ ଅନ୍ତରାଳକୁ ଅତିକ୍ରମ କଲେ ପୁନଃଜାରି କରେ, ଏବଂ ଏକ୍ସଟ୍ରାକ୍ଟର ପଢ଼ିପାରିବା ପାଇଁ ଫଳାଫଳକୁ ଅନୁରୋଧ ଗୁଣଧର୍ମରେ ଲେଖେ।

## ମୁଖ୍ୟ ବୈଶିଷ୍ଟ୍ୟ

- ଏକକ `i` କୁକି ବ୍ୟବହୃତ ହୁଏ, ଯାହାର ମୂଲ୍ୟ 16-ବାଇଟ୍ ପରିଚୟକାରୀର ଅପ୍ୟାଡେଡ୍ base64url ଏନ୍‌କୋଡିଂ ପରେ 3-ବାଇଟ୍ ଜାରିକରଣ ତାରିଖ, କୌଣସି ବିଭାଜକ ବିନା। ମୂଲ୍ୟ ସର୍ବଦା 26 ଅକ୍ଷରର; ପୁନର୍ନବୀକରଣ ସମୟରେ ପରିଚୟକାରୀ ପ୍ରାରମ୍ଭ ଅବ୍ୟଘାତ ରହେ, ଯାହା ଏଜ୍ ପ୍ରକ୍ସିକୁ ଡିଭାଇସ୍‌କୁ ସେହି ପଛଭାଗରେ ଆବଦ୍ଧ କରିବା
- କୌଣସି ଅନୁପସ୍ଥିତ କିମ୍ବା ଅବୈଧ ପରିଚୟକାରୀକୁ ଯାଦୃଚ୍ଛିକ ବାଇଟ୍‌ଗୁଡ଼ିକ ଦ୍ୱାରା ପ୍ରତିସ୍ଥାପନ କରାଯାଏ। ଅନୁପସ୍ଥିତ କିମ୍ବା କ୍ଷତିଗ୍ରସ୍ତ ସମସ୍ୟା ତାରିଖ ପରିଚୟକାରୀକୁ ସଂରକ୍ଷଣ କରେ ଏବଂ କେବଳ ପୁନଃଜାରି କରିବାକୁ ପ୍ରେରିତ କରେ; ଶେଷ ଭାଗରେ ଥିବା କ୍ଷତି ପରିଚୟକୁ ହରାଇ ନଥାଏ।
- କୁକିର 400 ଦିନର ବୈଧତା ଅବଧି ରହିଛି ଏବଂ ଏଥିରେ `HttpOnly`, `Secure`, `Path=/`, ଏବଂ `Partitioned` ଉପଲବ୍ଧ। ନବୀକରଣ ଅନ୍ତରାଳ ମଧ୍ୟରେ ଏହାକୁ ପୁନଃବ୍ୟବହାର କରାଯାଏ, ପ୍ରତିକ୍ରିୟା ହେଡର ଲେଖାଯାଏ ନାହିଁ।
- ଡୋମେନ୍ ନୀତି ସ୍ୱୟଂଚାଳିତ eTLD+1, ଯାଞ୍ଚିତ ସ୍ଥିର ଡୋମେନ୍ ଏବଂ କେବଳ ହୋଷ୍ଟକୁ ସମର୍ଥନ କରେ।
- `DeviceId` ଟ୍ରେଟ୍ `hio_api_core::Extract` କୁ କାର୍ଯ୍ୟାନ୍ୱୟନ କରେ, `Ctx::attr` ମାଧ୍ୟମରେ ପରିଚୟକାରୀ ଏବଂ ଫ୍ଲାଗ୍‌ଗୁଡ଼ିକୁ ପଢ଼େ; ଯେତେବେଳେ ମିଡଲୱେୟାର୍ ସ୍ଥାପିତ ନଥାଏ, ଏକ ନୂତନ ପରିଚୟ ସୃଷ୍ଟି ହୁଏ ଏବଂ କ୍ଲାଏଣ୍ଟ୍ ଦ୍ୱାରା ଯୋଗାଯାଇଥିବା କୁକିଗୁଡ଼ିକୁ ବିଶ୍ୱାସଯୋଗ୍ୟ ବୋଲି ଗଣ୍ୟ କରାଯାଏ ନାହିଁ।

## ବ୍ୟବହାର

ନିମ୍ନଲିଖିତ ଉଦାହରଣଟି `examples/cookie.rs` ସହ ସମ୍ପୃକ୍ତ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ଡେମୋ ଡିସ୍ପାଚର୍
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

ଜେନେରେଟ୍ ହୋଇଥିବା ଡିସ୍ପାଚର୍ ମୂଲ୍ୟକୁ `Ext<DeviceId>` ମାଧ୍ୟମରେ ବ୍ୟବସାୟିକ ଫଙ୍କସନ୍‌କୁ ପଠାଏ; `Ext` ଏକ୍ସଟ୍ରାକ୍ଟର୍‌କୁ ଡିରେଫରେନ୍ସ କରେ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, ଏବଂ `with_tld_level`; `hio_srv::Layer` ଟ୍ରେଟ୍‌କୁ ଇମ୍ପ୍ଲିମେଣ୍ଟ କରେ।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, ଏବଂ `fixed`; ନାମ ଅବୈଧ ହେଲେ `CookieErr::BadDomain` ଫେରାଏ।
- `CookieErr`: ନାମ କିମ୍ବା ଡୋମେନ୍ ଅବୈଧ ହେଲେ, କିମ୍ବା ସ୍ୱୟଂଚାଳିତ eTLD+1ରେ 2ରୁ କମ୍ ଲେବଲ୍ ଥିଲେ ଉତ୍ଥାପିତ ହୁଏ।
- `DeviceId`: `bin`, `as_b64`, `is_new`, ଏବଂ `is_renew`; `Extract` ଟ୍ରେଟ୍‌କୁ ଇମ୍ପ୍ଲିମେଣ୍ଟ କରେ।
- `DEVICE_ID_LEN`: ମୂଳ ଆଇଡେଣ୍ଟିଫାୟର୍‌ର ବାଇଟ୍ ଦୈର୍ଘ୍ୟ।
