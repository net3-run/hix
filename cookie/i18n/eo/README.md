[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![permesilo](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simpligita Ĉina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

La aparatura kuketa mezfaro kaj la elprenilo `DeviceId` por [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Aparato akiras stabilan hazardan identecon eĉ sen ensaloni. La mezfaro solvas la identecon antaŭ la sendado, reeldonas ĝin kiam la eldondato superas la novigintervalon, kaj skribas la rezulton en la atributoj de la peto por ke la elprenilo legu ĝin.

## Ĉefaj funkcioj

- Oni uzas ununuran `i`-kuketon, kies valoro estas la nepadita base64url-kodo de 16-bajta identigilo sekve de 3-bajta eldondato, sen apartigilo. La valoro ĉiam havas 26 karaktojn; la antaŭsufikso de la identigilo restas senŝanĝa ĉe novigo, kio ebligas al rando-proksimiloj fiksi aparaton al la sama malantaŭservilo.
- Mankanta aŭ nevalida identigilo estas anstataŭata per hazardaj bajtoj. Mankanta aŭ korupta eldondato ne forigas la identigilon kaj nur kaŭzas reeldonon; detruo ĉe la fino ne kaŭzas perdon de la identeco.
- La kuketo havas validon de 400 tagoj kun `HttpOnly`, `Secure`, `Path=/`, kaj `Partitioned`. En la renoviga intervalo ĝi estas reuzata sen skribi responcajn kapojn.
- La domajna politiko subtenas aŭtomatan eTLD+1, validigitan fiksan domajnon, kaj nur-gastan reĝimon.
- `DeviceId` implementas `hio_api_core::Extract`, legante la identilon kaj flagojn per `Ctx::attr`; kiam la mezvojo ne estas montita, nova idento estas generata kaj kuketoj provizitaj de la kliento ne estas fidataj.

## Uzado

La sekvanta ekzemplo korespondas al `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo-dispečisto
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

La generita dispatestro transdonas la valoron al la faka funkcio tra `Ext<DeviceId>`; `Ext` malreferencas al la elprenilo:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` kaj `with_tld_level`; realigas `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` kaj `fixed`; retrodonas `CookieErr::BadDomain` kiam la nomo ne validas.
- `CookieErr`: levita kiam la nomo aŭ domajno ne validas, aŭ kiam la aŭtomata eTLD+1 havas malpli ol du etikedojn.
- `DeviceId`: `bin`, `as_b64`, `is_new` kaj `is_renew`; realigas `Extract`.
- `DEVICE_ID_LEN`: la bajtlongo de la kruda identigilo.
