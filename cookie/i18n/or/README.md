[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ଇଂରାଜୀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![ସରଳ ଚୀନୀ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) ର ଡିଭାଇସ୍ Cookie ମିଡଲୱେୟାର୍ ଏବଂ `DeviceId` ଏକ୍ସଟ୍ରାକ୍ଟର୍।

ଲଗିନ୍ ବିନାରେ ମଧ୍ୟ ଡିଭାଇସ୍ ଏକ ସ୍ଥିର ଯାଦୃଚ୍ଛିକ ପରିଚୟ ପାଇପାରେ। ମିଡଲୱେୟାର୍ ରାଉଟ୍ ପୂର୍ବରୁ ପରିଚୟକୁ ବିଶ୍ଳେଷଣ କରେ, ଜାରିକରଣ ତାରିଖ ନବୀକରଣ ଅନ୍ତରାଳ ପାରିଗଲେ ପୁନଃପ୍ରେଷଣ କରେ, ଏବଂ ଫଳାଫଳକୁ ଅନୁରୋଧ ଗୁଣଧର୍ମରେ ଲେଖେ ଯାହାକୁ ଏକ୍ସଟ୍ରାକ୍ଟର ପଢ଼ିପାରେ।

## ମୁଖ୍ୟ ବୈଶିଷ୍ଟ୍ୟ

- କେବଳ ଗୋଟିଏ `i` Cookie ବ୍ୟବହାର କରାଯାଏ; ମୂଲ୍ୟଟି ଷୋଡ଼ଶ-ବାଇଟ୍ ପରିଚୟର ପ୍ୟାଡିଂ-ବିହୀନ base64url ଏନ୍‌କୋଡିଂ, ତା'ପରେ ତିନି-ବାଇଟ୍ ଜାରିକରଣ ତାରିଖ, କୌଣସି ବିଭାଜକ ନାହିଁ। ମୂଲ୍ୟଟି ସର୍ବଦା ଛବିଶ-ଅକ୍ଷରର, ନବୀକରଣ ସମୟରେ ପରିଚୟର ପ୍ରାଚ୍ଛିଦ ଅପରିବର୍ତ୍ତନୀୟ ରହେ, ଏଜ୍ ପ୍ରକ୍ସି ଏହା ଆଧାରରେ ଗୋଟିଏ ଡିଭାଇସ୍‌କୁ ସେହି ବ୍ୟାକଏଣ୍ଡ୍‌ରେ ଲାଗୁ ରଖେ।
- ପରିଚୟ ଅଭାବ କିମ୍ବା ଅବିଧ ହେଲେ ଯାଦୃଚ୍ଛିକ ବାଇଟ୍‌ରେ ପ୍ରତିସ୍ଥାପନ କରାଯାଏ। ଜାରିକରଣ ତାରିଖ ଅଭାବ କିମ୍ବା କ୍ଷତିଗ୍ରସ୍ତ ହେଲେ ପରିଚୟ ରଖାଯାଏ, କେବଳ ପୁନଃପ୍ରେଷଣ ଟ୍ରିଗର୍ ହୁଏ, ଶେଷ ଭାଗର କ୍ଷତିରେ ମଧ୍ୟ ପରିଚୟ ହଜିବ ନାହିଁ।
- Cookieର କାର୍ଯ୍ୟକାଳ ଚାରିଶ ଦିନ, `HttpOnly`, `Secure`, `Path=/` ଓ `Partitioned` ସହିତ। ନବୀକରଣ ଅନ୍ତରାଳ ଭିତରେ ପୁନଃବ୍ୟବହାର କଲେ ପ୍ରତିକ୍ରିୟା ହେଡର୍ ଲେଖାଯାଏ ନାହିଁ।
- ଡୋମେନ୍ ନୀତିରେ ସ୍ୱୟଂଚାଳିତ ମୁଖ୍ୟ ଡୋମେନ୍, ଯାଞ୍ଚିତ ସ୍ଥିର ଡୋମେନ୍ ଓ କେବଳ ହୋଷ୍ଟ୍ ସମର୍ଥିତ।
- `DeviceId` `hio_api_core::Extract` କାର୍ଯ୍ୟକ୍ରିୟା କରେ, `Ctx::attr` ଦ୍ୱାରା ପରିଚୟ ଓ ଫ୍ଲାଗ୍ ପଢ଼େ; ମିଡଲୱେୟାର୍ ମାଉଣ୍ଟ୍ ନହେଲେ ନୂତନ ପରିଚୟ ସୃଷ୍ଟି କରେ, କ୍ଲାଇଣ୍ଟ୍ Cookieକୁ ବିଶ୍ୱାସ୍ କରେ ନାହିଁ।

## ବ୍ୟବହାର

ନିମ୍ନଲିଖିତ ଉଦାହରଣଟି `examples/cookie.rs` ସହିତ ଜଡ଼ିତ।

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ଦୃଷ୍ଟାନ୍ତ ଡିଷ୍ଟ୍ରିବ୍ୟୁଟର୍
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

ସୃଷ୍ଟ ଡିଷ୍ଟ୍ରିବ୍ୟୁଟର୍ `Ext<DeviceId>` ଦ୍ୱାରା ମୂଲ୍ୟକୁ ବ୍ୟାପାର ଫଙ୍କସନ୍‌କୁ ଦେଇଥାଏ, `Ext` ଏକ୍ସଟ୍ରାକ୍ଟର୍‌କୁ ଡି-ରେଫର୍ସ କରିଥାଏ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## ଇଣ୍ଟରଫେସ୍

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` ଓ `with_tld_level`; `hio_srv::Layer` କାର୍ଯ୍ୟକ୍ରିୟା କରେ।
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` ଓ `fixed`; ନାମ ଅବିଧ ହେଲେ `CookieErr::BadDomain` ଫେରାଏ।
- `CookieErr`: ନାମ କିମ୍ବା ଡୋମେନ୍ ଅବିଧ, କିମ୍ବା ସ୍ୱୟଂଚାଳିତ ମୁଖ୍ୟ ଡୋମେନ୍‌ର ଲେବେଲ୍ ସଂଖ୍ୟା 2 ଠାରୁ କମ୍।
- `DeviceId`: `bin`, `as_b64`, `is_new` ଓ `is_renew`; `Extract` କାର୍ଯ୍ୟକ୍ରିୟା କରେ।
- `DEVICE_ID_LEN`: ମୂଳ ପରିଚୟର ବାଇଟ୍ ଦୈର୍ଘ୍ୟ।
