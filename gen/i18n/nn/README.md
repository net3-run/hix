[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![forenkla kinesisk](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Verktøy for makrolaus skanning og kodegenerering for hio-API-teknologistøkk.

Det les Rust-kjeldekode i konvensjonelle katalogar, analyserer alle trådfomat-typar som er nåber frå offentlege asynkrone funksjonar, og gjev ut stabile Rust-dispatcharar og browser-baserte koderings- og dekoderingsmodular som er byttestadig med Rust-icode.

## Installasjon

```sh
cargo install --path gen
```

## Bruk

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrar:

- `<api_dir>`: Katalog som inneheld `mod.rs` eller `lib.rs`, der kvar offentleg undermodul svarer til ein rutegruppering.
- `--rs`: Utdata for `func.rs`, `mod.rs` og dei enkelte rute-dispatcharkatalogane.
- `--js`: Utdata for koderings- og dekoderingsmodular, konstantar og `.d.ts`-deklarasjonskatalogar.
- `--runtime`: Importsti for frontend-runtime, standardverdi `./_.js`.
- `--icode-pkg`: Pakkenamn eller kjeldesti for frontend-icode-runtime, standardverdi `@i18n.site/icode`.
- `--bigint-type`: Typealiasar som skal kartleggast til `u64n` eller `i64n` BigInt-kodering/dekodering, kan gjastast eller skiljast med komma.

## Skanningskonvensjonar

Ruter er offentlege undermodular under `api_dir`. Kvar offentleg `async fn` i ein modul er eit grensesnitt, og parameterordninga er trådfomat-ordninga. Nestede offentlege modular under ei rute blir tilskrive den same rutegrupperinga.

Rammeark-parametrar blir ikkje med i frontend-signaturen:

- `&Ctx`.
- `SetCookie` og `SetHeader`; om eitt eller begge kjem fram, blir grensesnittet merkt som skriving av responsheader.
- `Ext<T>`, blir utført frå etterspørjingskonteksten og overført som `Ext(Rc<T>)`.
- `StreamTx<T>`, merker grensesnittet som ein serverstraum-kall med elementtype `T`.

Alle andre parametrar er forretningsinngangsparametrar. Funksjonar retunerer `hio_api_core::Result<T>` eller `hio_api_core::Result<T, E>`, straumfunksjonar retunerer `hio_api_core::Result<()>` eller `hio_api_core::Result<(), E>`. Trådfomat-`Result<T, E>`-inngangar eller straumelement må ha to typeparametrar, og blir vist som `core::result::Result`.

Stiar til genererte objekt må vere ASCII. Stiar blir samanlikna med ASCII-stor/liten-utelaging og sjekka mot inngrudde filar og kvarandre; ikkje-ASCII-stiar eller kollisjonar får at prosessen avbryt før noko fil blir skriven.

## Stabile funksjonsnummer

Før generering les den førre `Func`-enumen. Eksisterande variantar beheldt nummer, sletta variantar vert halde som `// Variant = Id,`-kommentarar, og nye variantar får nummer etter den høgaste historiske. Nummer vert aldri omtildealt til andre funksjonar, så gamle klientar forblir kompatible under gradvis oppgradering. Nummer kjem berre frå `func.rs` i utdatamappa: dersom den er minkjande mens andre genererte filar framleis finst, er ikkje lesbar eller ikkje kan tolkast, slåst genereringa direkte feil i staden for å tildele nye nummer; å slette heile utdatamappa er den eksplisite måten å tildele nye nummer på.

## Inngangsparameter-pakking

Forretningsinngangsparametrar blir dekoderte på eitt stady:

- Ingen forretningsinngangsparametrar: etterspørjingspakka er tom.
- Einaste forretningsinngangsparameter er en struktur: dekod strukturen direkte.
- Einaste forretningsinngangsparameter er ein skalar, container, tupel eller enum, eller det er fleire inngangsparametrar: generer ein skule `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` beheld lånet, og pakkestukturen får dermed eit livstid; `&[u8]` lagrast som `Vec<u8>`, og lånet gjekk ved kall.
- Kontinuerlege `Option<T>`-parametrar i slutten får automatisk `#[icode(default)]`, så gamle klientar kan utelate dei.

Kvar rute får òg generert ein `Service` som implementerer `RpcHandler` og ein `service()`-konstruktør for `Router::put`.

## Type-nårskap

Skanneren sporar `mod`, `use` og `pub use` langs inngangsparametrar, returverdiar, straumelement og forretningsfeil, dekkjastiar av workspace, og gjev berre verkeleg nåber typar.

- Generiske strukturar og enumar blir monomorfiserte med konkrete argument.
- `type`-aliasar blir automatisk utvida; aliasar spesifiserte med `--bigint-type` får ingen fil generert, men brukar BigInt-kodering/dekodering direkte.
- Felt-nivå `#[icode(skip)]`, `#[icode(default)]` og litterale `#[icode(default = ...)]` vert synkroniserte til skjema; berre `#[icode(default)]` utleiast berre frå statisk reproducerbare `Default::default()`.
- Både container-nivå og felt-nivå `#[icode(...)]` vert strikt tolka; ukjende eigenskapar og `default = ...` gjev alltid feil.
- Handskrivne `Default`-implementasjonar, enumar utan eller med fleire `#[default]`, `Result`-felt, standardverdiar som ikkje er literalar, standardfelt etter ikkje-standardmerka felt, eller nåber typar utan `Encode`-, `Decode`-deriving, får at genereringa slåst feil og gjev kjeldefil og linjenummer.

## Frontend-produkt

Frontend-produkta samsvarar med `icode.js`:

- Gjenteknande sammansette uttrykk vert trekte ut til `_e.js` og `_d.js`, merkte med `/*#__PURE__*/`; typar med same trådfomat i same namnerom vert direkte eksporterte på nytt frå den første kodaren/dekoderen.
- Kvar nemnd type får generert `<Name>E.js` og `<Name>D.js>`.
- Strukturfeltindeks eksporterast som `export const Name = { field: 0 }`; enumvariantnummer eksporterast på same måte.
- Kvar rute får generert `<route>.js`, importerer `req` og `stream` frå `--runtime`, og bind funksjonsnummer, inngangskoderar, resultatdeklarar og feildekoderar.
- `ty.d.ts` deklarerer struktur-nemnde tupper, berre-les indekskonstantar, enum-samansetninga og variantar med last.
- `///`-kommentarar blir overførte til JS og `.d.ts`, og konverterte til JSDoc.

## Grenser

- `HashMap` og `HashSet` har ikkje icode-koding/avkoding, bruk i staden `BTreeMap` og `BTreeSet`.
- Rekursive typar blir avviste, fordi den genererte JS-kodinga/avkodinga ikkje kan uttrykkje syklusar.
- Inndata av typen `&[u8]` blir avkoda som `Vec<u8>` i innpakningsstrukturen, og lånt ved anrop, fordi icode ikkje har nokon avkodar for lånte bytesnutter.
- `Cow` støttar berre `str`; eksplisitte livstikkar tillèt berre `'_`, medan `'static` og namngjevne livstikkar blir avviste; inndata med lånebare referansar for endring blir ikkje støtta.
- `cfg` og `cfg_attr` kan ikkje styre API-element, struct-felt eller enum-variantar; generatoren kan ikkje evaluere målfeature på kommandolinja og vil gi feilmelding med kjeldestadsfesting.
