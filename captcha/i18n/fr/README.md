[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Extracteur de jeton d'authentification pour les reprises de captcha, destiné à [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Après qu'un appel ait renvoyé un statut de captcha, le navigateur relance la demande en transmettant le jeton de vérification dans l'en-tête `c`. L'extracteur décode cet en-tête en `CaptchaToken`, de sorte que le noyau RPC n'a aucune connaissance de ce champ métier.

## Fonctionnalités principales

- Décode l'en-tête `c` en base64url sans remplissage, en rejetant le remplissage, les caractères étrangers et les bits de fin non nuls.
- Lorsque l'en-tête est absent, l'extraction produit un marqueur null ; lorsque l'en-tête est présent mais vide ou malformé, elle renvoie `State::ArgsInvalid` — les deux cas sont distinguables.
- `require` renvoie `State::Captcha` lorsqu'aucun jeton d'authentification n'est présent ; cette erreur de statut peut être convertie en tout résultat métier via `?`.
- `CAPTCHA_HEADER` fournit le nom de l'en-tête pour une utilisation avec `allow_header` de CORS et dans les tests.

## Utilisation

Les exemples ci-dessous correspondent à `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Expéditeur de démonstration
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Fonction métier : transmettre le jeton d'authentification via `?`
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

L'expéditeur généré transmet le jeton d'authentification à la fonction métier via `Ext<CaptchaToken>` :

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Lors du montage de `hio_srv_mw::Cors`, utilisez `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` pour autoriser l'en-tête de requête de nouvelle tentative.

## API

- `CaptchaToken` : `from_head`, `none`, `as_ref`, `is_some` et `require` ; implémente `Extract`.
- `CAPTCHA_HEADER` : le nom de l'en-tête de requête.
