[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglais](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Chinois simplifié](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Outil de balayage sans macro et de génération de code pour la pile technique de l'API hio.

Il lit le code source Rust situé dans un répertoire conventionnel, analyse tous les types de format linéaire accessibles à partir des fonctions asynchrones publiques, puis produit un répartiteur Rust stable ainsi qu'un module de codage-décodage pour navigateur compatible au niveau des octets avec l'icode Rust.

## Installation

```sh
cargo install --path gen
```

## Utilisation

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paramètres :

- `<api_dir>` : répertoire contenant `mod.rs` ou `lib.rs` ; chaque sous-module public qu'il contient correspond à un groupe de routes.
- `--rs` : répertoire de sortie pour `func.rs`, `mod.rs` et les répartiteurs de routes.
- `--js` : répertoire de sortie pour les modules de codage-décodage, les constantes et les déclarations `.d.ts`.
- `--runtime` : chemin d'importation du temps d'exécution front-end, par défaut `./_.js`.
- `--icode-pkg` : nom du paquet ou chemin source du temps d'exécution icode front-end, par défaut `@i18n.site/icode`.
- `--bigint-type` : alias de type devant être mappé au codage-décodage BigInt `u64n` ou `i64n` ; peut être spécifié plusieurs fois ou les valeurs peuvent être séparées par des virgules.

## Convention de balayage

Les routes sont des sous-modules publics situés dans `api_dir`. Chaque `async fn` publique d'un module constitue une interface, et l'ordre des paramètres correspond à l'ordre du format linéaire. Les modules publics imbriqués sous une route appartiennent toujours au même groupe de routes.

Les paramètres du framework ne figurent pas dans la signature front-end :

- `&Ctx`.
- `SetCookie` et `SetHeader` : la présence de l'un ou l'autre marque l'interface comme écrivant des en-têtes de réponse.
- `Ext<T>` : extrait du contexte de requête puis transmis sous la forme `Ext(Rc<T>)`.
- `StreamTx<T>` : marque l'interface comme appel en flux côté serveur, avec `T` comme type d'élément.

Tous les autres paramètres sont des entrées métier. La fonction retourne `hio_api_core::Result<T>` ou `hio_api_core::Result<T, E>` ; les fonctions en flux retournent `hio_api_core::Result<()>` ou `hio_api_core::Result<(), E>`. Les entrées `Result<T, E>` au niveau du format linéaire ou les éléments de flux doivent spécifier les deux paramètres de type et être rendus sous la forme `core::result::Result`.

Les chemins des produits générés doivent être en ASCII. Après pliage de la casse selon les règles ASCII, ces chemins sont comparés aux fichiers intégrés ainsi qu'entre eux ; tout chemin non ASCII ou tout conflit entraîne l'arrêt du processus avant toute écriture de fichier.

## Numérotation stable des fonctions

Avant la génération, l'énumération `Func` de la précédente exécution est lue. Les variantes existantes conservent leur numéro, les variantes supprimées sont conservées sous forme de commentaire `// Variant = Id,`, et les nouvelles variantes reçoivent des numéros consécutifs à partir du plus grand numéro historique. Les numéros ne sont jamais réattribués à d'autres fonctions, ce qui garantit la compatibilité des anciens clients pendant les mises à jour progressives. La numérotation ne provient que du fichier `func.rs` du répertoire de sortie : si ce fichier est absent alors que d'autres fichiers générés existent, sont illisibles ou non analysables, la génération échoue sans réattribution de numéros ; supprimer l'intégralité du répertoire de sortie est la seule manière de procéder explicitement à une nouvelle numérotation.

## Encapsulation des entrées

Toutes les entrées métier sont décodées en un seul point :

- Aucune entrée métier : la charge utile de la requête est vide.
- Seule entrée métier de type structure : la structure est directement décodée.
- Seule entrée métier de type scalaire, conteneur, tuple ou énumération, ou présence de plusieurs entrées : une structure cachée `#[derive(icode::Decode)] struct __<Route><Fn>Args` est générée.
- `&str` conserve son emprunt, ce qui impose une durée de vie à la structure d'encapsulation ; `&[u8]` est stocké sous forme de `Vec<u8>` et emprunté au moment de l'appel.
- Les `Option<T>` consécutifs en fin de liste reçoivent automatiquement `#[icode(default)]`, ce qui permet aux anciens clients de les omettre.

Chaque route génère également un `Service` implémentant `RpcHandler` ainsi qu'un constructeur `service()` utilisable avec `Router::put`.

## Accessibilité des types

Le balayeur suit les `mod`, `use` et `pub use` à travers les entrées, les valeurs de retour, les éléments de flux et les erreurs métier, en couvrant les dépendances de chemin de l'espace de travail concerné, afin de ne générer que les types réellement accessibles.

- Les structures et énumérations génériques sont monomorphisées selon leurs arguments concrets.
- Les alias `type` sont automatiquement développés ; les alias spécifiés avec `--bigint-type` ne génèrent aucun fichier et utilisent directement le codage-décodage BigInt.
- Les attributs `#[icode(skip)]`, `#[icode(default)]` et la forme littérale `#[icode(default = ...)]` appliqués aux champs sont synchronisés dans le schéma ; un simple `#[icode(default)]` est interprété uniquement à partir de `Default::default()` lorsqu'il peut être reproduit de manière statique.
- Tous les attributs `#[icode(...)]` au niveau du conteneur ou du champ sont analysés de manière stricte ; les attributs inconnus ainsi que `default = ...` génèrent systématiquement une erreur.
- La génération échoue et indique le fichier d'origine ainsi que le numéro de ligne dans les cas suivants : implémentation manuelle de `Default`, énumération manquant ou comportant plusieurs `#[default]`, champ de type `Result`, valeur par défaut non littérale, champ non marqué par défaut situé après un champ doté d'une valeur par défaut, ou type accessible ne dérivant pas `Encode` ou `Decode`.

## Produits front-end

Les produits front-end sont conformes à `icode.js` :

- Les expressions composées dupliquées sont extraites dans `_e.js` et `_d.js` et marquées par `/*#__PURE__*/` ; dans un même espace de noms, les types identiques au niveau du format linéaire réexportent directement le premier codeur-décodeur.
- Chaque type nommé génère un fichier `<Name>E.js` et un fichier `<Name>D.js>`.
- Les index des champs de structure sont exportés sous la forme `export const Name = { field: 0 }` ; les numéros des variantes d'énumération sont également exportés.
- Chaque route génère un fichier `<route>.js` qui importe `req` et `stream` depuis `--runtime` et lie le numéro de la fonction, le codeur d'entrées, le décodeur de résultats et le décodeur d'erreurs.
- `ty.d.ts` déclare les tuples nommés des structures, les constantes d'index en lecture seule, les unions d'énumération et les variantes avec charge utile.
- Les commentaires `///` sont transmis à JS et aux fichiers `.d.ts`, où ils sont convertis en JSDoc.

## Limites

- `HashMap` et `HashSet` ne disposent pas de codage/décodage icode ; veuillez utiliser `BTreeMap` et `BTreeSet` à la place.
- Les types récursifs sont rejetés, car le codage/décodage JS généré ne peut pas exprimer de cycle.
- Les paramètres d'entrée de type `&[u8]` sont décodés en `Vec<u8>` dans la structure d'emballage, puis empruntés au moment de l'appel, car icode ne dispose pas de décodeur pour les tranches d'octets empruntées.
- `Cow` ne prend en charge que `str` ; les durées de vie explicites se limitent à `'_` ; `'static` et les durées de vie nommées sont rejetées ; les paramètres d'entrée empruntés mutables ne sont pas pris en charge.
- `cfg` et `cfg_attr` ne peuvent pas conditionner les éléments d'API, les champs de structure ou les variantes d'énumération ; le générateur ne peut pas évaluer la feature cible en ligne de commande et produira une erreur avec l'emplacement dans le code source.
