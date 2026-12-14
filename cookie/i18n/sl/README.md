[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Preprosta kitajščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Vmesni program za piškotke naprav in izvlečnik `DeviceId` iz [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Naprava lahko tudi brez prijave dobi stabilno naključno identiteto. Vmesni program pred usmerjanjem razčleni identiteto; če datum izdaje preseže obdobje podaljšanja, jo znova pošlje in rezultat zapiše v lastnosti zahtevka, kjer ga prebere izvlečnik.

## Ključne značilnosti

- Uporablja se samo en piškotek `i`, katerega vrednost je base64url-kodiranje šestnajstih bajtov označevalca brez dopolnjevanja, ki mu sledijo trije bajti datuma izdaje, brez ločil. Vrednost je vedno dolga šestindvajset znakov; predpona označevalca ob podaljšanju ostane nespremenjena, zato robni proksi eno napravo veže na isti zaledni sistem.
- Če označevalec manjka ali ni veljaven, se nadomesti z naključnimi bajti. Če datum izdaje manjka ali je poškodovan, se označevalec ohrani in sproži se le ponovno pošiljanje; poškodba končnega dela ne povzroči izgube identitete.
- Piškotek velja štiristo dni in ima zastavice `HttpOnly`, `Secure`, `Path=/` ter `Partitioned`. Znotraj obdobja podaljšanja se ponovno uporabi brez pisanja v odzivne glave.
- Pravilnik o domenah podpira samodejno glavno domeno, preverjeno fiksno domeno in zgolj gostiteljsko ime.
- `DeviceId` implementira `hio_api_core::Extract` in prek `Ctx::attr` bere označevalec ter zastavice; če vmesni program ni nameščen, ustvari novo identiteto in ne zaupa piškotkom odjemalca.

## Uporaba

Naslednji primer ustreza datoteki `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo distributerja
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

Generirani distributer vrednost posreduje poslovnim funkcijam prek `Ext<DeviceId>`; `Ext` se dereferencira do izvlečnika:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Vmesniki

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` in `with_tld_level`; implementira `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` in `fixed`; če je ime neveljavno, vrne `CookieErr::BadDomain`.
- `CookieErr`: neveljavno ime ali domena oziroma manj kot dve oznaki samodejne glavne domene.
- `DeviceId`: `bin`, `as_b64`, `is_new` in `is_renew`; implementira `Extract`.
- `DEVICE_ID_LEN`: število bajtov izvornega označevalca.
