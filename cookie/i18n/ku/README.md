[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Îngilîzî](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Çînîya sadekirî](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middlewarea Cookie-ya amûrê û derxînera `DeviceId` ya [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Amûr dikare bêyî têketinê jî nasnameyeke tesadufî ya aram bi dest bixe. Middleware berî rêçkirinê nasnameyê analîz dike; dema roja derxistinê ji navbera nûvekirinê derbas bibe, ji nû ve dişîne û encamê di taybetmendiyên daxwazê de dinivîse da ku derxîner bixwîne.

## Taybetmendiyên bingehîn

- Tenê yek Cookie-ya `i` tê bikaranîn; nirxê wê kodkirina base64url ya bê-pêvekê ya nîşanderê sedez-bytean e, ku bi roja derxistinê ya sê-bytean re berdewam dike, bêyî cudaker. Nirx her tim şazdeh karakter e; pêşêya nîşanderê di nûvekirinê de bêguher dimîne, da ku proksiyên peravê amûrekî bi heman backendê ve girêbidin.
- Dema nîşander tune be an neqanûnî be, bi byteên tesadufî tê guhertin. Dema roja derxistinê tune be an xerab be, nîşander tê parastin; tenê nûvekirin tê destpêkirin, xerabûna beşa dawî nasnameyê winda nake.
- Cookie çar sed rojan derbasdar e û `HttpOnly`、`Secure`、`Path=/` û `Partitioned` dihewîne. Di navbera nûvekirinê de, heke ji nû ve were bikaranîn, sernavê bersivê nayê nivîsandin.
- Polîtîka navê domainê piştgirî dide domaina sereke ya xweber, domaina sabît a piştî kontrolkirinê û tenê host.
- `DeviceId` `hio_api_core::Extract` pêk tîne û bi rêya `Ctx::attr` nîşander û nîşanan dixwîne; dema middleware nehatibe girêdan, nasnameyeke nû diafirîne û Cookie-ya karsalê bawer nake.

## Bikaranîn

Mînakê jêrîn bi `examples/cookie.rs` ve girêdayî ye.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Belavkerê nîşandanê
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

Belavkerê çêkirî bi `Ext<DeviceId>` nirxê dide fonksiyonên karûbarê; `Ext` xwe berbi derxînerê diguherîne:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Navrûyên API

- `CookieI`: `new`、`with_name`、`with_domain`、`with_fixed_domain`、`with_renew_sec` û `with_tld_level`; `hio_srv::Layer` pêk tîne.
- `CookieDomain`: `AUTO_TLD`、`HOST_ONLY` û `fixed`; dema nav neqanûnî be, `CookieErr::BadDomain` vedigerîne.
- `CookieErr`: nav an domain neqanûnî ye, an jî hejmara etîketên domaina sereke ya xweber ji 2 kêmtir e.
- `DeviceId`: `bin`、`as_b64`、`is_new` û `is_renew`; `Extract` pêk tîne.
- `DEVICE_ID_LEN`: dirêjahiya byteyan a nîşanderê bingehîn.
