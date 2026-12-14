[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelsk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![forenklet kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Verktøy for makroløs skanning og kodegenerering for hio-API-teknologistakken.

Det leser Rust-kildekoden i en avtalt katalog, analyserer alle linjeformattyper som er tilgjengelige fra offentlige asynkrone funksjoner, og produserer en stabil Rust-dispatcher samt en nettlesermodul for koding og avkoding som er kompatibel med Rust icode på byte-nivå.

## Installasjon

```sh
cargo install --path gen
```

## Bruk

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametere:

- `<api_dir>`: Katalogen som inneholder `mod.rs` eller `lib.rs`. Hver offentlig undermodul under denne katalogen tilsvarer en rutegruppe.
- `--rs`: Utdatakatalogen for `func.rs`, `mod.rs` og de enkelte rute-dispatchere.
- `--js`: Utdatakatalogen for koding- og avkodingsmoduler, konstanter og `.d.ts`-deklarasjoner.
- `--runtime`: Importstien for frontend-runtime. Standard er `./_.js`.
- `--icode-pkg`: Pakkenavnet eller kildekodestien for frontend-icode-runtime. Standard er `@i18n.site/icode`.
- `--bigint-type`: Typealiaser som skal mappes til BigInt-koding og -avkoding for `u64n` eller `i64n`. Kan angis flere ganger eller skilles med komma.

## Skannekonvensjon

Ruter er offentlige undermoduler under `api_dir`. Hver offentlig `async fn` i en modul er et grensesnitt, og rekkefølgen på parameterne tilsvarer rekkefølgen i linjeformatet. Offentlige moduler som er nøstet under en rute, tilhører fortsatt samme rutegruppe.

Rammeverkparametere inkluderes ikke i frontend-signaturen:

- `&Ctx`.
- `SetCookie` og `SetHeader`. Hvis en av dem forekommer, merkes grensesnittet som en som skriver responsheaders.
- `Ext<T>`. Ekstraheres fra forespørselskonteksten og overføres som `Ext(Rc<T>)`.
- `StreamTx<T>`. Merker grensesnittet som en strømbasert anrop på serversiden, med `T` som elementtype.

Alle øvrige parametere er forretningsinndata. Funksjonen returnerer `hio_api_core::Result<T>` eller `hio_api_core::Result<T, E>`, mens strømbaserte funksjoner returnerer `hio_api_core::Result<()>` eller `hio_api_core::Result<(), E>`. Inndata av typen `Result<T, E>` på linjenivå eller elementer i strømmer må angi begge typeparametrene og vises som `core::result::Result`.

Søkestiene for genererte filer må være ASCII. Etter at søkestiene er konvertert til samme skiftestatus for ASCII-tegn, må de ikke duplisere innebygde filer eller hverandre. Ikke-ASCII-søkestier eller konflikter fører til at genereringen avbrytes før noen filer skrives.

## Stabile funksjonsnumre

Før generering leses den forrige `Func`-enumen. Eksisterende varianter beholder numrene sine, mens slettede varianter beholdes som kommentarer i formen `// Variant = Id,`. Nye varianter får nummer i rekkefølge etter det høyeste historiske nummeret. Nummer tildeles ikke om til andre funksjoner, slik at eldre klienter fortsatt er kompatible under gradvise oppgraderinger. Nummer hentes bare fra `func.rs` i utdatakatalogen. Hvis denne mangler, mens andre genererte filer fortsatt finnes, men ikke kan leses eller analyseres, mislykkes genereringen direkte i stedet for å nummerere på nytt. For å nummerere om må hele utdatakatalogen slettes.

## Innpakking av inndata

Forretningsinndata avkodes samlet på ett sted:

- Hvis det ikke finnes forretningsinndata, er forespørselslasten tom.
- Hvis det eneste forretningsinndataet er en struktur, avkodes strukturen direkte.
- Hvis det eneste forretningsinndataet er en skalar, en samling, en tuple eller en enum, eller hvis det finnes flere inndata, genereres den skjulte strukturen `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` beholdes som et lån, slik at innpakningsstrukturen får en levetidsparameter. `&[u8]` lagres som `Vec<u8>` og lånes ved anrop.
- Etterfølgende `Option<T>`-parametere i slutten får automatisk `#[icode(default)]`, slik at eldre klienter kan utelate dem.

For hver rute genereres også en `Service` som implementerer `RpcHandler`, samt konstruktoren `service()` som kan brukes med `Router::put`.

## Tilgjengelighet for typer

Skanneren følger `mod`, `use` og `pub use` via inndata, returverdier, strømelementer og forretningsfeil. Den dekker alle stiavhengigheter i arbeidsområdet og genererer bare typer som faktisk er tilgjengelige.

- Generiske strukturer og enumer instansieres separat for hver konkret typeargument.
- `type`-aliaser utvides automatisk. Aliaser angitt med `--bigint-type` genererer ingen filer, men bruker BigInt-koding og -avkoding direkte.
- `#[icode(skip)]`, `#[icode(default)]` og verdien `#[icode(default = ...)]` på felt overføres til skjemaet. En isolert `#[icode(default)]` utledes bare ut fra en `Default::default()` som kan reproduseres statisk.
- `#[icode(...)]` på både samlings- og felt-nivå analyseres strengt. Ukjente attributter og `default = ...` gir alltid en feil.
- Genereringen mislykkes dersom `Default` er håndskrevet, en enum mangler eller har flere `#[default]`, et felt har typen `Result`, standardverdien ikke er en literale, det finnes felt uten standardmerking etter et felt med standardmerking, eller en tilgjengelig type mangler `Encode` eller `Decode`. Feilmeldingen angir kildefil og linjenummer.

## Frontend-produkter

Frontend-produktene er kompatible med `icode.js`:

- Gjentatte sammensatte uttrykk trekkes ut i `_e.js` og `_d.js` og merkes med `/*#__PURE__*/`. I samme navnerom videresendes koderen for den første typen direkte dersom linjeformatet er identisk.
- For hver navngitt type genereres `<Name>E.js` og `<Name>D.js`.
- Feltindekser for strukturer eksporteres som `export const Name = { field: 0 }`. Numre for enumvarianter eksporteres på samme måte.
- For hver rute genereres `<route>.js`, som importerer `req` og `stream` fra `--runtime` og kobler funksjonsnummer, inndatakoder, resultatavkoder og feilavkoder.
- `ty.d.ts` deklarerer navngitte tuplestrukturer, konstanter for indeks med bare-les-tilgang, enum-unioner og varianter med last.
- `///`-kommentarer overføres til JS og `.d.ts` og konverteres til JSDoc.

## Begrensninger

- `HashMap` og `HashSet` har ingen icode-koding/avkoding, bruk `BTreeMap` og `BTreeSet` i stedet.
- Rekursive typer avvises, fordi den genererte JS-koding/avkoding ikke kan uttrykke sykluser.
- `&[u8]`-inngangsparametere dekodes som `Vec<u8>` i wrapper-strukturer, og lånes først ved kall, fordi icode ikke har en dekoder for lånte byteslicing.
- `Cow` støtter bare `str`; eksplisitte levetider tillater kun `'_`, mens `'static` og navngitte levetider avvises; mutable lånte inngangsparametere støttes ikke.
- `cfg` og `cfg_attr` kan ikke betinge API-elementer, strukturfelt eller enum-varianter; generatoren kan ikke evaluere målfeature på kommandolinjen, og vil melde feil med kildekodeposisjon.
