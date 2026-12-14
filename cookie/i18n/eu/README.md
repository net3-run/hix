[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Ingelesa](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Txineraz sinplifikatua](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) moduluko gailu Cookie bitartekaria eta `DeviceId` ateratzailea.

Gailuak, saioa hasi gabe ere, nortasun ausazko eta egonkor bat lor dezake. Bitartekariak bideratze aurretik nortasuna deskonposatzen du; igorpen-data berritze-tartea gainditzen duenean berriz igortzen du, eta emaitza eskaeraren atributuetan idazten du, ateratzaileak irakur dezan.

## Ezaugarri nagusiak

- Cookie bakarra erabiltzen du, `i` izenekoa: hamasei byteko identifikatzailearen base64url kodeketa bete gabea, ondoren hiru byteko igorpen-data, bereizgairik gabe. Balioak hogeita sei karaktere ditu beti; berritzean identifikatzailearen aurrizkia aldatu gabe jarraitzen du, eta ertzeko agenteek horri esker gailu bat backend berean finkatzen dute.
- Identifikatzailea falta bada edo baliogabea bada, byte ausazkoekin ordezten da. Igorpen-data falta bada edo hondatuta badago, identifikatzailea gordetzen da eta berrizketa bakarrik abiarazten da; amaierako hondamendiek ez dute nortasuna galtzea eragiten.
- Cookiearen baliozko epea lau ehun egunekoa da, eta `HttpOnly`, `Secure`, `Path=/` eta `Partitioned` markak ditu. Berritze-tartean berrerabiltzeak ez du erantzun-buruak idazten.
- Domeinu-politikak domeinu nagusi automatikoa, egiaztatutako domeinu finkoa eta ostalari bakarreko modua onartzen ditu.
- `DeviceId`-k `hio_api_core::Extract` inplementatzen du, eta `Ctx::attr` bidez identifikatzailea eta markak irakurtzen ditu; bitartekaria muntatu gabe badago, nortasun berri bat sortzen du, eta ez die bezeroaren Cookieei fidantzarik ematen.

## Erabilera

Hurrengo adibidea `examples/cookie.rs` fitxategiari dagokio.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Banatzaile adibide bat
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

Sortutako banatzaileak balioa `Ext<DeviceId>` bidez ematen dio erabilera-funtzioari; `Ext`-ek deserreferentzia egiten dio ateratzaileari:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfazeak

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` eta `with_tld_level`; `hio_srv::Layer` inplementatzen du.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` eta `fixed`; izena baliogabea bada, `CookieErr::BadDomain` itzultzen du.
- `CookieErr`: izena edo domeinua baliogabea denean, edo domeinu nagusi automatikoaren etiketa-kopurua 2tik txikiagoa denean.
- `DeviceId`: `bin`, `as_b64`, `is_new` eta `is_renew`; `Extract` inplementatzen du.
- `DEVICE_ID_LEN`: jatorrizko identifikatzailearen byte-luzera.
