[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglais](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Chinois simplifié](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware pour les cookies d'appareil et extracteur `DeviceId` de [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Même sans connexion, un appareil peut obtenir une identité aléatoire stable. Le middleware analyse l'identité avant l'acheminement, renvoie une nouvelle valeur si la date d'émission dépasse l'intervalle de renouvellement, puis écrit le résultat dans les attributs de la requête pour que l'extracteur puisse le lire.

## Fonctionnalités principales

- Utilise un seul cookie `i`, dont la valeur est un encodage base64url sans remplissage d'un identifiant de seize octets, suivi de la date d'émission sur trois octets, sans séparateur. La valeur compte toujours vingt-six caractères ; le préfixe de l'identifiant reste inchangé lors du renouvellement, ce qui permet à un proxy en périphérie de maintenir un appareil connecté au même backend.
- En cas d'identifiant manquant ou invalide, celui-ci est remplacé par des octets aléatoires. Si la date d'émission est manquante ou endommagée, l'identifiant est conservé et seul un renvoi est déclenché ; une altération en fin de valeur ne provoque aucune perte d'identité.
- Le cookie est valide pendant quatre cents jours et comporte les attributs `HttpOnly`, `Secure`, `Path=/` et `Partitioned`. Il est réutilisé sans modification de l'en-tête de réponse tant que l'intervalle de renouvellement n'est pas dépassé.
- La stratégie de nom de domaine prend en charge le domaine principal automatique, un domaine fixe vérifié et le mode uniquement hôte.
- `DeviceId` implémente `hio_api_core::Extract` et lit l'identifiant ainsi que les indicateurs via `Ctx::attr`. Lorsque le middleware n'est pas monté, une nouvelle identité est générée sans faire confiance aux cookies fournis par le client.

## Utilisation

L'exemple suivant correspond à `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Distributeur de démonstration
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

Le distributeur généré transmet la valeur à la fonction métier sous la forme `Ext<DeviceId>` ; `Ext` se déréférence vers l'extracteur :

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Interfaces

- `CookieI` : `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` et `with_tld_level` ; implémente `hio_srv::Layer`.
- `CookieDomain` : `AUTO_TLD`, `HOST_ONLY` et `fixed` ; renvoie `CookieErr::BadDomain` si le nom est invalide.
- `CookieErr` : nom ou domaine invalide, ou nombre de niveaux de sous-domaines inférieur à 2 pour le domaine principal automatique.
- `DeviceId` : `bin`, `as_b64`, `is_new` et `is_renew` ; implémente `Extract`.
- `DEVICE_ID_LEN` : longueur en octets de l'identifiant brut.
