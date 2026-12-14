# hio_api_core

Basé sur le runtime monocœur hio et le noyau RPC de traitement par lots en flux de [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), construit sur [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Une requête PUT unique transporte un lot d'appels encodés en icode. Le serveur exécute simultanément tous les sous-appels sur le cœur ayant accepté la connexion, puis écrit les résultats dans un flux de réponse à trames explicites selon l'ordre d'achèvement ; un appel individuel peut également pousser des données en continu. Si le lot contient des appels d'écriture d'en-têtes de réponse, ceux-ci ne sont émis qu'une fois le dernier appel d'écriture d'en-tête terminé.

## Caractéristiques principales

- Le corps de requête est un `CallLi` ; les listes parallèles indiquent respectivement le numéro de séquence de l'appel, le numéro de fonction et les paramètres d'entrée encodés en icode. Le décodage vérifie la cohérence des longueurs, que les numéros de séquence ne sont ni nuls ni dupliqués, ainsi que les limites de nombre de lots et de taille en octets ; un corps de requête dépassant ces limites est rejeté avant toute allocation mémoire pour le décodage en colonnes.
- Le flux de réponse utilise dans le corps chunké HTTP des trames explicites `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` ; les numéros de séquence des appels commencent à 1, 0 étant réservé aux erreurs de protocole au niveau du lot ; l'analyse ne dépend pas des frontières de découpage de la couche de transport ; les entiers de longueur variable emploient le codage compact LEB128, et tout codage non minimal — dépassant la largeur de l'entier ou contenant des octets redondants — est rejeté comme erreur de protocole.
- L'analyse des trames emprunte directement le tampon de réponse sans copier la charge utile ; l'appelant peut lire les trames une par une dans l'ordre d'arrivée. En cas d'échec du décodage, le curseur de l'appelant n'est pas avancé.
- Les codes d'état couvrent : succès, élément en flux, fin de flux, erreur métier, code de vérification, non connecté, sans autorisation, limitation de débit, fonction inexistante, paramètres d'entrée invalides, lot dépassant la limite, erreur interne et erreur de middleware.
- Le modèle d'erreur distingue les états du framework des erreurs métier fortement typées ; les erreurs métier sont converties automatiquement via `?` ; un code d'état peut être renvoyé tel quel ou accompagné d'une charge utile encodée, et l'état renvoyé par un extracteur peut également être converti vers n'importe quel type d'erreur métier.
- Les sous-appels concourants d'un même lot partagent le contexte de la requête. Les extracteurs personnalisés sont mis en cache par type : lorsque plusieurs sous-appels extraient simultanément le même type, `from_ctx` n'est exécuté qu'une seule fois, les autres attendant et réutilisant le résultat ; en cas d'échec, ce dernier est également réutilisé, et si la tâche d'extraction est annulée, les appelants en attente reçoivent l'erreur plutôt que de rester bloqués indéfiniment.
- `Ctx::attr` expose les attributs de requête montés par les middlewares, permettant aux implémentations externes d'`Extract` de les lire sans que le noyau ait à connaître les champs métier. Les cookies d'appareil, les codes de vérification et les adresses IP de clients de confiance sont traités respectivement par [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) et [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La barrière d'écriture d'en-têtes est marquée par une signature à la compilation : si le lot ne contient aucun appel d'écriture d'en-têtes, les en-têtes de réponse sont émis immédiatement ; sinon, tous les sous-appels sont d'abord exécutés en parallèle, les trames de résultats des appels ordinaires étant temporairement mises en mémoire tampon, puis, au terme du dernier appel d'écriture d'en-têtes, les en-têtes sont fusionnés et émis d'un seul coup. La barrière est réglée par le `Drop` de l'expéditeur d'appels ; même si un appel d'écriture d'en-têtes entre en panique ou est annulé, les en-têtes de réponse peuvent toujours être émis.
- L'appel est fermé après la trame de terminaison ; tout envoi ultérieur en double est ignoré.
- L'interface de flux côté serveur envoie en continu des éléments via `StreamTx` ; lorsque la déconnexion du client entraîne la fermeture du canal sous-jacent, l'envoi renvoie immédiatement une erreur, permettant aux tâches métier de se terminer.
- L'ensemble des états repose sur `Rc`, `Cell` et `RefCell`, sans introduire de verrous inter-cœurs, d'opérations atomiques ni de futures boîtes.

## Utilisation

L'exemple suivant correspond à `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Démonstration du répartiteur
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Extraction de l'utilisateur connecté une fois par lot
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Démonstration des erreurs métier
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Fonction métier : `?` propage l'état de l'extracteur vers `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Renvoi d'un paramètre UTF-8 en écho
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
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

`Extract::from_ctx` renvoie le `Result` du crate, tandis que `Ctx::extract` renvoie un `StatusErr` ; ces deux conversions permettent aux fonctions métier, qu'elles renvoient `Result<T>` ou `Result<T, BizErr>`, d'utiliser directement `?` pour propager les erreurs.

## Interfaces

- `RpcHandler` : `writes_head` et `call`, la distribution pour chaque groupe de fonctions étant implémentée par le code généré.
- `RpcService` : `new`, `with_cfg`, `with_batch_limit` ; implémente `Handler` et peut être rattaché directement à `Router::put`, avec possibilité de superposer des couches de middleware.
- `Ctx` : `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` et `Ext` : contrat pour les extracteurs personnalisés et type d'enveloppement destiné aux fonctions métier.
- `SetHeader` : ajoute des en-têtes de réponse et remplace le code d'état. `SetCookie` : ajoute des cookies.
- `FrameTx` : `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx` : `send`, pour envoyer des trames `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result` : alias pour les codes d'état, les conteneurs d'erreurs, l'état des extracteurs et les résultats.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` et `decode_frame_li` : encodage et décodage des trames de réponse, où `FrameRef` emprunte le tampon source sans copie.
- `CallLi` et `RpcCfg` : lot de requête et limites de quantité, de longueur et de corps de requête brut.
