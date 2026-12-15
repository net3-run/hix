# hio_api_core

Construit sur le runtime mononucléaire hio et le noyau RPC par lots en streaming issu de [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), reposé sur [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Une seule requête PUT porte un lot d'appels encodés en icode. Le serveur exécute simultanément tous les sous-appels sur le cœur ayant accepté la connexion et écrit les résultats dans un flux de réponse à trames explicites, dans l'ordre de complétion ; les appels individuels peuvent également pousser des données en continu. Lorsque le lot contient des appels qui écrivent des en-têtes de réponse, ceux-ci sont retenus jusqu'à la fin de l'appel écrivant les derniers en-têtes, puis envoyés ensemble.

## Fonctionnalités clés

- Le corps de la requête est `CallLi` ; des listes parallèles fournissent respectivement le numéro de séquence d'appel, l'identifiant de fonction et les arguments d'entrée encodés en icode ; lors du décodage, valider que leurs longueurs correspondent, que les numéros de séquence d'appel sont non nuls et uniques, et que les limites de nombre de lot et de taille en octets sont respectées ; un corps de requête dépassant les limites est rejeté avant l'allocation mémoire du décodage par colonnes.
- Le flux de réponse utilise un encadrement explicite au sein du corps HTTP chunké : `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` ; les numéros de séquence d'appel commencent à 1, 0 étant réservé aux erreurs de protocole au niveau du lot ; l'analyse ne dépend pas des limites de paquets de la couche transport ; les entiers de longueur variable utilisent un LEB128 compact, et les encodages non minimaux qui dépassent la largeur de l'entier ou utilisent des octets redondants sont rejetés comme erreurs de protocole.
- L'analyse des trames emprunte directement le tampon de réponse sans copier les charges utiles, ce qui permet aux appelants de lire les trames dans l'ordre d'arrivée. En cas d'échec de décodage, le curseur de l'appelant n'est pas avancé.
- Les codes d'état couvrent le succès, l'entrée en streaming, la fin du flux, l'erreur métier, le code de vérification, non authentifié, non autorisé, débit limité, fonction introuvable, entrée invalide, limite de lot dépassée, erreur interne et erreur middleware.
- Le modèle d'erreurs distingue les états du framework des erreurs métier fortement typées. Les erreurs métier peuvent être converties automatiquement avec `?` ; les codes d'état peuvent être retournés nus ou porter une charge utile encodée. Les états retournés par les extracteurs peuvent également être convertis en n'importe quel type d'erreur métier.
- Les sous-appels simultanés au sein d'un même lot partagent le contexte de la requête. Les extracteurs personnalisés sont mis en cache par type : lorsque plusieurs sous-appels extraient le même type simultanément, `from_ctx` ne s'exécute qu'une seule fois et les autres attendent de réutiliser le résultat. Les échecs sont également partagés ; si la tâche d'extraction est annulée, les appelants en attente reçoivent l'erreur au lieu de rester bloqués indéfiniment.
- `Ctx::attr` expose les attributs de requête montés par les middlewares, permettant ainsi aux implémentations externes d'`Extract` de les lire sans que le noyau ait besoin de connaître les champs métier. Les cookies d'appareil, les codes de vérification et les adresses IP de confiance des clients sont fournis respectivement par [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) et [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- La barrière d'écriture des en-têtes est marquée à la compilation par sa signature : si le lot ne contient aucun appel écrivant des en-têtes, les en-têtes de réponse sont envoyés immédiatement. Sinon, tous les sous-appels sont d'abord exécutés en parallèle, les trames de résultat des appels ordinaires sont conservées, et lorsque le dernier appel écrivant des en-têtes se termine, les en-têtes sont fusionnés et émis en une seule fois. La barrière est résolue lors de la destruction de l'expéditeur de l'appel, de sorte que les en-têtes sont toujours émis même si un appel écrivant des en-têtes déclenche une panique ou est annulé.
- Un appel est clos après sa trame de terminaison ; les envois dupliqués ultérieurs sont ignorés.
- L'interface de flux côté serveur envoie en continu des entrées via `StreamTx` ; lorsqu'une déconnexion du client ferme le canal sous-jacent, l'envoi renvoie immédiatement une erreur, permettant à la tâche métier de se terminer.
- Tous les états utilisent `Rc`, `Cell` et `RefCell` ; aucun verrou inter-cœurs, opération atomique ou futur encapsulé n'est introduit.

## Utilisation

L'exemple ci-dessous correspond à `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Démontre le répartiteur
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
        let _ = tx.ok(&"connecté").await;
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

// Extrait l'utilisateur connecté une fois par lot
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

// Démontre les erreurs métier
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Fonction métier : `?` propage le statut de l'extracteur vers `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Renvoie un paramètre UTF-8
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

`Extract::from_ctx` renvoie le `Result` du crate ; `Ctx::extract` renvoie `StatusErr`. Ces deux conversions permettent à une fonction métier d'utiliser `?` pour propager les erreurs directement, qu'elle renvoie `Result<T>` ou `Result<T, BizErr>`.

## Interfaces

- `RpcHandler` : `writes_head` et `call` ; le code généré implémente le dispatch pour chaque groupe de fonctions.
- `RpcService` : `new`, `with_cfg`, `with_batch_limit` ; implémente `Handler` et peut être monté directement sur `Router::put` avec des couches de middleware supplémentaires empilées au-dessus.
- `Ctx` : `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` et `Ext` : le contrat pour les extracteurs personnalisés et un type enveloppe pour les fonctions métier.
- `SetHeader` : ajoute des en-têtes de réponse et remplace le code de statut. `SetCookie` : ajoute un cookie.
- `FrameTx` : `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx` : `send`, qui envoie un cadre `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result` : codes de statut, porteurs d'erreurs, statut de l'extracteur et alias de résultat.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` et `decode_frame_li` : encodage/décodage des cadres de réponse, où `FrameRef` emprunte le tampon source sans copie.
- `CallLi` et `RpcCfg` : lot de requêtes avec des limites sur le nombre d'appels, la longueur et la taille brute du corps de la requête.
