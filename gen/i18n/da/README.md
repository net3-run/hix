[![licens](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Et makrofrit scanning- og kodegenereringsværktøj til hio-API-støtten.

Det læser Rust-kildekode fra en konventionel mappe, opløser alle trådformattyper, der kan nås fra offentlige async-funktioner, og udskriver en stabil Rust-dispatcher samt browsermoduler til kodning/afkodning, som er bytekompatible med Rust icode.

## Installation

```sh
cargo install --path gen
```

## Brug

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametre:

- `<api_dir>`: Mappen, der indeholder `mod.rs` eller `lib.rs`; hvert offentligt undermodul heri svarer til en routegruppe.
- `--rs`: Outputmappe til `func.rs`, `mod.rs` og filer med dispatcher for hver rute.
- `--js`: Outputmappe til kodning/afkodningsmoduler, konstanter og `.d.ts`-erklæringer.
- `--runtime`: Importsti til frontend-runtime, standardværdi `./_.js`.
- `--icode-pkg`: Pakkenavn eller kildesti til frontend icode-runtime, standardværdi `@i18n.site/icode`.
- `--bigint-type`: Typealiaser, der skal kortlægges til `u64n` eller `i64n` BigInt-kodning/afkodning; kan angives gentagne gange eller adskilt med komma.

## Scanningkonventioner

Ruter er offentlige undermoduler under `api_dir`; hver offentlig `async fn` i et modul er et interface, og parameterrækkefølgen bestemmer rækkefølgen i trådformatet. Indlejrede offentlige moduler under en rute forbliver i den routegruppe.

Frameworkparametre udelades fra frontend-signaturer:

- `&Ctx`.
- `SetCookie` og `SetHeader`—hvis enten forekommer, markeres interfacet som skrivende til svarheaders.
- `Ext<T>`—udtrækkes fra forespørgselssammenhængen og overføres som `Ext(Rc<T>)`.
- `StreamTx<T>`—markerer interfacet som et server-side streamingkald; indtypen er `T`.

Alle øvrige parametre er forretningsmæssige inputparametre. Funktionen returnerer `hio_api_core::Result<T>` eller `hio_api_core::Result<T, E>`; streamingfunktioner returnerer `hio_api_core::Result<()>` eller `hio_api_core::Result<(), E>`. Indgangsparametre af typen `Result<T, E>` på trådniveau eller streamelementer skal eksplicit angive begge typeparametre og gengives som `core::result::Result`.

Stierne til de genererede artefakter skal være ASCII. Efter ASCII-kasfoldning tjekkes stierne for duplikater mod indbyggede filer og mod hinanden; ikke-ASCII-stier eller konflikter afbryder processen, før nogen filer skrives.

## Stabil funktionsnummerering

Før generering læses den tidligere `Func`-enum. Eksisterende varianter bevarer deres numre; slettede varianter gemmes som `// Variant = Id,`-kommentarer; nye varianter fortsætter efter det højeste historiske nummer. Numre tildeles aldrig andre funktioner, så ældre klienter forbliver kompatible under canary-opgraderinger. Numrene kommer udelukkende fra `func.rs` i outputmappen: Hvis den mangler, mens andre genererede filer stadig findes, er ulæselige eller ikke kan parses, mislykkes genereringen straks i stedet for at omnummerere; at slette hele outputmappen er den eksplicitte måde at omnummerere på.

## Indpakning af inputparametre

Forretningsinputparametre afkodes ensartet ét enkelt sted:

- Ingen forretningsinputparametre: Anmodningens payload er tom.
- Det eneste forretningsinput er en struct: Structen afkodes direkte.
- Det eneste forretningsinput er en skalar, en container, en tuple eller en enum, eller der er flere input: Der genereres en skjult `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str`-lån bevares, så wrapper-structen medfører en levetid; `&[u8]` gemmes som `Vec<u8>` og lånes igen ved kaldetidspunktet.
- Efterfølgende `Option<T>`-felter får automatisk `#[icode(default)]`, så ældre klienter kan udelade dem.

Hver rute genererer desuden en `Service`, der implementerer `RpcHandler`, samt en `service()`-konstruktor til brug med `Router::put`.

## Typeernåbarhed

Scanneren sporer `mod`, `use` og `pub use` langs inputparametre, returværdier, streamingposter og forretningsfejl, dækker stiafhængigheder inden for arbejdsområdet og genererer kun typer, der faktisk er nåbare.

- Generiske structs og enums monomorfiseres ud fra deres konkrete typeargumenter.
- `type`-aliaser udvides automatisk; aliaser angivet via `--bigint-type` genererer ikke filer og bruger BigInt-kodningen direkte.
- `#[icode(skip)]`, `#[icode(default)]` og den bogstavelige `#[icode(default = ...)]` på felt-niveau synkroniseres ind i skemaet; en ren `#[icode(default)]` udledes kun fra en `Default::default()`, der kan gengives statisk.
- Både `#[icode(...)]` på container-niveau og felt-niveau fortolkes strengt; ukendte attributter og `default = ...` giver altid fejl.
- Generering mislykkes med kildefilen og linjenummeret, når en `Default`-implementering er håndskrevet, en enum mangler `#[default]` eller har flere, et `Result`-felt er til stede, standardværdien ikke er en literal, et felt uden en eksplicit standardværdi følger efter et standardfelt, eller en nåbar type mangler `Encode`-/`Decode`-afledninger.

## Frontend-artefakter

Frontend-artefakter afspejler `icode.js`:

- Gentagne sammensatte udtryk ekstraheres til `_e.js` og `_d.js` og markeres med `/*#__PURE__*/`; typer med identiske wireformater inden for samme namespace re-eksporterer den første codec direkte.
- Hver navngivet type genererer `<Name>E.js` og `<Name>D.js`.
- Struct-feltindekser eksporteres som `export const Name = { field: 0 }`; enum-variantnumre eksporteres på samme måde.
- Hver rute genererer `<route>.js`, importerer `req` og `stream` fra `--runtime` og binder funktionsnummeret, inputkoderen, resultatafkoderen og fejlafkoderen.
- `ty.d.ts` deklarerer navngivne struct-tupler, læsebeskyttede indekskonstanter, enum-unioner og varianter, der bærer payload.
- `///`-dokumentationskommentarer videreføres til JS og `.d.ts` og konverteres til JSDoc.

## Begrænsninger

- `HashMap` og `HashSet` har ingen icode-codec; brug i stedet `BTreeMap` og `BTreeSet`.
- Rekursive typer afvises, fordi den genererede JS-codec ikke kan udtrykke cyklusser.
- `&[u8]`-input afkodes som `Vec<u8>` i wrapperstrukturen og genlånas ved kaldetid, fordi icode ikke har en afkoder for lånte byte-segmenter.
- `Cow` understøtter kun `str`; eksplicitte livstider tillader kun `'_`, mens `'static` og navngivne livstider afvises; input med mutabelt lån understøttes ikke.
- `cfg` og `cfg_attr` kan ikke bruges til at begrænse API-elementer, struct-felter eller enum-varianter; generatoren kan ikke evaluere den ønskede feature på kommandolinjen og rapporterer en fejl med placeringen i kildekoden.
