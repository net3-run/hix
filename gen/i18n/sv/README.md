[![licens](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Förenklad kinesiska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Ett verktyg för makrofri skanning och kodgenerering för hio API-stacken.

Det läser Rust-källkod från en konventionell mapp, identifierar alla trådformatstyper som är nåbara från publika asynkrona funktioner och genererar en stabil Rust-dispatcher samt moduler för kodning/avkodning i webbläsare som är bytekompatibla med Rust icode.

## Installation

```sh
cargo install --path gen
```

## Användning

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrar:

- `<api_dir>`: Mappen som innehåller `mod.rs` eller `lib.rs`; varje publik undermodul i den mappas till en ruttgrupp.
- `--rs`: Utdatakatalog för `func.rs`, `mod.rs` och filer för per-rutt-dispatcher.
- `--js`: Utdatakatalog för moduler för kodning/avkodning, konstanter och `.d.ts`-deklarationer.
- `--runtime`: Importväg för frontend-runtime, standardvärdet är `./_.js`.
- `--icode-pkg`: Paketnamn eller källväg för frontend-icode-runtime, standardvärdet är `@i18n.site/icode`.
- `--bigint-type`: Typaliaser som ska mappas till `u64n` eller `i64n` för kodning/avkodning av BigInt; kan anges upprepade gånger eller kommaseparerat.

## Skanningskonventioner

Rutter är publika undermoduler under `api_dir`; varje publik `async fn` i en modul är ett gränssnitt, och ordningen på parametrarna bestämmer trådformatets ordning. Nästlade publika moduler under en rutt kvarstår i respektive ruttgrupp.

Ramverksparametrar exkluderas från frontendsignaturer:

- `&Ctx`.
- `SetCookie` och `SetHeader`—om någon av dem förekommer markeras gränssnittet som skrivande av svarshuvuden.
- `Ext<T>`—extraheras från begärandekontexten och skickas in som `Ext(Rc<T>)`.
- `StreamTx<T>`—markerar gränssnittet som ett serversidestreamingsanrop; ingångstypen är `T`.

Alla andra parametrar är affärsindata. Funktionen returnerar `hio_api_core::Result<T>` eller `hio_api_core::Result<T, E>`; streamingfunktioner returnerar `hio_api_core::Result<()>` eller `hio_api_core::Result<(), E>`. Indata- eller strömelement av typen `Result<T, E>` på trådnivå måste explicit ange båda typparametrarna och renderas som `core::result::Result`.

Stigar till genererade artefakter måste vara ASCII. Efter normalisering av ASCII-bokstävers fall kontrolleras stigarna mot inbyggda filer och varandra för dubbletter; icke-ASCII-stigar eller konflikter avbryter processen innan några filer skrivs.

## Stabil numrering av funktioner

Före generering läses den tidigare `Func`-enumen. Befintliga varianter behåller sina nummer; raderade varianter behålls som kommentarer i formen `// Variant = Id,`; nya varianter fortsätter efter det högsta historiska numret. Nummer tilldelas aldrig om till andra funktioner, så gamla klienter förblir kompatibla under canary-uppgraderingar. Nummer hämtas enbart från `func.rs` i utdatamappen: om den saknas medan andra genererade filer fortfarande finns, är oläsliga eller inte kan tolkas, misslyckas genereringen omedelbart istället för att numrera om; att radera hela utdatamappen är det uttryckliga sättet att numrera om.

## Inneslutning av indataparametrar

Affärsindataparametrar avkodas enhetligt vid en enda punkt:

- Inga affärsindataparametrar: begärandets nyttolast är tom.
- Den enda affärsindatan är en struct: structen avkodas direkt.
- Den enda affärsindatan är en skalär, behållare, tupel eller enum, eller så finns det flera indata: en dold `#[derive(icode::Decode)] struct __<Route><Fn>Args` genereras.
- `&str`-lån bevaras, så inneslutningsstrukturen bär en livstid; `&[u8]` lagras som `Vec<u8>` och lånas om vid anropstillfället.
- Slutliga på varandra följande `Option<T>`-fält får automatiskt `#[icode(default)]`, så att äldre klienter kan utelämna dem.

Varje rutt genererar även en `Service` som implementerar `RpcHandler` samt en `service()`-konstruktor för användning med `Router::put`.

## Typåtkomlighet

Skannern spårar `mod`, `use` och `pub use` längs indataparametrar, returvärden, strömningsposter och affärsfel, täcker vägberoenden inom arbetsytan och genererar endast typer som verkligen är åtkomliga.

- Generiska structs och enums monomorfiseras baserat på sina konkreta typargument.
- `type`-aliaser expanderas automatiskt; aliaser som specificeras via `--bigint-type` genererar inga filer och använder BigInt-kodaren direkt.
- Fältnivåns `#[icode(skip)]`, `#[icode(default)]` och den bokstavliga `#[icode(default = ...)]` synkroniseras till schemat; ett enstaka `#[icode(default)]` härleds endast från en `Default::default()` som kan återskapas statiskt.
- Både `#[icode(...)]` på behållarnivå och fältnivå tolkas strikt; okända attribut och `default = ...` ger alltid fel.
- Genereringen misslyckas med källfil och radnummer när en `Default`-implementation är handskriven, en enum saknar `#[default]` eller har flera, ett `Result`-fält är närvarande, standardvärdet inte är en literal, ett fält utan explicit standardvärde följer efter ett standardfält, eller en nåbar typ saknar `Encode`/`Decode`-derive-makros.

## Frontendartefakter

Frontendartefakterna speglar `icode.js`:

- Upprepade sammansatta uttryck extraheras till `_e.js` och `_d.js` och märks med `/*#__PURE__*/`; typer med identiska kabelformat inom samma namnrymd re-exporterar den första codecen direkt.
- Varje namngiven typ genererar `<Name>E.js` och `<Name>D.js`.
- Strukturfältsindex exporteras som `export const Name = { field: 0 }`; enumvariantnummer exporteras på samma sätt.
- Varje rutt genererar `<route>.js` och importerar `req` och `stream` från `--runtime` samt binder funktionsnumret, indatakodaren, resultatavkodaren och felavkodaren.
- `ty.d.ts` deklarerar strukturers namngivna tupler, skrivegna indexkonstanter, enumunioner och varianter med lastdata.
- `///`-dokumentationskommentarer förs vidare till JS och `.d.ts` och konverteras till JSDoc.

## Begränsningar

- `HashMap` och `HashSet` saknar icode-codec; använd i stället `BTreeMap` och `BTreeSet`.
- Rekursiva typer avvisas eftersom den genererade JS-codecen inte kan uttryka cykler.
- `&[u8]`-indata avkodas som `Vec<u8>` i wrapperstrukturen och återlånsas vid anropstid, eftersom icode saknar en avkodare för lånade byte-segment.
- `Cow` stöder endast `str`; explicita livstider tillåter endast `'_`, medan `'static` och namngivna livstider avvisas; muterbara lånade indata stöds inte.
- `cfg` och `cfg_attr` kan inte användas för att betinga API-poster, strukturfält eller enumvarianter; generatoren kan inte utvärdera mål-egenskapen på kommandoraden och kommer att rapportera ett fel med källkodens läge.
