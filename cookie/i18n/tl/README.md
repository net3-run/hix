[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingles](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Pinasimpleng Tsino](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Device Cookie middleware at `DeviceId` extractor ng [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Makakakuha ang device ng matatag na random na pagkakakilanlan kahit hindi naka-log in. Bago ang routing, binabasa ng middleware ang pagkakakilanlan; kapag lumampas na ang petsa ng pag-isyu sa renewal interval, muling ipinapadala ito, at isinusulat ang resulta sa request attribute para mabasa ng extractor.

## Mga pangunahing tampok

- Isang `i` Cookie lamang ang ginagamit: ang halaga ay unpadded na base64url-encoded na sixteen-byte identifier, na sinusundan ng tatlong byte para sa petsa ng pag-isyu, walang separator. Palaging dalawampu't anim na karakter ang halaga; hindi nagbabago ang prefix ng identifier sa renewal, kaya ina-pin ng edge proxy ang isang device sa parehong backend.
- Kapag nawawala o hindi balido ang identifier, papalitan ito ng random na bytes. Kapag nawawala o sira ang petsa ng pag-isyu, pananatilihin ang identifier at muling pagpapadala lamang ang uudyukan; ang sira sa dulo ay hindi magdidila ng pagkawala ng pagkakakilanlan.
- Ang cookie ay may validity na apat na raang araw, may kasamang `HttpOnly`, `Secure`, `Path=/`, at `Partitioned`. Sa loob ng renewal interval, muling ginagamit nang hindi nagsusulat ng response header.
- Sinusuportahan ng domain policy ang awtomatikong pangunahing domain, napatunayang fixed domain, at host-only.
- Ang `DeviceId` ay nagpapatupad ng `hio_api_core::Extract`, binabasa ang identifier at mga flag sa pamamagitan ng `Ctx::attr`; kapag hindi nakakabit ang middleware, bumubuo ng bagong pagkakakilanlan at hindi nagtitiwala sa client Cookie.

## Paggamit

Ang sumusunod na halimbawa ay tumutugma sa `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Halimbawang dispatcher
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

Ang nabuong dispatcher ay ipinapasa ang halaga sa business function gamit ang `Ext<DeviceId>`; idide-dereference ng `Ext` ito patungo sa extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Mga interface

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, at `with_tld_level`; nagpapatupad ng `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, at `fixed`; kapag hindi balido ang pangalan, ibinabalik ang `CookieErr::BadDomain`.
- `CookieErr`: hindi balido ang pangalan o domain, o mas mababa sa 2 ang bilang ng mga label sa awtomatikong pangunahing domain.
- `DeviceId`: `bin`, `as_b64`, `is_new`, at `is_renew`; nagpapatupad ng `Extract`.
- `DEVICE_ID_LEN`: bilang ng bytes ng raw identifier.
