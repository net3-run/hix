[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ඉංග්‍රීසි](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![සරල චීන](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) හි උපාංග Cookie මැදිස්ථානය සහ `DeviceId` උත්පාදකය.

උපාංගයට සාක්ෂාත් කර නොමැති වුවත් ස්ථාවර අහඹු හැඳුනුම්පතක් ලබාගත හැකිය. මැදිස්ථානය මාර්ගගත කිරීමට පෙර හැඳුනුම්පත විශ්ලේෂණය කර, නැවත නිකුත් කිරීමේ කාලය ඉක්මවා ගොස් ඇත්නම් නැවත නිකුත් කර, ප්‍රතිඵලය ඉල්ලීමේ ගුණාංග තුළට ලියයි; එය උත්පාදකයට කියවීමට ලබා දේ.

## ප්‍රධාන ලක්ෂණ

- පමණක් `i` Cookie එකක් භාවිතා කරයි. අගය බයට් 16 ක හැඳුනුම්පතේ පිරවුම් රහිත base64url කේතනය වන අතර, ඉන්පසු බයට් 3 ක නිකුත් කිරීමේ දිනය ඇතුළත් වේ; වෙන්කරන ලකුණු නොමැත. අගය ස්ථිරව අකුරු 26 කි. නැවත නිකුත් කිරීමේදී හැඳුනුම්පතේ උපසර්ගය නොවෙනස්ව තබන අතර, මෙයට අනුව දාර ප්‍රොක්සියක් උපාංගයක් එකම පසුබිම් පද්ධතියට ස්ථිරව සම්බන්ධ කරයි.
- හැඳුනුම්පත නොමැති හෝ අවලංගු නම් අහඹු බයට්වලින් ආදේශ කරයි. නිකුත් කිරීමේ දිනය නොමැති හෝ හානි වී ඇත්නම් හැඳුනුම්පත රඳවාගෙන නැවත නිකුත් කිරීම පමණක් සිදු කරයි; අවසානයේ ඇති හානිය හේතුවෙන් හැඳුනුම්පත අහිමි නොවේ.
- Cookie එකේ වලංගු කාලය දින 400 ක් වන අතර, එය `HttpOnly`, `Secure`, `Path=/` සහ `Partitioned` ගුණාංග සහිතය. නැවත නිකුත් කිරීමේ කාලය තුළ යළි භාවිත කළහොත් ප්‍රතිචාර හෙඩරයට ලියන්නේ නැත.
- ඩොමේන් ඉයත්තරය ස්වයංක්‍රීය ප්‍රධාන ඩොමේන්, පරීක්ෂා කර ඇති ස්ථිර ඩොමේන් සහ host-only පමණක් වීම සඳහා සහාය දක්වයි.
- `DeviceId` විසින් `hio_api_core::Extract` ක්‍රියාත්මක කරන අතර, `Ctx::attr` හරහා හැඳුනුම්පත සහ සංඥා කියවයි; මැදිස්ථානය සවි නොකර ඇත්නම් නව හැඳුනුම්පතක් ජනනය කරන අතර පාරිභෝගික Cookie විශ්වාස නොකරයි.

## භාවිතය

පහත නිදර්ශනය `examples/cookie.rs` ට අනුරූප වේ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ව්‍යාප්තිකරණය පෙන්වා දෙන නිදර්ශනය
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

ජනනය වන ව්‍යාප්තිකරණය `Ext<DeviceId>` භාවිතයෙන් අගය ව්‍යාපාරික ශ්‍රිතයට භාර දෙයි; `Ext` උත්පාදකයට අද්‍රව්‍යීකරණය වේ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## අතුරුමුහුණත්

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` සහ `with_tld_level`; `hio_srv::Layer` ක්‍රියාත්මක කරයි.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` සහ `fixed`; නම අවලංගු නම් `CookieErr::BadDomain` ආපසු දෙයි.
- `CookieErr`: නම හෝ ඩොමේන් අවලංගු වීම, හෝ ස්වයංක්‍රීය ප්‍රධාන ඩොමේන්වල ලේබල ගණන 2 ට වඩා අඩු වීම.
- `DeviceId`: `bin`, `as_b64`, `is_new` සහ `is_renew`; `Extract` ක්‍රියාත්මක කරයි.
- `DEVICE_ID_LEN`: මුල් හැඳුනුම්පතේ බයට් දිග.
