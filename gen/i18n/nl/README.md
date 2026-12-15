[![licentie](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Vereenvoudigd Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Een tool voor scannen zonder macro's en codegeneratie voor de hio API-stack.

Het leest Rust-broncode uit een conventionele map, bepaalt alle wire-format-types die bereikbaar zijn vanuit openbare async-functies, en genereert een stabiele Rust-dispatcher samen met browsermodules voor coderen/decoderen die byte-compatibel zijn met Rust icode.

## Installatie

```sh
cargo install --path gen
```

## Gebruik

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameters:

- `<api_dir>`: De map die `mod.rs` of `lib.rs` bevat; elke openbare submap daaronder wordt gemapt naar een routegroep.
- `--rs`: Uitvoermap voor `func.rs`, `mod.rs` en per-route dispatcherbestanden.
- `--js`: Uitvoermap voor coderings-/decoderingsmodules, constanten en `.d.ts`-declaraties.
- `--runtime`: Importpad voor de frontend-runtime, standaard `./_.js`.
- `--icode-pkg`: Pakketnaam of bronpad voor de frontend icode-runtime, standaard `@i18n.site/icode`.
- `--bigint-type`: Type-aliassen die moeten worden gemapt naar `u64n` of `i64n` BigInt-codering/decodering; kan herhaaldelijk of door komma's gescheiden worden opgegeven.

## Scanningconventies

Routes zijn openbare submappen onder `api_dir`; elke openbare `async fn` binnen een module is een interface, en de volgorde van parameters bepaalt de volgorde in het wire-format. Geneste openbare mappen onder een route blijven binnen die routegroep.

Frameworkparameters worden uitgesloten van frontend-signaturen:

- `&Ctx`.
- `SetCookie` en `SetHeader`—als een van beide voorkomt, wordt de interface gemarkeerd als schrijvend naar responseheaders.
- `Ext<T>`—wordt geëxtraheerd uit de requestcontext en doorgegeven als `Ext(Rc<T>)`.
- `StreamTx<T>`—markeert de interface als een server-side streamingaanroep; het entry-type is `T`.

Alle overige parameters zijn zakelijke invoerparameters. De functie retourneert `hio_api_core::Result<T>` of `hio_api_core::Result<T, E>`; streamingfuncties retourneren `hio_api_core::Result<()>` of `hio_api_core::Result<(), E>`. Wire-level `Result<T, E>`-invoerparameters of stream-elementen moeten expliciet beide typeparameters specificeren en worden weergegeven als `core::result::Result`.

Paden van gegenereerde artefacten moeten ASCII zijn. Na ASCII-casefolding worden paden op duplicaten gecontroleerd ten opzichte van ingebouwde bestanden en van elkaar; niet-ASCII-paden of conflicten leiden tot een afbreking voordat er bestanden worden geschreven.

## Stabiele nummering van functies

Voorafgaand aan de generatie wordt de vorige `Func`-enum gelezen. Bestaande varianten behouden hun nummers; verwijderde varianten worden behouden als `// Variant = Id,`-commentaren; nieuwe varianten worden genummerd na het hoogste historische nummer. Nummers worden nooit opnieuw toegewezen aan andere functies, zodat oude clients compatibel blijven tijdens canary-upgrades. Nummers worden uitsluitend afgeleid uit `func.rs` in de uitvoermap: als dit bestand ontbreekt terwijl andere gegenereerde bestanden nog aanwezig, onleesbaar of onparsebaar zijn, mislukt de generatie onmiddellijk in plaats van dat er opnieuw wordt genummerd; het verwijderen van de volledige uitvoermap is de expliciete manier om opnieuw te nummeren.

## Inpakken van invoerparameters

Zakelijke invoerparameters worden uniform op één punt gedecodeerd:

- Geen zakelijke invoerparameters: de request-payload is leeg.
- De enige zakelijke invoer is een struct: de struct wordt rechtstreeks gedecodeerd.
- De enige zakelijke invoer is een scalar, container, tuple of enum, of er zijn meerdere invoerparameters: er wordt een verborgen `#[derive(icode::Decode)] struct __<Route><Fn>Args` gegenereerd.
- `&str`-leningen worden behouden, zodat de wrapper-struct een lifetime meedraagt; `&[u8]` wordt opgeslagen als `Vec<u8>` en op het moment van aanroep opnieuw geleend.
- Achtereenvolgende `Option<T>`-velden aan het eind krijgen automatisch `#[icode(default)]`, zodat oudere clients ze kunnen weglaten.

Elke route genereert ook een `Service` die `RpcHandler` implementeert en een `service()`-constructor voor gebruik met `Router::put`.

## Typebereikbaarheid

De scanner volgt `mod`, `use` en `pub use` langs invoerparameters, retourwaarden, streaming-items en zakelijke fouten, waarbij padafhankelijkheden binnen de workspace worden meegenomen, en genereert alleen werkelijk bereikbare types.

- Generieke structs en enums worden gemonomorfiseerd op basis van hun concrete typeargumenten.
- `type`-aliassen worden automatisch uitgebreid; aliassen die via `--bigint-type` zijn gespecificeerd, genereren geen bestanden en gebruiken direct de BigInt-codec.
- `#[icode(skip)]`, `#[icode(default)]` en de letterlijke vorm `#[icode(default = ...)]` op veldniveau worden gesynchroniseerd met het schema; een losse `#[icode(default)]` wordt alleen afgeleid van een `Default::default()` die statisch kan worden gereproduceerd.
- Zowel `#[icode(...)]` op containerniveau als op veldniveau worden strikt geparsed; onbekende attributen en `default = ...` geven altijd fouten.
- De generatie mislukt met het bronbestand en het regelnummer wanneer een `Default`-implementatie handmatig is geschreven, een enum `#[default]` mist of er meerdere heeft, een `Result`-veld aanwezig is, de standaardwaarde geen literal is, een veld zonder expliciete standaardwaarde volgt op een veld met standaardwaarde, of een bereikbaar type geen `Encode`/`Decode`-afleidingen heeft.

## Frontend-artefacten

Frontend-artefacten spiegelen `icode.js`:

- Herhaalde samengestelde expressies worden geëxtraheerd naar `_e.js` en `_d.js` en gemarkeerd met `/*#__PURE__*/`; types met identieke wire-formaten binnen dezelfde namespace re-exporteren de eerste codec direct.
- Elk benoemd type genereert `<Name>E.js` en `<Name>D.js`.
- Struct-veldindices worden geëxporteerd als `export const Name = { field: 0 }`; enum-variantnummers worden op dezelfde manier geëxporteerd.
- Elke route genereert `<route>.js`, importeert `req` en `stream` uit `--runtime` en bindt het functienummer, de input-encoder, de resultaat-decoder en de foutdecoder.
- `ty.d.ts` declareert struct-named tuples, read-only indexconstanten, enum-unions en varianten met een payload.
- `///`-documentatiecommentaren worden doorgegeven naar JS en `.d.ts` en omgezet naar JSDoc.

## Beperkingen

- `HashMap` en `HashSet` hebben geen icode-codec; gebruik in plaats daarvan `BTreeMap` en `BTreeSet`.
- Recursieve types worden geweigerd omdat de gegenereerde JS-codec geen cycli kan uitdrukken.
- `&[u8]`-inputs worden in het wrapperstruct gedecodeerd als `Vec<u8>` en op het moment van aanroep opnieuw geleend, omdat icode geen decoder heeft voor geleende byte-slices.
- `Cow` ondersteunt alleen `str`; expliciete lifetimes staan alleen `'_` toe, terwijl `'static` en benoemde lifetimes worden geweigerd; inputs met een mutable borrow worden niet ondersteund.
- `cfg` en `cfg_attr` kunnen niet worden gebruikt om API-items, struct-velden of enum-varianten te conditioneren; de generator kan het doelkenmerk niet op de commandoregel evalueren en rapporteert een fout met de locatie in de broncode.
