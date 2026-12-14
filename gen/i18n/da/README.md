[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Værktøj til makroløs scanning og kodegenerering for hio API-teknologistakken.

Det læser Rust-kildekode i et aftalt katalog, analyserer alle linjformat-typer, der kan nås via offentlige asynkrone funktioner, og udskriver en stabil Rust-dispatcher samt browsermoduler til kodning og afkodning, der er bytekompatible med Rust icode.

## Installation

```sh
cargo install --path gen
```

## Brug

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametre:

- `<api_dir>`: Katalog, der indeholder `mod.rs` eller `lib.rs`. Hver offentlig undermodul i kataloget svarer til en rutegruppe.
- `--rs`: De udsk
- `--js`: Katalog med kodnings-/afkodningsmoduler, konstanter og `.d.ts`-deklarationskatalog i output.
- `--runtime`: Importsti til frontend-runtime, standard er `./_.js`.
- `--icode-pkg`: Pakkenavn eller kildekodesti til frontend-icode-runtime, standard er `@i18n.site/icode`.
- `--bigint-type`: Typealiaser, der skal mappes til `u64n`- eller `i64n`-BigInt-kodning/-afkodning. Kan angives flere gange eller adskilles med kommaer.

## Scan-konventioner

Ruter er offentlige undermoduler under `api_dir`. Hver offentlig `async fn` i et modul er et interface, og parameterrækkefølgen svarer til linjeformatets rækkefølge. Offentlige moduler, der er indlejret under en rute, tilhører stadig den pågældende rutegruppe.

Frameworkparametre medtages ikke i frontend-signaturen:

- `&Ctx`.
- `SetCookie` og `SetHeader`: Hvis en af dem forekommer, markeres interfacet som skriftligt til responseheaders.
- `Ext<T>`: Hentes fra forespørgselssammenhængen og overføres som `Ext(Rc<T>)`.
- `StreamTx<T>`: Markerer interfacet som server-side streamingkald med elementtypen `T`.

Alle øvrige parametre er forretningsinddata. Funktionen returnerer `hio_api_core::Result<T>` eller `hio_api_core::Result<T, E>`, mens streamingfunktioner returnerer `hio_api_core::Result<()>` eller `hio_api_core::Result<(), E>`. `Result<T, E>`-inddata eller streamingelementer på linjeniveau skal angive begge typeparametre og gengives som `core::result::Result`.

Stierne til de genererede outputfiler skal være ASCII. Når stierne er normaliseret ved ASCII-bogstavfoldning, kontrolleres de mod indbyggede filer og mod hinanden. Ikke-ASCII-stier eller konflikter medfører, at processen afbrydes, før nogen filer skrives.

## Stabile funktionsnumre

Før generering læses den seneste `Func`-enum. Eksisterende varianter bevarer deres numre, mens slettede varianter bevares som kommentaren `// Variant = Id,`. Nye varianter tildeles numre efter det højeste historiske nummer. Numre tildeles aldrig andre funktioner, og gamle klienter forbliver kompatible under gråskalaopgraderinger. Numrene afleds udelukkende fra `func.rs` i outputkataloget: Hvis den mangler, mens andre genererede filer stadig findes, eller hvis den ikke kan læses eller fortolkes, mislykkes genereringen direkte i stedet for at omnummerere. En eksplicit omnummerering kræver, at hele outputkataloget slettes.

## Indpakning af inddata

Forretningsinddata afkodes samlet ét sted:

- Ingen forretningsinddata: Forespørgselsbetningen er tom.
- Den eneste forretningsinddata er en struct: Strukten afkodes direkte.
- Den eneste forretningsinddata er en skalar, en container, en tuple eller en enum, eller der er flere inddata: Der genereres den skjulte `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` bevares som et lån, så indpakningsstrukten får derfor en livscyklus; `&[u8]` lagres som `Vec<u8>` og lånes først ved kaldet.
- Løbende `Option<T>`-parametre i slutningen tildeles automatisk `#[icode(default)]`, så gamle klienter kan udelade dem.

Hver rute genererer desuden en `Service`, der implementerer `RpcHandler`, samt en `service()`-konstruktor til brug i `Router::put`.

## Typeerreichbarhed

Scanneren følger `mod`, `use` og `pub use` gennem inddata, returværdier, streamingelementer og forretningsfejl. Den dækker stiafhængigheder i det pågældende workspace og genererer kun de typer, der faktisk er nåbare.

- Generiske structs og enums monotypificeres efter de konkrete argumenter.
- `type`-aliaser udvides automatisk; aliaser angivet med `--bigint-type` genererer ingen filer, men bruger direkte BigInt-kodning/-afkodning.
- `#[icode(skip)]`, `#[icode(default)]` og literalformen `#[icode(default = ...)]` på felter synkroniseres i schemaet. En alene stående `#[icode(default)]` afleds kun ud fra den `Default::default()`, der kan reproduceres statisk.
- `#[icode(...)]` på både container- og felt-niveau fortolkes strengt. Ukendte attributter og `default = ...` medfører altid en fejl.
- Hvis `Default` er håndskrevet, en enum mangler eller har flere `#[default]`, der er et `Result`-felt, standardværdien ikke er en literal, der efter et standardværdifelt følger et uflagget felt, eller en nåbar type mangler `Encode`- eller `Decode`-derive, mislykkes genereringen med angivelse af kildefil og linjenummer.

## Frontend-output

Frontend-outputet er målrettet `icode.js`:

- Dublerede sammensatte udtryk trækkes ud i `_e.js` og `_d.js` og markeres med `/*#__PURE__*/`. I samme navnerum geneksporteres den første kodnings-/afkodningsimplementering direkte, hvis linjeformatet er identisk.
- For hver navngivet type genereres `<Name>E.js` og `<Name>D.js`.
- Feltindekser i structs eksporteres som `export const Name = { field: 0 }`; numre for enumvarianter eksporteres på samme måde.
- Hver rute genererer `<route>.js`, som importerer `req` og `stream` fra `--runtime` og binder funktionsnummer, inddata-koder, resultat-afkoder og fejl-afkoder.
- `ty.d.ts` deklarerer navngivne tuples for structs, konstanter for læsebeskyttede indeks, enum-unioner samt varianter med payload.
- `///`-kommentarer overføres til JS og `.d.ts` og konverteres til JSDoc.

## Begrænsninger

- `HashMap` og `HashSet` understøtter ikke icode-kodning/afkodning; brug i stedet `BTreeMap` og `BTreeSet`.
- Rekursive typer afvises, fordi den genererede JS-kodning/afkodning ikke kan udtrykke cirkulære referencer.
- Indparametre af typen `&[u8]` afkodes som `Vec<u8>` i indpakningsstrukturer og lånes derefter ved anrop, fordi icode ikke har en afkoder til mutable byte-slices.
- `Cow` understøtter kun `str`; eksplicitte livscyklusser tillader kun `'_`; `'static` og navngivne livscyklusser afvises; indparametre med mutable referencer understøttes ikke.
- `cfg` og `cfg_attr` kan ikke anvendes til at gætte API-elementer, struktur-felter eller enum-varianter; generatoren kan ikke evaluere den ønskede feature fra kommandolinjen og rapporterer en fejl med kildekodelokation.
