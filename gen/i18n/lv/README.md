[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Koda skenēšanas un ģenerēšanas rīks bez makro lietošanas hio API stekam.

Tas lasa Rust avota kodu no konvencioneālas direktorijas, nosaka visus vadu formāta tipus, kas ir sasniedzami no publiskām asinhronajām funkcijām, un ģenerē stabilu Rust dispečeru kopā ar pārlūkprogrammas kodēšanas/atkodēšanas moduļiem, kas ir baidi saderīgi ar Rust icode.

## Instalēšana

```sh
cargo install --path gen
```

## Lietošana

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: Direktorijs, kurā atrodas `mod.rs` vai `lib.rs`; katrs publiskais apakšmodulis zem tā atbilst maršruta grupai.
- `--rs`: Izvades direktorijs failiem `func.rs`, `mod.rs` un katram maršrutam paredzētajiem dispečera failiem.
- `--js`: Izvades direktorijs kodēšanas/atkodēšanas moduļiem, konstantēm un `.d.ts` deklarācijām.
- `--runtime`: Priekšgala laika izpildes importa ceļš, noklusējuma vērtība `./_.js`.
- `--icode-pkg`: Priekšgala icode laika izpildes pakotnes nosaukums vai avota ceļš, noklusējuma vērtība `@i18n.site/icode`.
- `--bigint-type`: Tipa aliasi, kas tiek kartēti uz `u64n` vai `i64n` BigInt kodēšanu/atkodēšanu; tos var norādīt atkārtoti vai atdalīt ar komatiem.

## Skenēšanas konvencijas

Maršruti ir publiskie apakšmoduļi zem `api_dir`; katra publiskā `async fn` modulī ir saskarne, un parametru secība nosaka vadu formāta secību. Iegultie publiskie moduļi zem maršruta paliek šajā maršruta grupā.

Rāmjas parametri tiek izslēgti no priekšgala signatūrām:

- `&Ctx`.
- `SetCookie` un `SetHeader` — ja kāds no tiem ir klātesošs, saskarne tiek atzīmēta kā atbildes galvenes rakstīšana.
- `Ext<T>` — tiek izņemts no pieprasījuma konteksta un pārdots kā `Ext(Rc<T>)`.
- `StreamTx<T>` — atzīmē saskarni kā servera puses straumes izsaukumu; ieejas tips ir `T`.

Visi pārējie parametri ir biznesas ievades parametri. Funkcija atgriež `hio_api_core::Result<T>` vai `hio_api_core::Result<T, E>`; straumes funkcijas atgriež `hio_api_core::Result<()>` vai `hio_api_core::Result<(), E>`. Vadu līmeņa `Result<T, E>` ievades parametri vai straumes elementi ir jānorāda abiem tipa parametriem, un tie tiek atveidoti kā `core::result::Result`.

Ģenerēto artefaktu ceļiem jābūt ASCII formātā. Pēc ASCII reģistra normalizēšanas ceļi tiek pārbaudīti uz dublikātiem pret iebūvētajiem failiem un savstarpēji; ne-ASCII ceļi vai konflikti izraisa darbības pārtraukšanu pirms jebkura faila ierakstīšanas.

## Stabilā funkciju numurēšana

Pirms ģenerēšanas tiek nolasīts iepriekšējais `Func` enum. Esošie varianti saglabā savus numurus; dzēstie varianti tiek saglabāti kā `// Variant = Id,` komentāri; jaunie varianti turpinās pēc augstākā vēsturiskā numura. Numuri nekad netiek pārcelti uz citām funkcijām, tāpēc vecie klienti saglabā saderību kanārija atjauninājumu laikā. Numuri tiek ņemti tikai no `func.rs` izvades direktorijā: ja tas trūkst, bet citi ģenerētie faili joprojām pastāv, nav nolasāmi vai nav parsējami, ģenerēšana nekavējoties neizdodas, nevis tiek veikta pārnumurēšana; pilnīga izvades direktorijas dzēšana ir skaidri noteiktais veids, kā pārnumurēt.

## Ievades parametru iesaiņošana

Darbības ievades parametri tiek dekodēti vienoti vienā punktā:

- Darbības ievades parametri nav: pieprasījuma korpuss ir tukšs.
- Vienīgais darbības ievades parametrs ir struktūra: struktūra tiek dekodēta tieši.
- Vienīgais darbības ievades parametrs ir skālis, konteiners, kuple vai enum, vai arī ir vairāki ievades parametri: tiek ģenerēts slēpts `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` aizņēmumi tiek saglabāti, tāpēc iesaiņojošā struktūra nes dzīves ilgumu; `&[u8]` tiek glabāts kā `Vec<u8>` un atkārtoti aizņemts izsaukuma brīdī.
- Pēdējie secīgie `Option<T>` lauki automātiski saņem `#[icode(default)]`, tāpēc vecāki klienti tos var izlaist.

Katrais maršruts ģenerē arī `Service`, kas īsteno `RpcHandler`, un `service()` konstruktoru lietošanai ar `Router::put`.

## Tipu sasniedzamība

Skenētājs izseko `mod`, `use` un `pub use` saistībā ar ievades parametriem, atgriešanas vērtībām, straumes ierakstiem un darbības kļūdām, aptverot ceļa atkarības darba telpā, un ģenerē tikai patiešām sasniedzamos tipus.

- Ģeneriskās struktūras un enum tiek monomorfizētas, balstoties uz to konkrētajiem tipa argumentiem.
- `type` aliasi tiek automātiski izvērsti; aliasi, kas norādīti ar `--bigint-type`, neģenerē failus un tieši izmanto BigInt kodētāju.
- Lauka līmeņa `#[icode(skip)]`, `#[icode(default)]` un literalais `#[icode(default = ...)]` tiek sinhronizēti shēmā; vienkāršs `#[icode(default)]` tiek izsecināts tikai no tāda `Default::default()`, ko var statiski reproducēt.
- Gan konteinera līmeņa, gan lauka līmeņa `#[icode(...)]` tiek stingri parsēti; nezināmi atribūti un `default = ...` vienmēr rada kļūdas.
- Ģenerēšana neizdodas, norādot sākotnējā faila un rindas numuru, ja `Default` implementācija ir rakstīta ar roku, enumam trūkst `#[default]` vai ir vairāki, ir `Result` lauks, noklusējuma vērtība nav literāls, lauks bez skaidra noklusējuma seko noklusējuma laukam vai sasniedzamam tipam trūkst `Encode`/`Decode` atvasinājumi.

## Frontend artefakti

Frontend artefakti atspoguļo `icode.js`:

- Atkārtotas saliktas izteiksmes tiek izliktas failos `_e.js` un `_d.js`, atzīmētas ar `/*#__PURE__*/`; tipi ar identiskiem pārsūtīšanas formātiem tajā pašā nosaukuma telpā tieši pāreksportē pirmo kodētāju.
- Katrs nosaukts tips ģenerē `<Name>E.js` un `<Name>D.js`.
- Struktūras lauku indeksi tiek eksportēti kā `export const Name = { field: 0 }`; enum variantu numuri tiek eksportēti līdzīgi.
- Katrs maršruts ģenerē `<route>.js`, importējot `req` un `stream` no `--runtime`, un piesaistot funkcijas numuru, ievades kodētāju, rezultāta dekodētāju un kļūdu dekodētāju.
- `ty.d.ts` deklarē struktūras nosauktās tulples, tikai lasāmas indeksu konstantes, enum apvienojumus un variantus, kas nes datus.
- `///` dokumentācijas komentāri tiek pārnesti uz JS un `.d.ts`, pārveidoti par JSDoc.

## Ierobežojumi

- `HashMap` un `HashSet` nav icode kodētāja; lietojiet `BTreeMap` un `BTreeSet` tā vietā.
- Rekursīvi tipi tiek noraidīti, jo ģenerētais JS kodētājs nevar izteikt ciklus.
- `&[u8]` ievades tiek dekodētas kā `Vec<u8>` ietverošajā struktūrā un atkārtoti aizņemtas izsaukuma laikā, jo icode nav dekodētāja aizņemtajām baitu sliedēm.
- `Cow` atbalsta tikai `str`; skaidri norādīti dzīves laiki ļauj tikai `'_`, bet `'static` un nosaukti dzīves laiki tiek noraidīti; maināmas aizņēmuma ievades nav atbalstītas.
- `cfg` un `cfg_attr` nevar izmantot, lai nosacīti iekļautu API elementus, struktūras laukus vai enum variantus; ģenerators nevar novērtēt mērķa funkciju komandrindā un ziņos par kļūdu ar sākotnējā koda atrašanās vietu.
