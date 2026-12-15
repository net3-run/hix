[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingles](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Pinasimpleng Tsino](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Ang device cookie middleware at `DeviceId` extractor para sa [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Nakakakuha ang isang device ng matatag na random na pagkakakilanlan kahit naka-log in. Nilulutas ng middleware ang pagkakakilanlan bago ang routing, inilalabas ito muli kapag lumampas ang petsa ng pag-isyu sa renewal interval, at isinusulat ang resulta sa mga request attribute para mabasa ng extractor.

## Mga Pangunahing Tampok

- Isang `i` cookie ang ginagamit, na may value na unpadded base64url encoding ng isang 16-byte identifier na sinusundan ng 3-byte petsa ng pag-isyu, nang walang delimiter. Palaging 26 karakter ang value; hindi nagbabago ang prefix ng identifier sa renewal, kaya maaaring i-pin ng mga edge proxy ang device sa parehong backend.
- Ang nawawala o hindi wastong identifier ay pinapalitan ng random na bytes. Ang nawawala o nasirang petsa ng pag-isyu ay pinapanatili ang identifier at nagti-trigger lamang ng reissue; ang pagkasira sa dulo ay hindi nagdurulot ng pagkawala ng pagkakakilanlan.
- Ang cookie ay may 400-araw na validity period na may `HttpOnly`, `Secure`, `Path=/`, at `Partitioned`. Sa loob ng renewal interval, muling ginagamit ito nang walang pagsulat ng response headers.
- Sinusuportahan ng domain policy ang awtomatikong eTLD+1, isang napatunayang fixed domain, at host-only.
- Nagpapatupad ang `DeviceId` ng `hio_api_core::Extract`, na nagbabasa ng identifier at mga flag sa pamamagitan ng `Ctx::attr`; kapag hindi naka-mount ang middleware, isang bagong pagkakakilanlan ang bubuoin at hindi pagkakatiwalaan ang mga cookie na ibinigay ng client.

## Paggamit

Ang sumusunod na halimbawa ay tumutugma sa `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo na dispatcher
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

Ang nabuong dispatcher ay ipinapasa ang halaga sa business function gamit ang `Ext<DeviceId>`; ang `Ext` ay nagde-dereference sa extractor:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, at `with_tld_level`; nagpapatupad ng `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, at `fixed`; nagbabalik ng `CookieErr::BadDomain` kapag hindi balido ang pangalan.
- `CookieErr`: lumalabas kapag hindi balido ang pangalan o domain, o kapag ang awtomatikong eTLD+1 ay mas kaunti sa 2 label.
- `DeviceId`: `bin`, `as_b64`, `is_new`, at `is_renew`; nagpapatupad ng `Extract`.
- `DEVICE_ID_LEN`: ang haba sa byte ng raw identifier.
