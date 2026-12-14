[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Jednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Nástroj na skenovanie bez makier a generovanie kódu pre technologický stack hio API.

Číta Rustovský zdrojový kód v dohodnutom adresári, analyzuje všetky dosiahnuteľné typy lineárneho formátu verejných asynchrónnych funkcií a vytvára stabilný Rustový distribútor aj modul na kódovanie a dekódovanie v prehliadači, ktorý je na úrovni bajtov kompatibilný s Rustovým icode.

## Inštalácia

```sh
cargo install --path gen
```

## Použitie

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametre:

- `<api_dir>`: Adresár obsahujúci `mod.rs` alebo `lib.rs`; každý verejný podmodul v ňom zodpovedá jednej skupine trás.
- `--rs`: Výstupné adresáre pre `func.rs`, `mod.rs` a jednotlivé distribútory trás.
- `--js`: Výstupné adresáre pre modul na kódovanie a dekódovanie, konštanty a deklarácie `.d.ts`.
- `--runtime`: Cesta k importu časovej prevádzky prednej stránky, predvolene `./_.js`.
- `--icode-pkg`: Názov balíka alebo cesta k zdrojovému kódu icode časovej prevádzky prednej stránky, predvolene `@i18n.site/icode`.
- `--bigint-type`: Aliasy typov, ktoré treba mapovať na kódovanie a dekódovanie BigInt `u64n` alebo `i64n`; možno ich zadať opakovaně alebo oddeliť čiarkami.

## Dohoda o skenovaní

Trasy sú verejné podmoduly v `api_dir`; každá verejná `async fn` v module je jedným rozhraním a poradie parametrov zodpovedá poradiu lineárneho formátu. Vnorené verejné moduly pod trasou sa stále zaraďujú do rovnakej skupiny trás.

Parametre frameworku sa nezahŕňajú do podpisu prednej stránky:

- `&Ctx`.
- `SetCookie` a `SetHeader`; výskyt ktoréhokoľvek z nich označí rozhranie ako zapisujúce hlavičky odpovede.
- `Ext<T>`; po extrakcii z kontextu požiadavky sa odovzdá ako `Ext(Rc<T>)`.
- `StreamTx<T>`; označí rozhranie ako serverové volanie so streamovaním, pričom typ položky je `T`.

Všetky ostatné parametre sú vstupné parametre aplikácie. Funkcia vracia `hio_api_core::Result<T>` alebo `hio_api_core::Result<T, E>`; funkcia so streamovaním vracia `hio_api_core::Result<()>` alebo `hio_api_core::Result<(), E>`. Vstupné parametre `Result<T, E>` na úrovni linky aj prvky streamu musia uvádzať obe typové parametre a zobrazovať sa ako `core::result::Result`.

Cesty k generovaným výstupom musia byť v ASCII. Cesty sa po zjednotení veľkosti písmen podľa ASCII porovnajú so vstavanými súbormi a navzájom; ne-ASCII cesty alebo konflikty zastavia proces pred akýmkoľvek zápisom súboru.

## Stabilné číselné identifikátory funkcií

Pred generovaním sa načíta predchádzajúca enumerácia `Func`. Existujúce varianty si zachovávajú číselné identifikátory, odstránené varianty sa ponechajú s komentárom `// Variant = Id,` a nové varianty pokračujú po najvyššom historickom čísle. Číselné identifikátory sa nepriradia iným funkciám a počas postupného zavádzania verzií zostávajú kompatibilné so starými klientmi. Číselné identifikátory sa berú iba zo súboru `func.rs` vo výstupnom adresári; ak tento súbor chýba, hoci ostatné generované súbory existujú, sú nečitateľné alebo nemožno ich analyzovať, generovanie zlyhá namiesto prerozdelenia čísel; explicitné prerozdelenie čísel sa vykoná až po odstránení celého výstupného adresára.

## Obalenie vstupných parametrov

Vstupné parametre aplikácie sa dekódujú centralizovane na jednom mieste:

- Žiadne vstupné parametre aplikácie: nálož požiadavky je prázdna.
- Jediný vstupný parameter aplikácie je štruktúra: dekóduje sa priamo táto štruktúra.
- Jediný vstupný parameter aplikácie je skalár, kontajner, tuples alebo enumerácia, alebo existuje viacero vstupných parametrov: vygeneruje sa skrytá štruktúra `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` si zachováva požičiavanie, takže obalová štruktúra obsahuje parameter životnosti; `&[u8]` sa ukladá ako `Vec<u8>` a pri volaní sa z nej požičiava.
- Po sebe nasledujúce `Option<T>` na konci automaticky získajú `#[icode(default)]`, takže starí klienti ich môžu vynechať.

Pre každú trasu sa vygeneruje aj `Service` implementujúci `RpcHandler` a konštruktor `service()` určený pre `Router::put`.

## Dosiahnuteľnosť typov

Skenovač sleduje `mod`, `use` a `pub use` cez vstupné parametre, návratové hodnoty, prvky streamu a chyby aplikácie, pokrýva cestové závislosti v príslušnom pracovnom priestore a generuje iba skutočne dosiahnuteľné typy.

- Generické štruktúry a enumerácie sa monomorfizujú podľa konkrétnych argumentov.
- Aliasy `type` sa automaticky rozbalia; pre aliasy určené pomocou `--bigint-type` sa súbory negenerujú a priamo sa použije kódovanie a dekódovanie BigInt.
- Atribúty `#[icode(skip)]`, `#[icode(default)]` a literálne `#[icode(default = ...)]` na poliach sa synchronizujú do schémy; samotný `#[icode(default)]` sa odvodzuje iba pomocou `Default::default()`, ktorú možno staticky reprodukovať.
- Atribúty `#[icode(...)]` na úrovni kontajnera aj polí sa prísne analyzujú; neznáme atribúty a `default = ...` vždy vyvolajú chybu.
- Generovanie zlyhá a uvedie zdrojový súbor a číslo riadka, ak je ručne napísaný `Default`, enumerácii chýba `#[default]` alebo obsahuje viacero `#[default]`, pole má typ `Result`, výchozia hodnota nie je literál, po poli s výchozou hodnotou nasleduje pole neoznačené ako výchozie, alebo dosiahnuteľný typ neobsahuje odvodenie `Encode` alebo `Decode`.

## Výstupy pre prednú stránku

Výstupy pre prednú stránku zodpovedajú `icode.js`:

- Opakujúce sa zložené výrazy sa extrahujú do `_e.js` a `_d.js` a označia sa `/*#__PURE__*/`; v rovnakom priestore mien sa typy s rovnakým lineárnym formátom priamo reexportujú ako prvý kódovač a dekódovač.
- Pre každý pomenovaný typ sa vygenerujú súbory `<Name>E.js` a `<Name>D.js`.
- Indexy polí štruktúr sa exportujú ako `export const Name = { field: 0 }`; rovnako sa exportujú číselné identifikátory variantov enumerácie.
- Pre každú trasu sa vygeneruje `<route>.js`, ktorý importuje `req` a `stream` z `--runtime` a viaže naň číselný identifikátor funkcie, kódovač vstupných parametrov, dekódovač výsledkov a dekódovač chýb.
- Deklarácie `ty.d.ts` definujú pomenované tuples štruktúr, konštanty indexov iba na čítanie, zjednotené typy enumerácií a varianty s náložou.
- Komentáre `///` sa prenášajú do JS a `.d.ts` a konvertujú sa na JSDoc.

## Obmedzenia

- `HashMap` a `HashSet` nemajú icode kódovanie/dekódovanie, preto namiesto nich použite `BTreeMap` a `BTreeSet`.
- Rekurzívne typy budú odmietnuté, pretože generované JS kódovanie/dekódovanie nedokáže vyjadriť cykly.
- Vstupný parameter `&[u8]` sa v obalovej štruktúre dekóduje ako `Vec<u8>` a pri volaní sa na neho referuje, pretože icode nemá dekódovač pre referencie na byteové rezaňe.
- `Cow` podporuje iba `str`; explicitné životné cykly povoľujú iba `'_`, pričom `'static` a menované životné cykly budú odmietnuté; vstupné parametre s referenciami na modifikáciu sa nepodporujú.
- `cfg` a `cfg_attr` nemožno použiť na podmienené ohraničenie položiek API, polí štruktúr ani variantov enumerácií; generátor nedokáže v príkazovom riadku vyhodnotiť cieľový feature, preto hlási chybu spolu s umiestnením v zdrojovom kóde.
