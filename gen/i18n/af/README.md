[![lisensie](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Vereenvoudigde Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

'n Skandeer- en kodegenereringstoonstel sonder makros vir die hio-API-stapel.

Dit lees Rust-bronkode uit 'n konvensionele gids, identifiseer alle draadformaat-tipes wat vanaf openbare async-funksies bereikbaar is, en lewer 'n stabiele Rust-aflewerder saam met blaaier-inkodeer- en -dekodeermodules wat byte-kompatibel is met Rust-icode.

## Installasie

```sh
cargo install --path gen
```

## Gebruik

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parameters:

- `<api_dir>`: Die gids wat `mod.rs` of `lib.rs` bevat; elke openbare submodule daarin stem met 'n roete-groep ooreen.
- `--rs`: Uitvoer-gids vir `func.rs`, `mod.rs` en aflewerderlêers per roete.
- `--js`: Uitvoer-gids vir inkodeer- en -dekodeermodules, konstantes en `.d.ts`-verklarings.
- `--runtime`: Invoerpad vir die vooraand-runtime, verstek `./_.js`.
- `--icode-pkg`: Pakketnaam of bronpad vir die vooraand-icode-runtime, verstek `@i18n.site/icode`.
- `--bigint-type`: Tipe-aliasse wat na `u64n` of `i64n` BigInt-inkodeer- en -dekodeer toegewys moet word; kan herhaaldelik of deur komma's geskei aangegee word.

## Skandeerkonvensies

Rotes is openbare submodules onder `api_dir`; elke openbare `async fn` binne 'n module is 'n koppelvlak, en die volgorde van parameters bepaal die draadformaat-volgorde. Geneste openbare modules onder 'n roete bly binne daardie roete-groep.

Raamwerkparameters word uit die vooraand-handtekeninge uitgesluit:

- `&Ctx`.
- `SetCookie` en `SetHeader`—indien een van hulle voorkom, word die koppelvlak gemerk as een wat responskoppe skryf.
- `Ext<T>`—word uit die versoekkonteks onttrek en as `Ext(Rc<T>)` oorgedra.
- `StreamTx<T>`—merk die koppelvlak as 'n bedienerkant-stroomaanroep; die invoertipe is `T`.

Alle ander parameters is sake-invoerparameters. Die funksie lewer `hio_api_core::Result<T>` of `hio_api_core::Result<T, E>`; stroomfunksies lewer `hio_api_core::Result<()>` of `hio_api_core::Result<(), E>`. Invoerparameters of stromelemente op draadvlak van die tipe `Result<T, E>` moet albei tipeparameters uitdruklik spesifiseer en word as `core::result::Result` weergegee.

Die paaie van gegenereerde artefakte moet ASCII wees. Ná ASCII-hoofletter-omskakeling word paaie op duplisering nagegaan teen ingeboude lêers en teen mekaar; nie-ASCII-paaie of botsings word afgeblaas voordat enige lêers geskryf word.

## Stabiele funksienommering

Voor generering word die vorige `Func`-enum gelees. Bestaande variante behou hul nommers; verwyderde variante word as `// Variant = Id,`-kommentaar behou; nuwe variante gaan voort ná die hoogste historiese nommer. Nommers word nooit aan ander funksies toegeken nie, sodat ou kliënte tydens kanarie-opgradings versoenbaar bly. Nommers word slegs uit `func.rs` in die uitvoerkatalogus verkry: indien dit ontbreek terwyl ander gegenereerde lêers steeds teenwoordig, onleesbaar of onontleesbaar is, misluk generering onmiddellik in plaas daarvan om te hernommer; die uitvee van die hele uitvoerkatalogus is die uitdruklike manier om te hernommer.

## Invoerparameteromhulsel

Besigheidsinvoerparameters word eenvormig op een enkele punt ontleed:

- Geen besigheidsinvoerparameters nie: die versoeknutlaai is leeg.
- Die enigste besigheidsinvoer is 'n struktuur: die struktuur word direk ontleed.
- Die enigste besigheidsinvoer is 'n skalaar, houer, tuple of enum, of daar is veelvuldige invoere: 'n versteekte `#[derive(icode::Decode)] struct __<Route><Fn>Args` word gegenereer.
- `&str`-leenverwysings word behou, sodat die omhulselstruktuur 'n lewensduur dra; `&[u8]` word as `Vec<u8>` gestoor en op roeptyd weer geleen.
- Agtereenvolgende `Option<T>`-velde aan die einde ontvang outomaties `#[icode(default)]`, sodat ouer kliënte hulle kan weglaat.

Elke roete genereer ook 'n `Service` wat `RpcHandler` implementeer, asook 'n `service()`-konstruktor vir gebruik met `Router::put`.

## Tipe-bereikbaarheid

Die skandeerder volg `mod`, `use` en `pub use` langs invoerparameters, terugkeerwaardes, stroominskrywings en besigheidsfoute, dek padafhanklikhede binne die werkruimte en genereer slegs werklik bereikbare tipes.

- Generiese strukture en enums word gemonomorfiseer op grond van hul konkrete tipe-argumente.
- `type`-aliasse word outomaties uitgebrei; aliasse wat via `--bigint-type` gespesifiseer word, genereer geen lêers nie en gebruik die BigInt-kodek direk.
- Veldvlak-`#[icode(skip)]`, `#[icode(default)]` en letterlike `#[icode(default = ...)]` word na die skema gesinkroniseer; 'n blote `#[icode(default)]` word slegs afgelei uit 'n `Default::default()` wat staties gereproduseer kan word.
- Sowel houervlak- as veldvlak-`#[icode(...)]` word streng ontleed; onbekende eienskappe en `default = ...` lewer altyd foute.
- Generering misluk met die bronlêer en reëlnommer wanneer ’n `Default`-implementering handgeskryf is, ’n enum `#[default]` mis of meer as een het, ’n `Result`-veld teenwoordig is, die verstekwaarde nie ’n letterlike waarde is nie, ’n veld sonder ’n eksplisiete verstek ná ’n verstekveld volg, of ’n bereikbare tipe nie `Encode`/`Decode`-afleidings het nie.

## Voorkant-artefakte

Voorkant-artefakte weerspieël `icode.js`:

- Herhaalde saamgestelde uitdrukkings word na `_e.js` en `_d.js` uitgehaal en met `/*#__PURE__*/` gemerk; tipes met identiese draadformate binne dieselfde namespace her-eksporteer die eerste kodek direk.
- Elke benoemde tipe genereer `<Name>E.js` en `<Name>D.js`.
- Strukveldindekse word as `export const Name = { field: 0 }` geëksporteer; enumvariantnommers word op soortgelyke wyse geëksporteer.
- Elke roete genereer `<route>.js`, wat `req` en `stream` uit `--runtime` invoer en die funksienommer, invoerkodeerder, resultaatontsleutelaar en foutontsleutelaar bind.
- `ty.d.ts` verklaar strukbenoemde tuples, lees-enkelfous indekskonstantes, enum-unies en variantte wat laeding dra.
- `///`-dokumentasiekommentare word na JS en `.d.ts` oorgedra en na JSDoc omgeskakel.

## Beperkings

- `HashMap` en `HashSet` het geen icode-kodek nie; gebruik eerder `BTreeMap` en `BTreeSet`.
- Rekursiewe tipes word verwerp omdat die gegenereerde JS-kodek nie siklusse kan uitdruk nie.
- `&[u8]`-invoer word as `Vec<u8>` in die omhulselstruktuur ontsleutel en tydens die oproep weer geleen, omdat icode geen ontsleutelaar vir geleende byte-opsnydings het nie.
- `Cow` ondersteun slegs `str`; eksplisiete lewentydparameters laat slegs `'_` toe, terwyl `'static` en benoemde lewentydparameters verwerp word; veranderlike leen-invoer word nie ondersteun nie.
- `cfg` en `cfg_attr` kan nie gebruik word om API-items, strukveldte of enumvariantte te begrens nie; die generator kan nie die teikenkenmerk op die opdragreël evalueer nie en sal ’n fout met die bronkode se ligging rapporteer.
