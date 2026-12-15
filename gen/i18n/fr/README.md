[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Anglais](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Chinois simplifié](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Un outil d'analyse sans macro et de génération de code pour la pile API hio.

Il lit le code source Rust d'un répertoire conventionnel, résout tous les types de format de transmission accessibles depuis les fonctions async publiques, puis génère un répartiteur Rust stable ainsi que des modules d'encodage/décodage pour navigateur compatibles au niveau des octets avec icode Rust.

## Installation

```sh
cargo install --path gen
```

## Utilisation

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paramètres :

- `<api_dir>` : Répertoire contenant `mod.rs` ou `lib.rs` ; chaque sous-module public qu'il contient correspond à un groupe de routes.
- `--rs` : Répertoire de sortie pour `func.rs`, `mod.rs` et les fichiers de répartiteur par route.
- `--js` : Répertoire de sortie pour les modules d'encodage/décodage, les constantes et les déclarations `.d.ts`.
- `--runtime` : Chemin d'importation du runtime frontend, par défaut `./_.js`.
- `--icode-pkg` : Nom du paquet ou chemin source du runtime icode frontend, par défaut `@i18n.site/icode`.
- `--bigint-type` : Alias de types à mapper vers l'encodage/décodage BigInt `u64n` ou `i64n` ; peut être spécifié plusieurs fois ou séparé par des virgules.

## Conventions d'analyse

Les routes sont des sous-modules publics situés sous `api_dir` ; chaque `async fn` publique dans un module constitue une interface, et l'ordre des paramètres définit l'ordre du format de transmission. Les modules publics imbriqués au sein d'une route restent dans ce même groupe de routes.

Les paramètres du framework sont exclus des signatures frontend :

- `&Ctx`.
- `SetCookie` et `SetHeader` — si l'un ou l'autre apparaît, l'interface est marquée comme écrivant des en-têtes de réponse.
- `Ext<T>` — extrait du contexte de la requête et transmis sous la forme `Ext(Rc<T>)`.
- `StreamTx<T>` — indique que l'interface correspond à un appel en streaming côté serveur ; le type d'entrée est `T`.

Tous les autres paramètres sont des paramètres d'entrée métier. La fonction retourne `hio_api_core::Result<T>` ou `hio_api_core::Result<T, E>` ; les fonctions en streaming retournent `hio_api_core::Result<()>` ou `hio_api_core::Result<(), E>`. Les paramètres d'entrée ou les éléments de flux de type `Result<T, E>` au niveau du protocole doivent spécifier explicitement les deux paramètres de type et sont rendus sous la forme `core::result::Result`.

Les chemins des artefacts générés doivent être en ASCII. Après conversion en minuscules ASCII, les chemins sont vérifiés pour détecter les doublons par rapport aux fichiers intégrés et entre eux ; les chemins non ASCII ou les conflits entraînent un arrêt avant toute écriture de fichiers.

## Numérotation stable des fonctions

Avant la génération, l'énumération `Func` précédente est lue. Les variantes existantes conservent leurs numéros ; les variantes supprimées sont conservées sous forme de commentaires `// Variant = Id,` ; les nouvelles variantes se poursuivent après le numéro historique le plus élevé. Les numéros ne sont jamais réattribués à d'autres fonctions, de sorte que les anciens clients restent compatibles lors des mises à jour canariennes. Les numéros proviennent uniquement de `func.rs` dans le répertoire de sortie : si ce fichier est absent alors que d'autres fichiers générés sont encore présents, illisibles ou non analysables, la génération échoue immédiatement au lieu de renuméroter ; la suppression complète du répertoire de sortie est la manière explicite de renuméroter.

## Encapsulation des paramètres d'entrée

Les paramètres d'entrée métier sont décodés de manière uniforme en un seul point :

- Aucun paramètre d'entrée métier : la charge utile de la requête est vide.
- Le seul paramètre d'entrée métier est une structure : la structure est décodée directement.
- Le seul paramètre d'entrée métier est un scalaire, un conteneur, un tuple ou une énumération, ou il y a plusieurs entrées : une structure cachée `#[derive(icode::Decode)] struct __<Route><Fn>Args` est générée.
- Les emprunts `&str` sont préservés, de sorte que la structure d'encapsulation porte une durée de vie ; `&[u8]` est stocké sous forme de `Vec<u8>` et ré-emprunté au moment de l'appel.
- Les champs consécutifs finaux de type `Option<T>` reçoivent automatiquement `#[icode(default)]`, permettant ainsi aux anciens clients de les omettre.

Chaque route génère également un `Service` implémentant `RpcHandler` et un constructeur `service()` à utiliser avec `Router::put`.

## Atteignabilité des types

L'analyseur suit les `mod`, `use` et `pub use` le long des paramètres d'entrée, des valeurs de retour, des entrées de streaming et des erreurs métier, couvrant les dépendances de chemin au sein de l'espace de travail, et ne génère que les types véritablement atteignables.

- Les structures et énumérations génériques sont monomorphisées en fonction de leurs arguments de type concrets.
- Les alias de type `type` sont automatiquement développés ; les alias spécifiés via `--bigint-type` ne génèrent pas de fichiers et utilisent directement le codeur BigInt.
- Les attributs au niveau des champs `#[icode(skip)]`, `#[icode(default)]` et le littéral `#[icode(default = ...)]` sont synchronisés dans le schéma ; un simple `#[icode(default)]` n'est dérivé que d'un `Default::default()` pouvant être reproduit statiquement.
- Les attributs `#[icode(...)]` au niveau du conteneur et des champs sont strictement analysés ; les attributs inconnus et `default = ...` produisent toujours des erreurs.
- La génération échoue avec le fichier source et le numéro de ligne lorsque la implémentation `Default` est écrite manuellement, qu'une énumération ne possède pas `#[default]` ou en possède plusieurs, qu'un champ de type `Result` est présent, que la valeur par défaut n'est pas une littérale, qu'un champ sans valeur par défaut explicite suit un champ par défaut, ou qu'un type accessible ne dispose pas des dérivés `Encode`/`Decode`.

## Artéfacts frontend

Les artéfacts frontend reflètent `icode.js` :

- Les expressions composées répétées sont extraites dans `_e.js` et `_d.js`, marquées avec `/*#__PURE__*/` ; les types ayant des formats de sérialisation identiques au sein du même espace de noms réexportent directement le premier codec.
- Chaque type nommé génère `<Name>E.js` et `<Name>D.js`.
- Les indices des champs de structure sont exportés sous la forme `export const Name = { field: 0 }` ; les numéros des variantes d'énumération sont exportés de manière similaire.
- Chaque route génère `<route>.js`, en important `req` et `stream` depuis `--runtime`, et en liant le numéro de fonction, l'encodeur d'entrée, le décodeur de résultat et le décodeur d'erreur.
- `ty.d.ts` déclare des tuples nommés de structures, des constantes d'index en lecture seule, des unions d'énumérations et des variantes transportant une charge utile.
- Les commentaires de documentation `///` sont conservés dans le JS et le `.d.ts`, convertis en JSDoc.

## Limitations

- `HashMap` et `HashSet` ne disposent pas de codec icode ; utilisez plutôt `BTreeMap` et `BTreeSet`.
- Les types récursifs sont rejetés car le codec JS généré ne peut pas exprimer les cycles.
- Les entrées de type `&[u8]` sont décodées en `Vec<u8>` dans la structure enveloppe et réempruntées au moment de l'appel, car icode ne dispose d'aucun décodeur pour les tranches d'octets empruntées.
- `Cow` ne prend en charge que `str` ; les durées de vie explicites n'autorisent que `'_`, tandis que `'static` et les durées de vie nommées sont rejetées ; les entrées d'emprunt mutable ne sont pas prises en charge.
- `cfg` et `cfg_attr` ne peuvent pas être utilisés pour conditionner les éléments d'API, les champs de structure ou les variantes d'énumération ; le générateur ne peut pas évaluer la fonctionnalité cible en ligne de commande et signalera une erreur avec l'emplacement du code source.
