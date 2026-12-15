[![lisens](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Eit skanne- og kodegenereringsverktøy utan makroar for hio API-stakken.

Det les Rust-kildekode frå ein konvensjonell katalog, løyser alle tråformattypar som er tilgjengelege frå offentlege async-funksjonar, og skriv ut ein stabil Rust-dispatcher saman med nettlesarmodular for koding og dekoding som er bytekompatible med Rust icode.

## Installasjon

```sh
cargo install --path gen
```

## Bruk

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrar:

- `<api_dir>`: Katalogen som inneheld `mod.rs` eller `lib.rs`; kvar offentleg undermodul der inne svarer til ei rutegruppe.
- `--rs`: Utdatakatalog for `func.rs`, `mod.rs` og dispatcherfiler per rute.
- `--js`: Utdatakatalog for koding-/dekodingsmodular, konstantar og `.d.ts`-deklarasjonar.
- `--runtime`: Importsti til frontend-runtime, standard `./_.js`.
- `--icode-pkg`: Pakkenamn eller kildesti for frontend-icode-runtime, standard `@i18n.site/icode`.
- `--bigint-type`: Typealiasar som skal kartleggjast til `u64n` eller `i64n` BigInt-koding/dekoding; kan angjast fleire gonger eller skilje med komma.

## Skannekonvensjonar

Ruter er offentlege undermodular under `api_dir`; kvar offentleg `async fn` i ein modul er eit grensesnitt, og rekkjefølgja på parametrane definerer rekkjefølgja i tråformatet. Innbygd offentlege modular under ei rute høyrer framleis til den rutegruppa.

Rammeverkparametrar blir utelatt frå frontend-signaturar:

- `&Ctx`.
- `SetCookie` og `SetHeader`—dersom noko av desse finst, blir grensesnittet merka som skriving av responshovud.
- `Ext<T>`—henta frå førespørselskonteksten og sendt inn som `Ext(Rc<T>)`.
- `StreamTx<T>`—merkar grensesnittet som serverstyrt strømningskall; inntypen er `T`.

Alle andre parametrar er forretningsinndata. Funksjonen returnerer `hio_api_core::Result<T>` eller `hio_api_core::Result<T, E>`; strømningsfunksjonar returnerer `hio_api_core::Result<()>` eller `hio_api_core::Result<(), E>`. Trålnivå-`Result<T, E>`-inndata eller strømelement må uttrykkeleg oppge begge typeparametrane og blir vist som `core::result::Result`.

Stier for genererte artefakter må være ASCII. Etter ASCII case folding kontrolleres stier for duplikater mot innebygde filer og mot hverandre; ikke-ASCII-stier eller konflikter avbryter før noen filer skrives.

## Stabil funksjonsnummerering

Før generering leses den foregående `Func`-enumerasjonen. Eksisterende varianter beholder tallene sine; slettede varianter beholdes som `// Variant = Id,`-kommentarer; nye varianter fortsetter etter det høyeste historiske tallet. Tall tildeles aldri på nytt til andre funksjoner, slik at gamle klienter forblir kompatible under kanary-oppgraderinger. Tallene kommer kun fra `func.rs` i utdatamappen: hvis denne mangler mens andre genererte filer fortsatt finnes, er ulesbare eller ikke kan parses, mislykkes genereringen umiddelbart i stedet for å renummerere; å slette hele utdatamappen er den eksplisitte måten å renummerere på.

## Innpakking av inndata-parametere

Forretningsinndata-parametere dekodes enhetlig på ett enkelt sted:

- Ingen forretningsinndata-parametere: forespørselslasten er tom.
- Den eneste forretningsinndataen er en struktur: strukturen dekodes direkte.
- Den eneste forretningsinndataen er en skalar, beholder, tupel eller enum, eller det finnes flere inndata: en skjult `#[derive(icode::Decode)] struct __<Route><Fn>Args` genereres.
- `&str`-lån bevares, slik at innpakningsstrukturen bærer en levetid; `&[u8]` lagres som `Vec<u8>` og lånes på nytt ved anropstidspunktet.
- Påfølgende sammenhengende `Option<T>`-felter får automatisk `#[icode(default)]`, slik at eldre klienter kan utelate dem.

Hver rute genererer også en `Service` som implementerer `RpcHandler` og en `service()`-konstruktør for bruk med `Router::put`.

## Typenåbarhet

Skanneren sporer `mod`, `use` og `pub use` langs inndata-parametere, returverdier, strømningsposter og forretningsfeil, dekker stiavhengigheter innen arbeidsområdet, og genererer kun faktisk nåbare typer.

- Generiske strukturer og enumer monomorfiseres basert på de konkrete typeargumentene.
- `type`-aliaser utvides automatisk; aliaser spesifisert via `--bigint-type` genererer ikke filer og bruker BigInt-kodeken direkte.
- Felt-nivå `#[icode(skip)]`, `#[icode(default)]` og det bokstavelige `#[icode(default = ...)]` synkroniseres inn i skjemaet; en ren `#[icode(default)]` utledes kun fra en `Default::default()` som kan reproduseres statisk.
- Både `#[icode(...)]` på beholder-nivå og felt-nivå parses strengt; ukjente attributter og `default = ...` gir alltid feil.
- Generering mislykkes med kildefil og linjenummer når en `Default`-implementasjon er skrevet manuelt, en enum mangler `#[default]` eller har flere, et `Result`-felt er til stede, standardverdien ikke er en literale, et felt uten eksplisitt standardverdi følger et standardfelt, eller en nåbar type mangler `Encode`/`Decode`-avledninger.

## Frontend-artefakter

Frontend-artefakter speiler `icode.js`:

- Gjentatte sammensatte uttrykk trekkes ut i `_e.js` og `_d.js` og merkes med `/*#__PURE__*/`; typer med identiske wireformater innenfor samme namespace re-eksporterer den første kodeken direkte.
- Hver navngitt type genererer `<Name>E.js` og `<Name>D.js`.
- Struct-feltindekser eksporteres som `export const Name = { field: 0 }`; enum-variantnumre eksporteres på samme måte.
- Hver rute genererer `<route>.js`, importerer `req` og `stream` fra `--runtime`, og binder funksjonsnummer, inndata-encoder, resultat-decoder og feil-decoder.
- `ty.d.ts` deklarerer navngitte tuple-strukturer, skrivebeskyttede indekskonstanter, enum-unioner og varianter med nyttelast.
- `///`-dokumentasjonskommentarer videreføres til JS og `.d.ts` og konverteres til JSDoc.

## Begrensninger

- `HashMap` og `HashSet` har ingen icode-kodek; bruk `BTreeMap` og `BTreeSet` i stedet.
- Rekursive typer avvises fordi den genererte JS-kodeken ikke kan uttrykke sykluser.
- `&[u8]`-inndata avkodes som `Vec<u8>` i wrapper-strukturen og lånes på nytt ved anropstidspunktet, fordi icode ikke har en avkoder for lånte byte-sekvenser.
- `Cow` støtter bare `str`; eksplisitte livstider tillater bare `'_`, mens `'static` og navngitte livstider avvises; inndata med mutabelt lån støttes ikke.
- `cfg` og `cfg_attr` kan ikke brukes til å avgrense API-elementer, struct-felt eller enum-varianter; generatoren kan ikke evaluere målfunksjonen på kommandolinjen og vil rapportere en feil med kildekodens plassering.
