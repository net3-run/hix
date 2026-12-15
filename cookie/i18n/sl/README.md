[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licenca](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angleščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Poenostavljena kitajščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Srednja programska oprema za piškotke naprav in izvlečnik `DeviceId` za [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Naprava pridobi stabilno naključno identiteto tudi brez prijave. Srednja programska oprema identiteto razreši pred usmerjanjem, jo ponovno izda, ko datum izdaje preseže interval obnove, in rezultat zapiše v lastnosti zahtevka, da ga lahko izvlečnik prebere.

## Ključne značilnosti

- Uporablja se en sam piškotek `i`, katerega vrednost je neobložena base64url koderja 16-bajtnega identifikatorja, ki mu sledi 3-bajtni datum izdaje, brez ločevalnika. Vrednost ima vedno 26 znakov;
- Manjkajoči ali neveljavni identifikator se nadomesti z naključnimi bajti. Manjkajoči ali poškodovani datum izdaje ohrani identifikator in sproži le ponovno izdajo; poškodba na koncu ne povzroči izgube identitete.
- Piškotek ima 400-dnevno obdobje veljavnosti z `HttpOnly`, `Secure`, `Path=/` in `Partitioned`. V intervalu obnove se ponovno uporabi brez pisanja odzivnih glavic.
- Pravila domene podpirajo samodejno eTLD+1, potrjeno fiksno domeno in način samo gostitelja.
- `DeviceId` implementira `hio_api_core::Extract` in prek `Ctx::attr` bere identifikator ter zastavice; ko vmesna programska oprema ni nameščena, se ustvari nova identiteta in piškotki, ki jih pošlje odjemalec, niso zaupani.

## Uporaba

Naslednji primer ustreza `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Prikazni razdeljevalnik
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

Generirani razporejalec vrednost posreduje poslovni funkciji prek `Ext<DeviceId>`; `Ext` se razrefferencira v izvlečevalnik:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` in `with_tld_level`; implementira `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` in `fixed`; vrne `CookieErr::BadDomain`, če je ime neveljavno.
- `CookieErr`: sproži se, če sta ime ali domena neveljavna ali če ima samodejni eTLD+1 manj kot 2 oznaki.
- `DeviceId`: `bin`, `as_b64`, `is_new` in `is_renew`; implementira `Extract`.
- `DEVICE_ID_LEN`: bajtna dolžina surovega identifikatorja.
