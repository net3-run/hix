[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engelska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Förenklad kinesiska](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Ett verktyg för makrolös skanning och kodgenerering i hio API:s tekniska stack.

Det läser Rust-källkod i en konventionell katalog, analyserar alla nåbara linjebaserade typer från offentliga asynkrona funktioner och producerar en stabil Rust-distributör samt en webbläsarens kodnings- och avkodningsmodul som är bytekompatibel med Rusts icode.

## Installation

```sh
cargo install --path gen
```

## Användning

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrar:

- `<api_dir>`: En katalog som innehåller `mod.rs` eller `lib.rs`. Varje offentlig undermodul under katalogen motsvarar en routningsgrupp.
- `--rs`: Utdatakataloger för `func.rs`, `mod.rs` och de olika routningsdistributörerna.
- `--js`: Utdatakataloger för kodnings- och avkodningsmoduler, konstanter och `.d.ts`-deklarationer.
- `--runtime`: Import sökväg för frontend-runtime, standard är `./_.js`.
- `--icode-pkg`: Paketnamn eller sökväg till källkoden för frontend icode-runtime, standard är `@i18n.site/icode`.
- `--bigint-type`: Typaliaser som ska mappas till `u64n` eller `i64n` BigInt-avkodning. Kan anges flera gånger eller separeras med kommatecken.

## Skanningskonventioner

Rutter är offentliga undermoduler under `api_dir`. Varje offentlig `async fn` i en modul är ett gränssnitt, och parameterordningen motsvarar linjebaserat format. Offentliga moduler som är nästlade under en rutt tillhör fortfarande samma routningsgrupp.

Ramverksparametrar inkluderas inte i frontends signatur:

- `&Ctx`.
- `SetCookie` och `SetHeader` – om någon av dem förekommer markeras gränssnittet för att skriva svarshuvuden.
- `Ext<T>` – extraheras från begärandekontexten och skickas vidare som `Ext(Rc<T>)`.
- `StreamTx<T>` – markerar gränssnittet som en serverströmmad anropning med posttypen `T`.

Alla övriga parametrar är affärsinmatningsparametrar. Funktionen returnerar `hio_api_core::Result<T>` eller `hio_api_core::Result<T, E>`; strömfunktioner returnerar `hio_api_core::Result<()>` eller `hio_api_core::Result<(), E>`. `Result<T, E>`-inmatningsparametrar eller strömposter på linjenivå måste ange båda typeparametrarna och renderas som `core::result::Result`.

Sökvägar för genererade filer måste vara ASCII. Sökvägar jämförs med inbyggda filer och varandra efter att ha normaliserats genom att ignorera skiftläge; icke-ASCII-sökvägar eller konflikter avbryter processen innan någon fil skrivs.

## Stabil funktionsnumrering

Före generering läses den föregående `Func`-enumerationen. Befintliga varianter behåller sina nummer, borttagna varianter bevaras med kommentaren `// Variant = Id,` och nya varianter numreras efter det högsta historiska numret. Nummer tilldelas aldrig om till andra funktioner, vilket säkerställer kompatibilitet med äldre klienter under gråskalningsuppgraderingar. Numreringen hämtas endast från `func.rs` i utdatakatalogen: om den saknas medan andra genererade filer fortfarande finns, är oläsliga eller inte kan tolkas, misslyckas genereringen direkt istället för att omnumrera; en explicit omnumrering kräver att hela utdatakatalogen tas bort.

## Kapsling av inmatningsparametrar

Affärsinmatningsparametrar avkodas enhetligt på ett ställe:

- Inga affärsinmatningsparametrar – begärandets nyttolast är tom.
- Endast en affärsinmatningsparameter som är en struktur – avkoda strukturen direkt.
- Endast en affärsinmatningsparameter som är en skalär, behållare, tupel eller enumeration, eller flera inmatningsparametrar – generera en dold `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` behålls som en referens, vilket gör att kapslingsstrukturen får en livstid; `&[u8]` lagras som `Vec<u8>` och refereras vid anrop.
- Slutliga, sammanhängande `Option<T>`-parametrar får automatiskt `#[icode(default)]`, så att äldre klienter kan utelämna dem.

Varje rutt genererar även en `Service` som implementerar `RpcHandler` samt en `service()`-konstruktor för `Router::put`.

## Typnåbarhet

Skannaren följer `mod`, `use` och `pub use` via inmatningsparametrar, returvärden, strömposter och affärsfel, vilket täcker sökvägsberoenden inom arbetsområdet och genererar endast verkligt nåbara typer.

- Generiska strukturer och enumerationer monomorphiseras per konkret argument.
- `type`-aliaser expanderas automatiskt; aliaser som anges med `--bigint-type` genererar ingen fil utan använder BigInt-kodning och -avkodning direkt.
- `#[icode(skip)]`, `#[icode(default)]` och literalen `#[icode(default = ...)]` på fält överförs till schemat; enbart `#[icode(default)]` härleds endast från en statiskt reproducerbar `Default::default()`.
- `#[icode(...)]` på både behållar- och fältnivå tolkas strikt; okända attribut och `default = ...` ger alltid fel.
- Generering misslyckas med källfil och radnummer om `Default` skrivs manuellt, en enumeration saknar eller har flera `#[default]`, ett `Result`-fält förekommer, standardvärdet inte är en literal, ett fält utan standardmarkering följer efter ett markerat fält, eller om en nåbar typ saknar `Encode`- eller `Decode`-derivering.

## Frontend-utdata

Frontend-utdata är anpassade till `icode.js`:

- Upprepade sammansatta uttryck extraheras till `_e.js` och `_d.js` och markeras med `/*#__PURE__*/`; inom samma namnrymd omexporteras den första kodnings- och avkodningsmodulen direkt för typer med identiskt linjebaserat format.
- Varje namngiven typ genererar `<Name>E.js` och `<Name>D.js`.
- Fältnamn i strukturer exporteras som `export const Name = { field: 0 }`; enumerationvarianters nummer exporteras på samma sätt.
- Varje rutt genererar `<route>.js`, som importerar `req` och `stream` från `--runtime` och binder funktionsnummer, inmatningskodare, resultatavkodare och felavkodare.
- `ty.d.ts` deklarerar namngivna tupler för strukturer, konstanter för läsbara index, enumeration-unioner och varianter med nyttolast.
- `///`-kommentarer överförs till JS och `.d.ts` och konverteras till JSDoc.

## Begränsningar

- `HashMap` och `HashSet` saknar icode-kodning/avkodning; använd `BTreeMap` och `BTreeSet` istället.
- Rekursiva typer nekas eftersom den genererade JS-kodningen/avkodningen inte kan uttrycka cirkularitet.
- Inparametrar av typen `&[u8]` avkodas som `Vec<u8>` i den omslutande strukturen och lånas vid anrop, eftersom icode saknar en avkodare för lånade bytes-slices.
- `Cow` stöder endast `str`; explicita livstider tillåter endast `'_`, medan `'static` och namngivna livstider nekas; muterande lån som inparametrar stöds inte.
- `cfg` och `cfg_attr` kan inte styra API-element, strukturfält eller enum-variationer; generatorn kan inte utvärdera målens features via kommandoraden och ger ett fel med källkodens position.
