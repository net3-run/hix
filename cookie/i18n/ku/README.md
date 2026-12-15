[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Îngilî](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Çînî Sade](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Navbera kûkîyê amûrê û derxînerê `DeviceId` ji bo [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Amûrek nasnameyeke rasthatî ya aram dide, her çû bêyî ketina navpergalê. Navber berî rêçandinê nasnameyê çareser dike, dema roja derxistinê ji navbera nûvekirinê derbas bibe wê ji nû ve derdixe, û encamê nav taybetmendiyên daxwazê dinivîse da ku derxîner wê bixwîne.

## Taybetmendiyên Bingehîn

- Tenê kûkîyeke `i` tê bikaranîn, bi nirxa kodkirina base64url-a bêpadkirî ya nasnameyeke 16-byte û piştre roja derxistinê ya 3-byte, bêyî veqetîner. Nirx her tim 26 karakter e; pêşengê nasnameyê di nûvekirinê de neguher dimîne, ku dihêle proksiyên peravê amûrek bi heman paşperdeyê ve girêdin.
- Nasnameyeke winda an nebaş bi byteên rasthatî tê guhertin. Roja derxistinê ya winda an xerab nasnameyê diparêze û tenê nûvekirinê destpê dike; xerabûna di dawiya wê de nasnameyê winda nake.
- Kûkî 400 rojên derbasdarî heye û `HttpOnly`, `Secure`, `Path=/`, û `Partitioned` bi kar tîne. Di navbera nûvekirinê de bêyî nivîsandina sernavên bersivê ji nû ve tê bikaranîn.
- Siyaseta domainê xweber eTLD+1, domaineke sabît a piştrastkirî, û tenê hostê piştgirî dike.
- `DeviceId` `hio_api_core::Extract` pêk tîne, nasname û alayên wê bi `Ctx::attr` dixwîne; dema ku navber nehatibe saz kirin, nasnameyeke nû tê çêkirin û kûkîyên ku xerîdar pêşkêş dike nayên bawer kirin.

## Bikaranîn

Mînaka li jêr bi `examples/cookie.rs` re hevaheng e.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dispatcher-a nîşandanê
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

Dîspetçera çêkirî nirxê bi rêya `Ext<DeviceId>` ber bi fonksiyona pîşesazî ve diguhêze; `Ext` ber bi xêncenêkê ve tê berhevkirin:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, û `with_tld_level`; `hio_srv::Layer` domandin dike.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, û `fixed`; dema nav nevalide be `CookieErr::BadDomain` vedigere.
- `CookieErr`: dema nav an dîman nevalide be, an jî eTLD+1-ê xweber ji 2 etîketan kêmtir be, tê dayîn.
- `DeviceId`: `bin`, `as_b64`, `is_new`, û `is_renew`; `Extract` domandin dike.
- `DEVICE_ID_LEN`: dirêjahiya baytên nîşankerê xav.
