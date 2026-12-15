# hio_api

Un framework unifié HTTP (HTTP/1.1, HTTP/2, HTTP/3), de mise en cache dynamique de certificats et de traitement par lots en streaming, construit sur le runtime asynchrone thread-local hio et le codec binaire en colonnes [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Toutes les requêtes RPC utilisent uniformément PUT ; les entrées, les sorties et les erreurs métier sont toutes encodées avec icode. Une requête unique prend en charge des invocations concurrentes multiplexées et le push en streaming côté serveur, et une énumération incrémentale ainsi qu'un module d'appel côté navigateur sont générés automatiquement via une analyse fondée sur une convention pure et sans macro.

## Objectifs de conception

- Serveur multiprotocole unifié : HTTP/1.1 est fourni par défaut, tandis que TLS, HTTP/2 (QUIC entièrement développé en interne) et HTTP/3 sont activés à la demande via des features, exposant une abstraction cohérente de routage et de réponse en streaming.
- Architecture sans verrou thread-local : hérite du modèle de boucle d'événements exclusive par cœur de hio ; les chemins critiques n'introduisent ni verrous inter-cœurs, ni opérations atomiques, ni boxing de dispatch dynamique, et la chaîne de middlewares est monomorphisée à la compilation.
- Traitement par lots groupé et streaming multiplexé : prend en charge le montage de middlewares indépendants sur les routes. Les appels concurrents vers une même route sont regroupés dans un seul PUT ; le serveur les exécute concurremment et renvoie les réponses dans l'ordre d'achèvement via un streaming délimité par trames explicites, tout en prenant en charge des push continus côté serveur pour un appel unique.
- Mécanisme de barrière write-head : le générateur de code analyse les signatures d'interface à la compilation pour SetCookie ou SetHeader et génère RpcHandler::writes_head. Le serveur diffère l'envoi des en-têtes de réponse jusqu'à ce que tous les appels write-head soient terminés, puis fusionne les en-têtes et reprend la sortie en streaming.
- Cache dynamique de certificats sans verrou sur un seul cœur : charge à la demande selon le SNI et fusionne les requêtes concurrentes, prend en charge le partage par joker et les callbacks d'expiration. La même instance de cache émet respectivement les configurations serveur TCP et QUIC en fonction de l'ALPN.
- Génération de code par convention pure et sans macro : utilise l'analyse syntaxique Rust pour parcourir le répertoire de convention et les fonctions asynchrones publiques, en maintenant incrémentalement une énumération de fonctions avec des ID jamais réutilisés ainsi qu'un dispatcher, et génère à la demande des modules JS tree-shakables et des déclarations de types complètes alignées sur [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Orchestration par lots automatique transparente et réessai des CAPTCHA : le temps d'exécution du navigateur regroupe automatiquement les micro-tâches par route ; les appels en streaming côté serveur sont envoyés de manière indépendante et prennent en charge l'annulation. Lorsqu'un code d'état CAPTCHA est déclenché, les fenêtres contextuelles ne sont pas fusionnées — chaque appel est réessayé individuellement, les identifiants étant renvoyés via les en-têtes de requête.
- Redémarrage sans interruption et arrêt progressif : intègre un signal ShutdownFlag pour la vidange des tâches et fournit un flux de redémarrage à chaud sans perte de paquets sous Linux, en coordination avec systemd, couvrant la migration TCP et le routage QUIC au niveau du noyau basé sur le codage DCID.

## Organisation des modules

Cet espace de travail ne contient que la suite RPC de haut niveau :

- core (hio_api_core) : le noyau de traitement par lots en streaming basé sur icode, définissant l'encadrement explicite des réponses, les codes d'état State, le contexte de requête Ctx et l'accès aux propriétés, la mise en cache des extracteurs par lot, la barrière d'écriture RpcHandler::writes_head, ainsi que StreamTx.
- cookie (hio_api_cookie) : middleware de cookie d'appareil et extracteur de DeviceId ; un seul i Cookie porte un identifiant de longueur fixe et une date d'émission.
- captcha (hio_api_captcha) : extracteur d'identifiants pour le réessai des CAPTCHA, décodant le base64url non rembourré dans l'en-tête c.
- gen (hio_api_gen / hio-api-gen) : outil CLI d'analyse syntaxique et de génération de code en Rust, qui analyse les arguments via clap_args et produit un énum Func incrémentalement stable, un répartiteur côté serveur, des modules de codecs front-end, ainsi que des déclarations de types.
- js : le temps d'exécution côté navigateur _.js, fournissant une file de lots auto-agrégée basée sur les micro-tâches, l'analyse des trames en streaming, le réessai indépendant des CAPTCHA et des hooks de codes d'état.

## Ergonomie du backend

### Définition d'interface par convention pure, sans macro

Conformément aux conventions de répertoire de [hpc](https://github.com/i18n-site/hpc), les sous-modules publics situés sous la racine sont analysés et correspondent à des groupes de routes ; les fonctions async publiques au sein d'un sous-module sont exposées directement en tant qu'interfaces, sans nécessiter d'annotations de macros procédurales sur les fonctions métier.

Par exemple, la correspondance des répertoires est la suivante :

- Le pub mod pub_api dans api/mod.rs est exposé en tant que module de routage gen::pub_api
- La fonction pub async fn signin dans api/auth.rs est exposée en tant qu'interface au sein de ce groupe.

Les paramètres sont classés automatiquement par type lors de l'analyse syntaxique :

- Les primitives et les handles du framework, notamment &Ctx, SetCookie, SetHeader et StreamTx, ne sont pas inclus dans la liste des paramètres front-end.
- Les extracteurs sont déclarés uniformément via Ext, par exemple Ext(user): Ext<AuthUser> ; les types métier utilisent des chemins complets, par exemple Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, et sont extraits automatiquement par le contexte côté serveur.
- Tous les paramètres restants sont mappés aux arguments d'appel du front-end dans l'ordre de déclaration, l'ensemble de la charge utile étant transmis sous forme d'icode.

Exemple de fonction métier :

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// Appel unaire : omettre le second paramètre générique lorsqu'aucun type d'erreur personnalisé n'est nécessaire.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Extracteurs personnalisés et erreurs métier fortement typées.
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// Interface d'écriture d'en-tête : marquée comme true dans les writes_head générés lorsque la signature inclut SetCookie ou SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Retourne un code d'état CAPTCHA avec une charge utile de défi optionnelle.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Les erreurs métier sont automatiquement converties en trames d'erreur fortement typées via ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Envoi en flux côté serveur : émettre continuellement des entrées via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Lorsque le client se déconnecte, send retourne une erreur ; quitter immédiatement et libérer la tâche en amont.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extracteurs et mise en cache intra-lot

Les appels simultanés au sein du même lot partagent le contexte de requête Ctx. Une fois qu'un extracteur personnalisé implémente Extract, il est mis en cache par TypeId dans le contexte local au thread au sein de ce lot, empêchant ainsi plusieurs sous-appels simultanés d'interroger de manière redondante l'état de connexion ou la base de données.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Interrompre directement l'appel subordonné actuel avec un code d'état du framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barrière d'écriture des en-têtes et exécution concurrente

Les en-têtes de réponse HTTP doivent être envoyés avant le premier bloc du corps ; à défaut, le serveur ne peut plus émettre Set-Cookie.

Le générateur de code produit RpcHandler::writes_head(&self, func_id: u32) -> bool en fonction des signatures des fonctions métier ; le serveur bascule le mode de sortie selon que le lot contient ou non des appels d'écriture d'en-têtes :

- Pour un lot normal sans interfaces d'écriture d'en-têtes, le middleware le plus externe renvoie les en-têtes de réponse HTTP immédiatement après leur écriture ; les sous-appels s'exécutent en parallèle et renvoient les trames dans l'ordre de leur achèvement.
- Lorsque le lot contient des interfaces d'écriture d'en-têtes, tous les sous-appels sont tout de même lancés en parallèle, mais le renvoi des en-têtes de réponse HTTP est différé jusqu'à l'achèvement de chaque appel d'écriture d'en-tête ; les trames des appels normaux achevés plus tôt sont mises en mémoire tampon. Lorsque le dernier appel d'écriture d'en-tête se termine ou s'interrompt prématurément, les en-têtes de réponse sont fusionnés et envoyés immédiatement, le tampon est vidé, et la sortie en flux direct reprend.

### Routage, middlewares et démarrage

Le routage utilise un assemblage générique basé sur des chaînes, permettant la coexistence de routes HTTP classiques et de routes de traitement par lots groupées ; toutes les routes et tous les middlewares sont monomorphisés au moment de la compilation, sans surcoût lié à la distribution dynamique. Les couches s'enroulent de l'intérieur vers l'extérieur selon l'ordre d'enregistrement ; les couches enregistrées ultérieurement se situent à l'extérieur et reçoivent les requêtes en premier.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Groupe public : monter le middleware Cookie d'identifiant de périphérique
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Groupe d'authentification : attacher optionnellement un middleware indépendant avant de fusionner dans la route principale
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Route HTTP classique.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware externe partagé.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Les cookies d'appareil cross-origin nécessitent une activation explicite des identifiants
        .with_credential(true)
        // L'en-tête de nouvelle tentative du captcha nécessite un ajout explicite à la liste blanche
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

Le serveur sous-jacent hio_srv::Server fournit des points d'entrée explicites au pilote : Server::on(core, addr) et Server::with_listener(listener) ; lorsque la fonctionnalité h3 est activée, with_alt_svc et serve_h3(app, h3_cfg) permettent de servir HTTP/1.1, HTTP/2 et HTTP/3 sur le même port simultanément, en partageant le même routage, les mêmes middlewares et le même drapeau d'arrêt.

### Middlewares et utilitaires de requête

Extrayés de [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) et [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) pour en faire des middlewares et extracteurs thread-local. Les cookies d'appareil sont fournis par `hio_api_cookie`, les middlewares HTTP génériques par `hio_srv_mw`, et les identifiants de captcha par `hio_api_captcha` :

- CookieI : utilise un unique cookie i dont la valeur est un identifiant d'appareil de seize octets suivi d'une date d'émission fixe de quatre caractères ; en cas d'absence ou de format invalide, des octets aléatoires sont générés et transmis en encodage base64url, avec les attributs HttpOnly, Secure, Path=/, Partitioned et une expiration maximale de quatre cents jours.
- Renouvellement automatique : lorsque la date d'émission dépasse l'intervalle de renouvellement par défaut d'environ 12 jours ou se situe dans le futur, le même cookie i est réémis avec une date d'émission mise à jour ; aucun en-tête de réponse n'est écrit pour les requêtes dans l'intervalle. Les proxys de bord utilisent les 22 premiers caractères comme clé de routage stable.
- Politique de domaine : la valeur par défaut est CookieDomain::AUTO_TLD, qui extrait l'étiquette de suffixe public final de l'en-tête Host de la requête (ajustable via with_tld_level) ; CookieDomain::fixed pour un domaine fixe spécifié et CookieDomain::HOST_ONLY pour limiter la portée à l'hôte actuel sont également pris en charge.
- RealIp : les en-têtes de proxy ne sont pas fiables par défaut ; après appel de .trusted(), l'adresse réelle du client est résolue dans l'ordre de priorité CF-Connecting-IP, X-Real-IP, X-Forwarded-For, en retombant sur l'adresse de la connexion pair si aucun en-tête ne correspond ou si la confiance n'est pas activée.
- CaptchaToken : lit l'identifiant de captcha encodé en base64url depuis l'en-tête de nouvelle tentative c et l'injecte dans le contexte pour la vérification API.
- Cors : prend en charge CorsOrigin::Any, CorsOrigin::Echo et CorsOrigin::Fixed ; intercepte automatiquement les requêtes de pré-vol OPTIONS et renvoie 204 ; par défaut, seul content-type est autorisé, et l'en-tête captcha est ajouté via allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit : valide la limite de longueur en octets du corps de requête au niveau du middleware et renvoie 413 Payload Too Large en cas de dépassement.
- TraceLog : lorsque la cible de journalisation Info correspondante est activée, enregistre la méthode, le chemin, le code de statut, l'adresse de l'hôte pair et la durée en microsecondes de chaque requête.

## Protocole de câblage et codes de statut

### Encadrement des requêtes et des réponses

La méthode de requête est fixée à PUT ; le corps est un seul CallLi encodé en icode :

- id_li : une liste de numéros de séquence d'appel ; les numéros de séquence sont uniques au sein d'un même lot.
- func_li : liste des ordinaux des énumérations de fonctions
- arg_li : liste des charges utiles en octets encodées en icode pour les arguments correspondants

La réponse renvoie HTTP 200, en utilisant un encadrement explicite basé sur la longueur au sein de Transfer-Encoding: chunked en HTTP/1.1 ou du flux DATA en HTTP/2 et HTTP/3 ; l'analyse est indépendante des limites de segmentation de la couche de transport :

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Au sein d'un même lot, les différents call_ids sont renvoyés dans l'ordre de complétion réel ; un point de terminaison de flux côté serveur émet plusieurs cadres StreamItem consécutifs pour le même call_id, suivis d'un cadre StreamEnd ou d'erreur. Lorsque call_id vaut 0, cela indique une erreur d'encadrement au niveau du lot, telle qu'un échec de décodage, un dépassement de compte ou une limite de taille dépassée.

### Définition des codes de statut

La représentation sous-jacente utilise u8 pour le statut individuel de chaque appel ; le framework réserve les sémantiques suivantes :

- Ok : appel unaire réussi ; la charge utile est les octets icode de la valeur de retour
- StreamItem : élément de données en streaming unique ; la charge utile est les octets icode du type d'élément
- StreamEnd : le streaming s'est terminé normalement ; la charge utile est vide
- Err : erreur renvoyée par la couche métier ; la charge utile est les octets icode du type d'erreur du point de terminaison
- Captcha : vérification humaine requise ; la charge utile est les données facultatives du défi captcha
- NeedSignin : non connecté ou session expirée
- NoPermission : permissions insuffisantes
- RateLimit : limite de taux atteinte
- MissFunc : ordinal de fonction introuvable ou ayant été supprimé
- ArgsInvalid : échec de décodage du corps de requête, des arguments d'entrée ou de l'en-tête de requête captcha.
- BatchLimit : le nombre d'appels ou la taille de la charge utile par lot a dépassé la limite
- Internal : erreur interne du serveur inattendue
- MiddlewareErr : middleware rejeté ou échec d'exécution

### Mécanisme de réessai du Captcha

Lorsque plusieurs sous-appels concurrents déclenchent le Captcha simultanément, le frontend ne fusionne pas les invites de captcha ; il invoque plutôt de manière indépendante la fonction de captcha asynchrone enregistrée par l'utilisateur pour chaque call_id, puis renvoie une unique requête PUT transportant l'identifiant en base64url dans l'en-tête de requête HTTP `c` directement au serveur.

## Génération de code et évolution incrémentale

### Analyse et arguments CLI

L'outil CLI analyse les arguments via clap_args et scanne les modules et fonctions publics situés sous un répertoire source spécifié :

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argument positionnel : chemin vers le répertoire source de l'API Rust (contenant mod.rs ou lib.rs).
- --rs : répertoire de sortie pour les énumérations Rust, les liaisons de route et le répartiteur générés
- --js : répertoire de sortie pour les codeurs frontend, les fonctions de point de terminaison et les déclarations de types générés
- --runtime : chemin d'importation du runtime frontend dans le code généré ; par défaut ./_.js
- --icode-pkg : nom du package d'importation pour le runtime de base icode dans le code généré ; par défaut @i18n.site/icode.
- --bigint-type : associe un alias de type spécifié au codeur BigInt (u64n ou i64n) ; prend en charge les valeurs séparées par des virgules ou les flags répétés.

### Génération incrémentale et stable d'énumérations et de structures d'arguments

Chaque analyse commence par lire les fichiers générés existants et aligne la numérotation sur le nom complet de la fonction ; les nouvelles fonctions reçoivent le numéro séquentiel suivant, les fonctions supprimées conservent leur numéro en tant qu'emplacement réservé en commentaire qui n'est jamais réutilisé, et une fonction restaurée portant le même nom continue d'utiliser son numéro d'origine, garantissant ainsi la compatibilité du protocole entre les versions lors des déploiements progressifs et des redémarrages à chaud :

```rust
// NE PAS MODIFIER, GÉNÉRÉ PAR hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Pour les arguments des fonctions métier (à l'exclusion des paramètres du framework), les règles suivantes s'appliquent automatiquement :

- Aucun argument métier : envoyer directement une charge utile vide ; aucune structure n'est générée.
- Un seul argument métier qui est déjà une structure personnalisée : réutiliser cette structure directement.
- Les paramètres d'entrée uniques (scalaire, conteneur ou énumération), ainsi que les fonctions à paramètres multiples, synthétisent automatiquement une structure d'entrée cachée dans le fichier généré pour transporter les annotations de métadonnées icode en fin de liste, ce qui facilite l'ajout ultérieur de paramètres optionnels en fin de liste sans rompre la compatibilité avec les anciens clients.
- Si une fonction métier accepte des arguments en tant que &str ou &[u8], la structure d'arguments générée intègre automatiquement des paramètres de durée de vie et emprunte au tampon de requête grâce à un décodage sans copie ; les paramètres Option consécutifs en fin de liste sont automatiquement annotés avec des marqueurs de valeur par défaut icode.

### Suivi et validation de la reachabilité des types

Le scanner part des types d'interface racines exposés par chaque route et descend à travers les arguments, les valeurs de retour, les éléments StreamTx et les erreurs métier pour suivre les structures personnalisées, les énumérations et les alias de types référencés à travers les modules et l'espace de travail :

- Seuls les types réellement accessibles depuis l'interface sont générés ; les structures de données internes privées ne sont pas exposées au frontend.
- Les structures génériques sont monomorphisées en fonction des arguments de type de chaque interface ; les alias de types sont résolus de manière transparente.
- Les attributs de saut et de valeur par défaut constante au niveau des champs sont synchronisés ; si une valeur par défaut contient une expression complexe ne pouvant être évaluée statiquement, une erreur au moment de l'analyse est signalée.
- Pour les types entiers nécessitant une précision complète sur soixante-quatre bits, l'option --bigint-type associe un alias spécifié au codeur-décodeur BigInt afin d'éviter la perte de précision due aux flottants double précision des navigateurs.
- Si un type personnalisé accessible ne possède pas les dérivés icode Encode ou Decode, la phase d'analyse signale une erreur avec le chemin exact du fichier.

### Structure des artefacts JS et transmission transparente des commentaires

Conformément au style de compilation statique de [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), la génération de code frontend est implémentée en Rust pur, sans dépendance à un environnement d'exécution hôte Node ou Bun :

- Les structures et les tuples conservent leur représentation compacte en tableau positionnel ; au moment de la compilation, les combineurs natifs réutilisés sont extraits dans des fichiers partagés _e.js et _d.js ; les types ayant la même signature de fil sont automatiquement réexportés pour réutilisation, permettant au bundler d'effectuer un tree-shaking à la demande.
- Un objet constant d'indexation des champs est généré en synchronisation avec chaque structure, prenant en charge à la fois la déstructuration par tableau et l'accès aux champs par nom via des constantes d'index, sans surcoût lié à l'enveloppement dans un objet.
- Les énumérations sans charge utile génèrent des objets constants nommés pour les entiers ; les énumérations avec charge utile génèrent des unions de tuples discriminés ; les énumérations et structures d'erreurs métier sont automatiquement liées au décodeur d'erreurs de l'appel correspondant.
- Chaque fichier d'interface importe les primitives d'invocation de base depuis ./_.js, en liant automatiquement l'ID de la fonction, le codeur d'entrée, le décodeur de sortie et le décodeur d'erreurs.
- Il génère également de manière synchrone des fichiers de déclaration .d.ts complets, en utilisant des tuples nommés TypeScript pour préserver tous les noms de champs, les types constants d'index de champ et les définitions de variantes d'énumération.
- Extrait les commentaires de documentation depuis le code source Rust et les transmet automatiquement aux fonctions, paramètres, structures, champs et variantes d'énumération dans les fichiers .js et .d.ts générés.

## Ergonomie du frontend

### Configuration d'exécution

L'exécution du frontend ./_.js exporte State, StatusError, ainsi que les hooks de configuration d'environnement suivants :

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Définir l'adresse de base de l'API ou le préfixe de route
setBase('/api')

// Optionnel : ajuster la limite de lot (par défaut : jusqu'à 64 éléments et 256 KiB par lot).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Enregistrer la logique de popup CAPTCHA asynchrone ; chaque déclenchement l'invoque séparément sans fusion
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Enregistrer un hook global pour les codes d'état ; la valeur retournée peut servir à se désabonner.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Appels métier et regroupement automatique

Les fonctions frontend générées se comportent de manière identique aux fonctions asynchrones classiques ; l'exécution maintient une file d'attente par route et permet de passer signal et en-têtes via un paramètre optionnel en fin de liste :

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Les appels vers la même route au sein de la même boucle d'événements sont automatiquement fusionnés en un seul PUT via des microtâches
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Les champs peuvent être accédés via la déstructuration ou des constantes d'index de structure, sans objets enveloppe supplémentaires
const [uid, name] = user
console.log(uid, name, user[User.name])

// Les erreurs métier fortement typées sont automatiquement décodées puis levées
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Les pousses en streaming côté serveur renvoient un AsyncIterable et prennent en charge l'annulation active via AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Règles de regroupement et d'envoi direct :

- Les appels unaires sur la même route sont mis en file d'attente, et une microtâche est programmée sur le premier élément pour vider la file en bloc ; lorsque le nombre d'éléments en file ou le nombre d'octets encodés atteint la limite, le lot est envoyé immédiatement.
- Les appels de réessai transportant l'en-tête de captcha c, les surcharges dépassant le seuil d'octets par lot unique, ainsi que les appels en streaming côté serveur contournent automatiquement la file d'attente par lots et émettent des requêtes PUT indépendantes, empêchant ainsi qu'une annulation côté frontend d'une requête en streaming ne coupe prématurément des appels courts présents dans le même lot.

## Cache dynamique de certificats

Pour les scénarios TLS et QUIC multi-domaines, il fournit un contrat de chargement de certificats ainsi qu'un cache sans verrou à cœur unique :

- Adaptation du stockage découplée : hio_cert_trait::CertLoader n'exige pas de contrainte Send, ce qui permet à la couche sous-jacente de détenir directement un pool de connexions local au thread ; load accepte un SNI optionnel (renvoie CertScope::Default en l'absence de SNI) et prend en charge les portées Exact et Wildcard.
- Fusion et éviction simultanées : hio_cert::CertStore est partagé via un Rc par cœur ; les chargements à froid simultanés pour un même domaine sont fusionnés en une seule requête amont avec contrôle du délai d'attente ; il prend en charge les politiques d'éviction S3-FIFO et LRU, le cache négatif pour les résultats vides et les erreurs, ainsi qu'un nettoyage périodique en arrière-plan.
- Suppression sécurisée en cas d'expiration : lorsqu'un certificat expiré est détecté, un ExpiredCert contenant l'empreinte SHA-256 du certificat feuille est transmis à CertLoader::remove, ce qui empêche la suppression accidentelle d'un certificat fraîchement émis lors d'un renouvellement simultané.
- Réutilisation inter-protocoles : le même CertStore génère et met en cache les configurations serveur TCP et QUIC via resolve_tcp et resolve_quic, conformément aux listes ALPN configurées, et implémente l'interface SniResolve pour une intégration directe avec le handshake TLS.

## Arrêt progressif et redémarrages sans interruption

### Signaux d'arrêt et vidage des connexions

Le serveur surveille les signaux d'interruption et de terminaison via hio_signal::ShutdownFlag (Server::with_shutdown_flag ou la façade Server::with_ctrl_c) :

- Dès réception du signal, cesse immédiatement d'accepter de nouvelles connexions, réveille et ferme les connexions longues en attente ; envoie simultanément des cadres GOAWAY aux connexions HTTP/2 et HTTP/3 actives pour notifier les clients de migrer.
- Attend que les requêtes en cours et les flux actifs se terminent naturellement dans la fenêtre définie par drain_timeout, puis libère progressivement les connexions restantes et termine le processus en cas d'expiration du délai.

### Redémarrage à chaud sous Linux et intégration avec systemd

Visant une architecture Linux à boucle d'événements indépendante par cœur, hio_restart et hio_quic_dcid travaillent ensemble pour réaliser un redémarrage à chaud sans perte de paquets :

- Fractionnement du trafic au niveau du noyau et migration TCP : chaque cœur de travail écoute sur le port via SO_REUSEPORT ; sous Linux, KernelRouter crée une carte partagée et y attache un BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Une fois la nouvelle instance prête, la génération active_gen est basculée pour acheminer les nouvelles connexions vers le nouveau processus, tandis que net.ipv4.tcp_migrate_req migre les connexions en cours de handshake qui n'ont pas encore été récupérées par accept.
- Acheminement QUIC basé sur le DCID : le serveur QUIC encode la version magique, le numéro de génération et l'ID du cœur de travail dans l'identifiant de connexion de destination DcidRoute. Pendant la fenêtre de mise à niveau, le programme eBPF achemine les paquets de handshake à long en-tête vers la nouvelle génération, et les paquets de données à court en-tête portant l'ancienne génération vers le cœur correspondant de l'ancien processus, qui coopère en émettant un GOAWAY HTTP/3 pour guider la migration du client.
- Flux de coordination avec systemd : l'unité de service utilise le mode Type=notify ; SdNotify signale les états Ready, Reloading et Stopping à systemd, puis transmet le descripteur de fichier de la carte BPF via un socket de domaine Unix avant d'informer l'ancienne instance de procéder à la vidange.
- Machine de développement et repli en environnement restreint : sous macOS ou dans des environnements dépourvus des privilèges CAP_BPF / CAP_NET_ADMIN, le système passe automatiquement à une transmission du descripteur de fichier d'écoute via un socket de domaine Unix SCM_RIGHTS (handoff_listener) et achève la vidange des connexions en coordination avec GOAWAY.

## Construction de cet espace de travail

Les crates dépendent du temps d'exécution via une exigence `path` associée à une `version` de registre ; une copie de [hio](https://atomgit.com/net3/hio) doit donc se trouver à côté de ce dépôt. `cargo publish` supprime le chemin et conserve l'exigence de version, de sorte que l'organisation locale ne modifie pas la version publiée.
