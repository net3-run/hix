[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Béarla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplaighdhínis](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Meánbhogearraí Cookie gléas agus tarraingí `DeviceId` do [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Is féidir le gléas aitheantas randamach cobhsaí a fháil fiú gan logáil isteach. Roinníonn an meánbhogearra an t-aitheantas sula ndirítear an rian, athsheolann sé é nuair a thaiteann an dáta eisiúna thar an tréimhse athnuachana, agus scríobhann sé an toradh isteach i ngnéithe an iarratais le léamh ag an tarraingí.

## Príomhthréithe

- Ní úsáidtear ach aon Cookie `i` amháin; is codáíocht base64url gan líontán ar shásán seith mbaitéar den chomhartha é a luach, ina dhiaidh trí bhaitéar den dáta eisiúna, gan aon scaradóir. Tá an luach seasta ar fheadán carachtar; fanann réamhábhar an chomhartha mar an gcéanna le linn athnuachana, agus de bharr sin ceanglaíonn tráchtallán imeall gléas leis an bhfuinneog thiar chéanna.
- Má tá an comhartha in easnamh nó mídhleathach, cuirtear baitéir randamacha ina áit. Má tá an dáta eisiúna in easnamh nó millte, coinnítear an comhartha agus ní dhéantar ach athsheoladh a spreagadh; ní chailleann millteacht ag an deireadh an t-aitheantas.
- Tá bailíocht an Cookie ar cheithre chéad lá, le `HttpOnly`, `Secure`, `Path=/` agus `Partitioned` aige. Ní scríobhtar ceannteidil freagartha ar athúsáid laistigh den tréimhse athnuachana.
- Tacaíonn an bpolasait domhain leis an príomhdomhan uathoibríoch, leis an domhan seasta a deimhníodh, agus le hóstáin amháin.
- Cuirtear `DeviceId` chun feidhme trí `hio_api_core::Extract`, agus léitear an comhartha agus na comharthaí trí `Ctx::attr`; mura bhfuil an meánbhogearra nasctha, cruthaítear aitheantas nua agus ní mhuinítear as Cookie an chliaint.

## Úsáid

Freagraíonn an sampla seo thíos do `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Dáileoir léirithe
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

Cuirfidh an dáileoir a cruthaítear an luach isteach i bhfeidhm ghnó trí `Ext<DeviceId>`; déanfaidh `Ext` é a dhí-phointiú go dtí an tarraingí:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Comhéadain

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` agus `with_tld_level`; cur i bhfeidhm ar `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` agus `fixed`; má tá an t-ainm mídhleathach, filleann `CookieErr::BadDomain`.
- `CookieErr`: ainm nó domhan mídhleathach, nó líon leibhol an phríomhdomhain uathoibríoch níos lú ná 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` agus `is_renew`; cur i bhfeidhm ar `Extract`.
- `DEVICE_ID_LEN`: fad baitéar an chomhartha bhunaidh.
