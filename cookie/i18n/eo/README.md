[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simpligita ĉina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

La meztavolo por aparataj Kukiloj kaj la elĉerpilo `DeviceId` de [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Eĉ sen ensaluto, la aparato ricevas stabilan hazardan identecon. La meztavolo analizas la identecon antaŭ la rutadado; kiam la eldondato superas la renovigan intervalon, ĝi resendas ĝin kaj skribas la rezulton en la petajn atributojn por ke la elĉerpilo legu ĝin.

## Ĉefaj trajtoj

- Ĝi uzas nur unu `i`-Kukilon, kies valoro estas senpleniga base64url-kodado de dek ses bajtoj da identigilo, sekvata de tri bajtoj da eldondato, sen apartigiloj. La valoro ĉiam havas dudek ses signojn; la identigila prefikso restas senŝanĝa dum renovigo, tiel ke randaj proksigiloj povas ligi unu aparaton al la sama malantaŭa servilo.
- Se la identigilo mankas aŭ estas nevalida, ĝi estas anstataŭigita per hazardaj bajtoj. Se la eldondato mankas aŭ estas difektita, la identigilo estas konservita kaj nur la resendado estas iniciatita; difekto ĉe la fino ne perdas la identecon.
- La Kukilo validas kvarcent tagojn kaj havas `HttpOnly`, `Secure`, `Path=/` kaj `Partitioned`. Dum la renoviga intervalo ĝi estas reuzata sen skribado de respondaj kapoj.
- La domajna politiko subtenas aŭtomatan ĉefdomajnon, kontrolitan fiksan domajnon kaj nur-hostan reĝimon.
- `DeviceId` efektivigas `hio_api_core::Extract` kaj legas la identigilon kaj flagojn per `Ctx::attr`; se la meztavolo ne estas instalita, ĝi generas novan identecon kaj ne fidas la klientan Kukilon.

## Uzo

La jena ekzemplo korespondas al `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demonstrada distribuilo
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

La generita distribuilo transdonas la valoron al la komerca funkcio per `Ext<DeviceId>`; `Ext` malfoldeas ĝin al la elĉerpilo:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfacoj

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` kaj `with_tld_level`; efektivigas `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` kaj `fixed`; se la nomo estas nevalida, ĝi returnas `CookieErr::BadDomain`.
- `CookieErr`: nevalida nomo aŭ domajno, aŭ malpli ol 2 etikedoj en la aŭtomata ĉefdomajno.
- `DeviceId`: `bin`, `as_b64`, `is_new` kaj `is_renew`; efektivigas `Extract`.
- `DEVICE_ID_LEN`: la bajta longo de la originala identigilo.
