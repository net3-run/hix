[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![ඉංග්‍රීසි](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![සරලීකරණය කළ චීන](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) සඳහා වූ උපාංග කුකී මැදපෙළ සහ `DeviceId` උද්ධරකය.

පිවිසීමක් නොමැතිව උපාංගයකට ස්ථාවර අහඹු හැඳුනුම්පතක් ලැබේ. මැදපෙළ මඟින් මාර්ගගත කිරීමට පෙර හැඳුනුම්පත විසඳා, නිකුත් කළ දිනය නැවත නිකුත් කිරීමේ කාලය ඉක්මවූ විට එය නැවත නිකුත් කර, ප්‍රතිඵලය උද්ධරකයට කියවීමට අවශ්‍ය අයදුම් ලක්ෂණ තුළට ලියයි.

## ප්‍රධාන විශේෂාංග

- එක් `i` කුකීයක් භාවිතා කෙරෙන අතර, එහි අගය බයට් 16ක හැඳුනුම්පතක පූර්ණ නොකළ base64url කේතනයක් පසුව බයට් 3ක නිකුත් කිරීමේ දිනයක් වන අතර, කිසිදු වෙන්කරන ලකුණක් නොමැත. අගය සැමවිටම අකුරු 26ක් වේ; නැවත නිකුත් කිරීමේදී හැඳුනුම්පතේ පෙරහුරු කොටස වෙනස් නොවන බැවින්, දාර ප්‍රොක්සිවලට උපාංගයක් එකම පසුබිම් පද්ධතියකට සම්බන්ධ කර තබාගත හැක.
- අඩු හෝ අවලංගු හැඳුනුම්පතක් අහඹු බයට්වලින් ප්‍රතිස්ථාපනය කෙරේ. අඩු හෝ විනාශ වූ නිකුත් කිරීමේ දිනයක් හැඳුනුම්පත රැඳී තබාගෙන නැවත නිකුත් කිරීම පමණක් ඇති කරයි; පසුකොටසේ විනාශය හැඳුනුම්පත නැති නොකරයි.
- කුකීයට දින 400ක වලංගු කාලයක් ඇති අතර `HttpOnly`, `Secure`, `Path=/`, සහ `Partitioned` ලක්ෂණ ඇත. නැවත නිකුත් කිරීමේ කාලය තුළ ප්‍රතිචාර ශීර්ෂ ලියා නොමැතිව එය නැවත භාවිතා කෙරේ.
- ඩොමේන් ප්‍රතිපත්තිය ස්වයංක්‍රීය eTLD+1, සත්‍යාපිත ස්ථාවර ඩොමේන් සහ පෝස්ට්-මාත්‍රික ඩොමේන් සඳහා සහාය දක්වයි.
- `DeviceId` විසින් `hio_api_core::Extract` ක්‍රියාත්මක කරන අතර, `Ctx::attr` මඟින් හැඳුනුම්පත සහ සංඥා කියවයි; මැදපෙළ සවි නොකර ඇති විට නව හැඳුනුම්පතක් ජනනය කරන අතර පාරිභෝගිකයා සපයන කුකී විශ්වාස නොකෙරේ.

## භාවිතය

පහත නිදර්ශනය `examples/cookie.rs` ට අනුරූප වේ.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ප්‍රදර්ශන ඩිස්පැචරය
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

සෑදුණු ඩිස්පැචරය අගය `Ext<DeviceId>` හරහා ව්‍යාපාරික ශ්‍රිතයට යවයි; `Ext` එක්ස්ට්‍රැක්ටරයට ඩිරෙෆරන්ස් වේ:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, සහ `with_tld_level`; `hio_srv::Layer` ක්‍රියාත්මක කරයි.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, සහ `fixed`; නම අවලංගු වූ විට `CookieErr::BadDomain` ආපසු දෙයි.
- `CookieErr`: නම හෝ ඩොමේනය අවලංගු වූ විට, හෝ ස්වයංක්‍රීය eTLD+1 එකට ලේබල් 2කට වඩා අඩු වූ විට නඟයි.
- `DeviceId`: `bin`, `as_b64`, `is_new`, සහ `is_renew`; `Extract` ක්‍රියාත්මක කරයි.
- `DEVICE_ID_LEN`: කෘත්‍රිම හඳුනාගැනීමේ බයිට් දිග.
