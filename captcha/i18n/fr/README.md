[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglais](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Chinois simplifié](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extracteur de jetons de réessai de captcha pour [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Après l'appel renvoyant l'état du captcha, le navigateur réessaie en plaçant le jeton de vérification dans l'en-tête `c`. L'extracteur décode cet en-tête en `CaptchaToken` ; le noyau RPC n'a pas besoin de reconnaître ce champ métier.

## Caractéristiques principales

- Décode l'en-tête `c` en base64url sans remplissage, rejetant les remplissages, les caractères étrangers et les bits de fin non nuls.
- En l'absence de cet en-tête, l'extraction renvoie un marqueur vide ; si l'en-tête est présent mais vide ou invalide, il renvoie `State::ArgsInvalid` — les deux cas sont distinguables.
- `require` renvoie `State::Captcha` en l'absence de jeton ; cette erreur d'état peut être convertie en n'importe quel résultat métier via `?`.
- `CAPTCHA_HEADER` fournit le nom de l'en-tête, facilitant l'utilisation de `allow_header` pour CORS ainsi que les tests.

## Utilisation

L'exemple ci-dessous correspond à `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Démonstration du répartiteur
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Fonction métier : transmettre le jeton via `?`
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

Le répartiteur généré transmet le jeton à la fonction métier sous forme `Ext<CaptchaToken>` :

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

À la montée de `hio_srv_mw::Cors`, utilisez `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` pour autoriser l'en-tête de la requête de réessai.

## Interface

- `CaptchaToken` : `from_head`, `none`, `as_ref`, `is_some` et `require` ; implémente `Extract`.
- `CAPTCHA_HEADER` : nom de l'en-tête de requête.
