[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Engels](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Eenvoudige Chinees](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Makro-vrye skandeer- en kodegenereringstool vir die hio API-tegnologiestapel.

Dit lees Rust-bronkode in die ooreenstemmende gids, ontleed al die lynformaat-tipes wat deur openbare asynchrone funksies bereik kan word, en lewer 'n stabiele Rust-verspreider asook 'n blaaier-kodeer- en ontkodeermodule wat op bytvlak met Rust-icode versoenbaar is.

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
- `--rs`: Die `func.rs`, `mod.rs` en roeteverspreidingsgidsse wat uitgevoer word.
- `--js`: Die kodeer- en ontkodeermodule, konstantes en `.d.ts`-verklaringsgids wat uitgevoer word.
- `--runtime`: Die invoerpad vir die front-end-uitvoertyd; die verstek is `./_.js`.
- `--icode-pkg`: Die pakketaan- of bronkodepad vir die front-end-icode-uitvoertyd; die verstek is `@i18n.site/icode`.
- `--bigint-type`: Tipe-aliasse wat na `u64n`- of `i64n`-BigInt-kodeer- en ontkodeering toegewys moet word; dit kan herhaaldelik oorgedra of deur komma's geskei word.

## Skandeerkonvensie

Rotes is openbare submodules onder `api_dir`; elke openbare `async fn` binne 'n module is 'n koppelvlak, en die volgorde van parameters stem met die lynformaatvolgorde ooreen. Openbare modules wat onder 'n roete genest is, val steeds binne daardie roete-groep.

Raamwerkparameters verskyn nie in die front-end-handtekening nie:

- `&Ctx`.
- `SetCookie` en `SetHeader` — die voorkoms van enige een daarvan merk die koppelvlak as een wat responskoppe skryf.
- `Ext<T>`: Nadat dit uit die versoekkonteks onttrek is, word dit as `Ext(Rc<T>)` oorgedra.
- `StreamTx<T>`: Merk die koppelvlak as 'n bedienergestroomde oproep, met `T` as die itemtipe.

Alle ander parameters is sake-invoerparameters. 'n Funksie lewer `hio_api_core::Result<T>` of `hio_api_core::Result<T, E>`; 'n gestroomde funksie lewer `hio_api_core::Result<()>` of `hio_api_core::Result<(), E>`. `Result<T, E>`-invoerparameters of stromelemente op lynvlak moet albei tipeparameters spesifiseer en as `core::result::Result` weergegee word.

Die paaie van die gegenereerde output moet ASCII wees. Nadat paaie volgens ASCII-hoof- en kleinletters saamgevoeg is, word hulle met ingeboude lêers en mekaar op dubbele inskrywings nagegaan; nie-ASCII-paaie of botsings stop die proses voordat enige lêer geskryf word.

## Stabiele funksienommers

Voor generering word die vorige `Func`-enumerasie gelees. Bestaande variasies behou hul nommers; uitgevee variasies word met 'n `// Variant = Id,`-kommentaar behou, en nuwe variasies volg na die hoogste nommer uit die geskiedenis. Nommers word nie aan ander funksies toegewys nie, sodat ou kliënte tydens grysopgraderings steeds versoenbaar bly. Nommers word slegs uit `func.rs` in die uitvoergids verkry: as dit ontbreek terwyl ander gegenereerde lêers steeds bestaan, onleesbaar of ontleedbaar is, misluk die generering direk in plaas daarvan om nommers toe te ken; die hele uitvoergids moet uitgevee word vir uitdruklike hernoem.

## Invoerparameteromhulsel

Sake-invoerparameters word almal op een plek ontkodeer:

- Geen sake-invoerparameters nie: die versoeklading is leeg.
- Die enigste sake-invoerparameter is 'n struktuur: die struktuur word direk ontkodeer.
- Die enigste sake-invoerparameter is 'n skalêr, houer, tuple of enumerasie, of daar is verskeie invoerparameters: 'n verborge `#[derive(icode::Decode)] struct __<Route><Fn>Args` word gegenereer.
- `&str` behou die lening, waardeur die omhulselstruktuur 'n leeftydperk kry; `&[u8]` word as `Vec<u8>` gestoor en tydens die oproep weer geleen.
- Opeenvolgende `Option<T>`-parameters aan die einde word outomaties met `#[icode(default)]` gemerk, sodat ou kliënte dit kan weglaat.

Vir elke roete word ook 'n `Service` gegenereer wat `RpcHandler` implementeer, asook 'n `service()`-konstruktor wat deur `Router::put` gebruik kan word.

## Tipebereikbaarheid

Die skanner volg `mod`, `use` en `pub use` deur invoerparameters, terugwaardes, gestroomde items en sakefoute, en dek die padafhanklikhede binne die betrokke werkruimte; slegs tipes wat werklik bereik kan word, word gegenereer.

- Generiese strukture en enumerasies word volgens hul spesifieke tipe-argumente gestatiseer.
- `type`-aliasse word outomaties ontwikkel; aliasse wat met `--bigint-type` aangedui is, genereer geen lêers nie en gebruik direk BigInt-kodeer- en ontkodeering.
- `#[icode(skip)]`, `#[icode(default)]` en die letterlike `#[icode(default = ...)]` op velde word na die skema oorgedra; 'n los `#[icode(default)]` word slegs afgelei volgens `Default::default()` wat staties gereproduseer kan word.
- `#[icode(...)]` op houer- en veldvlak word streng ontleed; onbekende eienskappe en `default = ...` veroorsaak almal 'n fout.
- As `Default` handgeskryf is, 'n enumerasie ontbreek of verskeie `#[default]`-aanwysings bevat, 'n `Result`-veld bestaan, die verstekwaarde nie 'n letterlike is nie, daar ongemerkte velde ná 'n verstekveld is, of 'n bereikbare tipe nie 'n `Encode` of `Decode`-afleiding het nie, misluk die generering en gee die bronlêer en reëlnommer aan.

## Front-end-output

Die front-end-output is op `icode.js` gemik:

- Herhalende saamgestelde uitdrukkings word na `_e.js` en `_d.js` uitgehaal en met `/*#__PURE__*/` gemerk; tipes met dieselfde lynformaat in dieselfde naamruimte heruitvoer eenvoudig die eerste kodeer- en ontkodeermodule.
- Vir elke benoemde tipe word `<Name>E.js` en `<Name>D.js` gegenereer.
- Veldindekse van strukture word as `export const Name = { field: 0 }` uitgevoer; enumerasievariantnommers word eweneens uitgevoer.
- Vir elke roete word `<route>.js` gegenereer, wat `req` en `stream` vanaf `--runtime` invoer en die funksienommer, invoerparameter-kodeerder, resultaatontkoder en foutontkoder bind.
- `ty.d.ts` verklaar struktuur-benoemde tuples, lees-slegs-indekskonstantes, enumerasie-unies en variante met lading.
- `///`-kommentaar word na JS en `.d.ts` oorgedra en in JSDoc omskep.

## Beperkings

- `HashMap` en `HashSet` het geen icode-kodering/ontkodering nie; gebruik eerder `BTreeMap` en `BTreeSet`.
- Rekursiewe tipes word geweier, aangesien die gegenereerde JS-kodering/ontkodering nie siklusse kan uitdruk nie.
- `&[u8]`-invoerparameters word binne verpakkingsstrukture as `Vec<u8>` ontkodeer en eers tydens die aanroep geleen, aangesien icode geen ontkoderaar vir geleende byte-snitte het nie.
- `Cow` ondersteun slegs `str`; eksplisiete lewensduurtoestande laat slegs `'_` toe, terwyl `'static` en benoemde lewensduurtoestande geweier word; veranderbare geleende invoerparameters word nie ondersteun nie.
- `cfg` en `cfg_attr` kan nie API-items, struktuurvelde of enumvarianten stuur nie; die generator kan nie die teikenkenmerk op die opdragreël evalueer nie en sal met die bronkode se ligging 'n fout meld.
