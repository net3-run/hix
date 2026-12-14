[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Vereenvoudigd Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Macrovrije scanner en codegenerator voor de hio-API-stack.

Het leest Rust-broncode uit een afgesproken map, analyseert alle bereikbare lineformaten van openbare asynchrone functies en genereert een stabiele Rust-distributeur alsook een browsercoderings- en decoderingsmodule die op byte-niveau compatibel is met Rust-icode.

## Installatie

```sh
cargo install --path gen
```

## Gebruik

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameters:

- `<api_dir>`: de map met `mod.rs` of `lib.rs`; elke openbare submodule daarin komt overeen met een routegroep.
- `--rs`: de outputmap voor `func.rs`, `mod.rs` en de route-distributordirectory's.
- `--js`: de outputmap voor coderings- en decoderingsmodules, constanten en `.d.ts`-declaraties.
- `--runtime`: het importpad voor de frontend-runtime, standaard `./_.js`.
- `--icode-pkg`: de pakketnaam of bronpad van de frontend-icode-runtime, standaard `@i18n.site/icode`.
- `--bigint-type`: type-aliassen die moeten worden toegewezen aan de BigInt-codering/decodering van `u64n` of `i64n`; deze parameter is herhaalbaar of kommagescheiden.

## Scanningconventies

Routes zijn openbare submodules onder `api_dir`. Elke openbare `async fn` binnen een module is een interface; de volgorde van de parameters is de volgorde van het lineforma. Openbare geneste modules onder een route horen nog steeds tot die routegroep.

Frameworkparameters komen niet in de frontendsignatuur:

- `&Ctx`.
- `SetCookie` en `SetHeader`; de aanwezigheid van een van beide markeert de interface als een die responshoofden schrijft.
- `Ext<T>`, die uit de requestcontext wordt gehaald en als `Ext(Rc<T>)` wordt doorgegeven.
- `StreamTx<T>`, die de interface markeert als server-side streamingaanroep met itemtype `T`.

Alle overige parameters zijn zakelijke invoerparameters. Een functie retourneert `hio_api_core::Result<T>` of `hio_api_core::Result<T, E>`; een streamingfunctie retourneert `hio_api_core::Result<()>` of `hio_api_core::Result<(), E>`. Invoerparameters of stroomitems van het type `Result<T, E>` op linieniveau moeten beide typeparameters expliciet vermelden en worden weergegeven als `core::result::Result`.

De paden van de gegenereerde bestanden moeten ASCII zijn. Na case-insensitieve sortering op ASCII worden de paden gecontroleerd op duplicaten met ingebouwde bestanden en onderling; niet-ASCII-paden of conflicten leiden tot stopzetting voordat er bestanden worden geschreven.

## Stabiele functienummers

Voor de generatie wordt de vorige `Func`-enumeratie gelezen. Bestaande varianten behouden hun nummer; verwijderde varianten blijven behouden als `// Variant = Id,`-commentaar. Nieuwe varianten krijgen nummers die volgen op het hoogste historische nummer. Nummers worden niet her-toegewezen aan andere functies, zodat oude clients tijdens een geleidelijke upgrade compatibel blijven. Nummers komen uitsluitend uit `func.rs` in de outputmap: als dit bestand ontbreekt terwijl andere gegenereerde bestanden wel aanwezig, maar onleesbaar of niet te parsen zijn, mislukt de generatie direct in plaats van opnieuw te nummeren. Een expliciete hernummering vereist het verwijderen van de gehele outputmap.

## Invoerparameterverpakking

Alle zakelijke invoerparameters worden op één plek gedecodeerd:

- Zonder zakelijke invoerparameters is de requestpayload leeg.
- Enige zakelijke invoerparameter is een struct: die struct wordt rechtstreeks gedecodeerd.
- Enige zakelijke invoerparameter is een scalar, container, tuple of enumeratie, of er zijn meerdere invoerparameters: er wordt een verborgen `#[derive(icode::Decode)] struct __<Route><Fn>Args` gegenereerd.
- `&str` behoudt de borrow; de verpakkingsstructuur krijgt daardoor een lifetime. `&[u8]` wordt opgeslagen als `Vec<u8>` en bij aanroep geleend.
- Aaneengesloten `Option<T>`-parameters aan het eind krijgen automatisch `#[icode(default)]`, zodat oude clients ze kunnen weglaten.

Voor elke route wordt ook een `Service` gegenereerd die `RpcHandler` implementeert, en een `service()`-constructor voor `Router::put`.

## Typebereikbaarheid

De scanner volgt `mod`, `use` en `pub use` via invoerparameters, retourwaarden, stroomitems en zakelijke fouten, inclusief de padafhankelijkheden binnen de betreffende workspace, en genereert alleen daadwerkelijk bereikbare types.

- Generieke structs en enumeraties worden per concreet typeargument geïnstancierd.
- `type`-aliassen worden automatisch uitgewerkt; aliassen opgegeven via `--bigint-type` generen geen bestand maar gebruiken direct BigInt-codering/decodering.
- Attributen op velden zoals `#[icode(skip)]`, `#[icode(default)]` en de letterlijke vorm `#[icode(default = ...)]` worden gesynchroniseerd met het schema; een kaak `#[icode(default)]` wordt alleen afgeleid op basis van een statisch reproduceerbare `Default::default()`.
- Zowel `#[icode(...)]` op container- als op veldniveau wordt strikt geparsed; onbekende attributen en `default = ...` leveren altijd een fout.
- Bij een handgeschreven `Default`, een enumeratie met ontbrekend of meervoudig `#[default]`, een `Result`-veld, een niet-letterlijke standaardwaarde, ongemarkeerde velden na een standaardveld, of een bereikbaar type zonder `Encode`- of `Decode`-deriving, mislukt de generatie met verwijzing naar het bronbestand en regelnummer.

## Frontend-output

De frontend-output is compatibel met `icode.js`:

- Herhaalde samengestelde expressies worden geëxtraheerd naar `_e.js` en `_d.js` en gemarkeerd met `/*#__PURE__*/`; types met hetzelfde lineforma binnen dezelfde namespace herexporteren direct de eerste coderings- of decoderingsmodule.
- Voor elk genaamd type worden `<Name>E.js` en `<Name>D.js` gegenereerd.
- Veldindices van structs worden geëxporteerd als `export const Name = { field: 0 }`; variantnummers van enumeraties worden op dezelfde manier geëxporteerd.
- Voor elke route wordt `<route>.js` gegenereerd dat `req` en `stream` importeert vanuit `--runtime` en het functienummer, invoerparametercoderaar, resultaatdecoderaar en foutdecoderaar koppelt.
- `ty.d.ts` declareert genummerde tuples van structs, read-only indexconstanten, enumeratie-unions en varianten met payload.
- `///`-commentaren worden doorggegeven aan JS en `.d.ts` en omgezet naar JSDoc.

## Beperkingen

- `HashMap` en `HashSet` hebben geen icode-codering/decodering; gebruik in plaats daarvan `BTreeMap` en `BTreeSet`.
- Recursieve typen worden geweigerd, omdat de gegenereerde JS-codering/decodering cycli niet kan uitdrukken.
- Invoerparameters van het type `&[u8]` worden in de omhullende structuur als `Vec<u8>` gedecodeerd en bij de aanroep geleend, omdat icode geen decoder heeft voor geleende byte-slices.
- `Cow` ondersteunt alleen `str`; expliciete levenscycli staan alleen `'_` toe, terwijl `'static` en benoemde levenscycli worden geweigerd; invoerparameters met een mutabele lening worden niet ondersteund.
- `cfg` en `cfg_attr` kunnen geen API-items, structuurvelden of enumvarianten conditioneren; de generator kan het doel-feature niet op de commandoregel evalueren en geeft een foutmelding met de locatie in de broncode.
