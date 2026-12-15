[![lisens](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![forenkla kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Eit skannings- og kodegenereringsverktøy utan makroar for hio API-stakken.

Det les Rust-kjeldekode frå ein konvensjonell katalog, løyser alle trådformattypar som er nåbereige frå offentlege asynkrone funksjonar, og skriv ut ein stabil Rust-dispatcher saman med nettlesarmodular for koding og dekoding som er bytekompatible med Rust icode.

## Installasjon

```sh
cargo install --path gen
```

## Bruk

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrar:

- `<api_dir>`: Katalogen som inneheld `mod.rs` eller `lib.rs`; kvar offentleg undermodul der inne svarar til ei rutegruppe.
- `--rs`: Utdatakatalog for `func.rs`, `mod.rs` og dispatcherfilar for kvar rute.
- `--js`: Utdatakatalog for modular for koding og dekoding, konstantar og `.d.ts`-deklarasjonar.
- `--runtime`: Importsti for frontend-runtime, standardverdi `./_.js`.
- `--icode-pkg`: Pakkenamn eller kjeldesti for frontend-runtime for icode, standardverdi `@i18n.site/icode`.
- `--bigint-type`: Typealiasar som skal kartleggjast til `u64n` eller `i64n` for koding og dekoding av BigInt; kan oppførast fleire gonger eller skiljast med komma.

## Skanningskonvensjonar

Ruter er offentlege undermodular under `api_dir`; kvar offentleg `async fn` i ein modul er eit grensesnitt, og rekkjefølgja på parametrane fastset rekkjefølgja i trådformatet. Nysteikte offentlege modular under ei rute høyrer framleis til den rutegruppa.

Rammeverkparametrar blir utelate frå frontend-signaturane:

- `&Ctx`.
- `SetCookie` og `SetHeader`—dersom ein av dei finst, blir grensesnittet merkt som eitt som skriv responshovud.
- `Ext<T>`—hentas frå førespørselskonteksten og blir sendt inn som `Ext(Rc<T>)`.
- `StreamTx<T>`—merker grensesnittet som eitt strøymingskall på serversida; inntypen er `T`.

Alle andre parametrar er forretningsinndata. Funksjonen returnerer `hio_api_core::Result<T>` eller `hio_api_core::Result<T, E>`; strøymingsfunksjonar returnerer `hio_api_core::Result<()>` eller `hio_api_core::Result<(), E>`. Inndata av typen `Result<T, E>` på trådnivå eller strøymeelement må uttrykkeleg oppgi begge typeparametrane og blir vist som `core::result::Result`.

Stiar til genererte artefaktar må vere ASCII. Etter ASCII-bokstavfalding blir stiane kontrollerte for duplikatar mot innebygde filer og mot kvarandre; stiar som ikkje er ASCII, eller konflikter, avbryt før nokon filer blir skrivne.

## Stabil numrering av funksjonar

Før generering blir den tidlegare `Func`-enumen lese. Eksisterande variantar beheld nummera sine; sletta variantar blir haldne att som kommentarar i forma `// Variant = Id,`; nye variantar held fram etter det høgaste historiske talet. Nummer blir aldri tildelte andre funksjonar, slik at gamle klientar framleis er kompatible under kanary-oppgraderingar. Nummer kjem berre frå `func.rs` i utdatamappa: dersom denne manglar medan andre genererte filer framleis finst, ikkje kan lesast eller ikkje kan analyserast, mislykkast genereringa heilt i staden for å nummerere på nytt; å slette heile utdatamappa er den eksplisitte måten å nummerere på nytt.

## Innpakking av inndataparameterar

Forretningsinndataparameterar blir dekoda uniformt på eitt bestemt punkt:

- Ingen forretningsinndataparameterar: førespurnadsinnhaldet er tomt.
- Den einaste forretningsinndataen er ein struct: structen blir dekoda direkte.
- Den einaste forretningsinndataen er ein skalar, ein behaldar, ein tuple eller ein enum, eller det finst fleire inndata: ein skjult `#[derive(icode::Decode)] struct __<Route><Fn>Args` blir generert.
- `&str`-lånar verda, slik at innpakningsstructen har ein levetid; `&[u8]` blir lagra som `Vec<u8>` og lånt på nytt ved kalletidspunktet.
- Samanhengande `Option<T>`-felt på slutten får automatisk `#[icode(default)]`, slik at eldre klientar kan utelate dei.

Kvar rute genererer òg ein `Service` som implementerer `RpcHandler` og ein `service()`-konstruktør for bruk med `Router::put`.

## Type-nåbarheit

Skannaren sporer `mod`, `use` og `pub use` langs inndataparameterar, returverdiar, strømningsposter og forretningsfeil, og dekkjer stiavhengnader innanfor arbeidsområdet; han genererer berre typar som faktisk er nåbare.

- Generiske structar og enumar blir monomorfiserte ut frå dei konkrete typeargumenta sine.
- `type`-aliasar blir automatisk utvida; aliasar spesifiserte med `--bigint-type` genererer ikkje filer og bruker BigInt-kodaren direkte.
- Field-nivå `#[icode(skip)]`, `#[icode(default)]` og den bokstavelege `#[icode(default = ...)]` blir synkroniserte inn i skjemaet; ein rein `#[icode(default)]` blir berre utleidd frå ein `Default::default()` som kan reproduserast statisk.
- Både `#[icode(...)]` på behaldarnivå og på felt-nivå blir strengt analyserte; ukjende attributt og `default = ...` gir alltid feil.
- Generering mislykkast med kjeldefila og linjenummeret når ein `Default`-implementering er handskriven, ein enum manglar `#[default]` eller har fleire, det finst eit `Result`-felt, standardverdien ikkje er ein literal, eit felt utan eksplisitt standardverdi kjem etter eit standardfelt, eller ein nåbar type manglar `Encode`-/`Decode`-avleiingar.

## Frontend-artefaktar

Frontend-artefaktar speglar `icode.js`:

- Gjenteke sammansette uttrykk blir trekte ut i `_e.js` og `_d.js` og merkte med `/*#__PURE__*/`; typar med identiske wireformat innanfor same namnerom eksporterer den første kodeken direkte.
- Kvar namngjeven type genererer `<Name>E.js` og `<Name>D.js`.
- Feltindeksar i structar blir eksporterte som `export const Name = { field: 0 }`; variantnummer i enum blir eksporterte på same måte.
- Kvar rute genererer `<route>.js`, importerer `req` og `stream` frå `--runtime` og bind funksjonsnummeret, inndatakodaren, resultatavkodaren og feilavkodaren.
- `ty.d.ts` deklarerer namngjevne tuple-structar, leseberre indekskonstantar, enum-unionar og variantar som ber nyttelast.
- `///`-dokumentasjonskommentarar blir førte vidare til JS og `.d.ts` og konverterte til JSDoc.

## Avgrensingar

- `HashMap` og `HashSet` har ingen icode-kodek; bruk i staden `BTreeMap` og `BTreeSet`.
- Rekursive typar blir avviste fordi den genererte JS-kodeken ikkje kan uttrykkje syklusar.
- `&[u8]`-inndata blir avkoda som `Vec<u8>` i innpakningsstructen og lånte på nytt ved anropstid, fordi icode ikkje har nokon avkodar for lånede byteseksjonar.
- `Cow` støttar berre `str`; eksplisitte livstider tillèt berre `'_`, medan `'static` og namngjevne livstider blir avviste; inndata med mutabelt lån blir ikkje støtta.
- `cfg` og `cfg_attr` kan ikkje brukast til å avgrense API-element, struct-felt eller enum-variantar; generatoren kan ikkje evaluere målfunksjonen frå kommandolinja og vil rapportere ein feil med plasseringa i kjeldekoden.
