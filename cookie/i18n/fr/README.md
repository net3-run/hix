[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![licence](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglais](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chinois simplifié](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Le middleware de cookie de périphérique et l'extracteur `DeviceId` pour [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Un périphérique obtient une identité aléatoire stable même sans se connecter. Le middleware résout l'identité avant le routage, la réémet lorsque la date d'émission dépasse l'intervalle de renouvellement, et écrit le résultat dans les attributs de la requête pour que l'extracteur puisse le lire.

## Fonctionnalités principales

- Un seul cookie `i` est utilisé, dont la valeur est l'encodage base64url sans bourrage d'un identifiant de 16 octets suivi d'une date d'émission de 3 octets, sans délimiteur. La valeur compte toujours 26 caractères ; le préfixe de l'identifiant reste inchangé lors du renouvellement, ce qui permet aux proxys de bord de fixer un périphérique sur le même backend.
- Un identifiant manquant ou invalide est remplacé par des octets aléatoires. Une date d'émission manquante ou corrompue préserve l'identifiant et ne déclenche qu'une réémission ; une corruption en fin de chaîne ne fait pas perdre l'identité.
- Le cookie a une durée de validité de 400 jours avec `HttpOnly`, `Secure`, `Path=/` et `Partitioned`. Dans l'intervalle de renouvellement, il est réutilisé sans écrire d'en-têtes de réponse.
- La politique de domaine prend en charge le eTLD+1 automatique, un domaine fixe validé et le mode hôte uniquement.
- `DeviceId` implémente `hio_api_core::Extract`, lisant l'identifiant et les indicateurs via `Ctx::attr` ; lorsque le middleware n'est pas monté, une nouvelle identité est générée et les cookies fournis par le client ne sont pas fiables.

## Utilisation

L'exemple suivant correspond à `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Répartiteur de démonstration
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

Le dispatcheur généré transmet la valeur à la fonction métier via `Ext<DeviceId>` ; `Ext` se déréférence vers l'extracteur :

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI` : `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` et `with_tld_level` ; implémente `hio_srv::Layer`.
- `CookieDomain` : `AUTO_TLD`, `HOST_ONLY` et `fixed` ; renvoie `CookieErr::BadDomain` lorsque le nom est invalide.
- `CookieErr` : levé lorsque le nom ou le domaine est invalide, ou que l'eTLD+1 automatique comporte moins de 2 étiquettes.
- `DeviceId` : `bin`, `as_b64`, `is_new` et `is_renew` ; implémente `Extract`.
- `DEVICE_ID_LEN` : la longueur en octets de l'identifiant brut.
