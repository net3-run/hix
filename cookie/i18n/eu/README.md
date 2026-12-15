[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingelesa](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Txinera sinplifikatua](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Gailuaren cookieen middlewarea eta [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) tresnarako `DeviceId` ateratzailea.

Gailu batek nortasun ausazko egonkorra lortzen du saioa hasi gabe ere. Middlewareak nortasuna ebazten du bideratzearen aurretik, berriz ematen du jaulkita data berrizketa-tartea igarotzen denean, eta emaitza eskaeraren atributuetan idazten du ateratzaileak irakur dezan.

## Ezaugarri nagusiak

- Cookie bakarra (`i`) erabiltzen da; balioa 16 byteko identifikatzaile baten baztergabe oinarri-64url kodetzea da, 3 byteko jaulkita data baten ondoren, delakorik gabe. Balioak beti 26 karaktere ditu; identifikatzailearen aurrizkia aldatu gabe geratzen da berrizketan, eta horri esker ertzeko proxyek gailu bat backend berean finkatu dezakete.
- Identifikatzaile falta edo baliogabea byte ausazkoekin ordezkatzen da. Jaulkita data falta edo kaltetua bada, identifikatzailea gordetzen da eta berrizkera aktibatzen da baino ez; atzekaldeko kaltetzeak ez du nortasuna galtzen.
- Cookieak 400 eguneko baliozko epea du, eta `HttpOnly`, `Secure`, `Path=/` eta `Partitioned` ezaugarriak ditu. Berrizketa-tartearen barruan, berrerabiltzen da erantzunaren cabecersak idatzi gabe.
- Domeinu-politikak eTLD+1 automatikoa, domeinu finko egiaztatua eta ostalari-bakarra onartzen ditu.
- `DeviceId`-ek `hio_api_core::Extract` inplementatzen du, identifikatzailea eta banderak `Ctx::attr` bidez irakurtuz; middlewarea muntatuta ez badago, nortasun berri bat sortzen da eta bezeroak emandako cookieak ez dira fidagarritzat jotzen.

## Erabilera

Hurrengo adibidea `examples/cookie.rs` fitxategiari dagokio.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-dispacherra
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

Sortutako dispacherrak balioa funtzio komertzialera igarotzen du `Ext<DeviceId>` bidez; `Ext`-k erazailea deskonprimatzen du:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` eta `with_tld_level`; `hio_srv::Layer` inplementatzen du.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` eta `fixed`; izena baliogabea denean `CookieErr::BadDomain` itzultzen du.
- `CookieErr`: izena edo domeinua baliogabea denean, edo eTLD+1 automatikoak 2 etiketa baino gutxiago dituenean, sortzen da.
- `DeviceId`: `bin`, `as_b64`, `is_new` eta `is_renew`; `Extract` inplementatzen du.
- `DEVICE_ID_LEN`: identifikatzaile zuzenaren byte-luzera.
