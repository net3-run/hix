[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Nástroj na skenovanie a generovanie kódu bez makier pre stack hio API.

Číta zdrojový kód Rustu z konvenčného adresára, identifikuje všetky typy formátu prenosu dosiahnuteľné z verejných asynchrónnych funkcií a vytvára stabilný dispatchovací modul Rustu spolu s modulmi na kódovanie a dekódovanie pre prehliadač, ktoré sú bajtovo kompatibilné s Rust icode.

## Inštalácia

```sh
cargo install --path gen
```

## Použitie

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametre:

- `<api_dir>`: Adresár obsahujúci `mod.rs` alebo `lib.rs`; každý verejný podmodul v ňom zodpovedá skupine trás.
- `--rs`: Výstupný adresár pre `func.rs`, `mod.rs` a súbory dispatchera pre jednotlivé trasy.
- `--js`: Výstupný adresár pre moduly na kódovanie a dekódovanie, konštanty a deklarácie `.d.ts`.
- `--runtime`: Importná cesta k runtime pre frontend, predvolene `./_.js`.
- `--icode-pkg`: Názov balíka alebo zdrojová cesta k runtime icode pre frontend, predvolene `@i18n.site/icode`.
- `--bigint-type`: Aliasy typov, ktoré sa mapujú na kódovanie a dekódovanie BigInt `u64n` alebo `i64n`; možno ich zadať opakovane alebo oddelené čiarkou.

## Konvencie skenovania

Trasy sú verejné podmoduly v `api_dir`; každá verejná `async fn` v module predstavuje rozhranie a poradie parametrov určuje poradie vo formáte prenosu. Vnorené verejné moduly pod trasou zostávajú v rámci danej skupiny trás.

Parametre frameworku sa nezahŕňajú do signatúr pre frontend:

- `&Ctx`.
- `SetCookie` a `SetHeader`—ak sa objaví ktorýkoľvek z nich, rozhranie sa označí ako zapisujúce hlavičky odpovede.
- `Ext<T>`—extrahuje sa z kontextu požiadavky a odovzdáva sa ako `Ext(Rc<T>)`.
- `StreamTx<T>`—označuje rozhranie ako server-side streamovací hovor; vstupný typ je `T`.

Všetky ostatné parametre sú vstupné parametre aplikačnej logiky. Funkcia vracia `hio_api_core::Result<T>` alebo `hio_api_core::Result<T, E>`; streamovacie funkcie vracajú `hio_api_core::Result<()>` alebo `hio_api_core::Result<(), E>`. Vstupné parametre typu `Result<T, E>` alebo prvky streamu na úrovni prenosu musia explicitne uvádzať oba typové parametre a zobrazujú sa ako `core::result::Result`.

Cesty generovaných artefaktov musia byť v kódovaní ASCII. Po konverzácii veľkých a malých písmen sa cesty kontrolujú na duplikáty v porovnaní so vstavanými súbormi aj navzájom; cesty v ne-ASCII alebo konflikty spôsobia ukončenie spracovania ešte pred zápisom akéhokoľvek súboru.

## Stabilné číslovanie funkcií

Pred generovaním sa načíta predchádzajúci výčet `Func`. Existujúce varianty si zachovávajú svoje čísla; odstránené varianty sa ponechávajú ako komentáre `// Variant = Id,`; nové varianty pokračujú po najvyššom historickom čísle. Čísla sa nikdy nepridelia iným funkciám, takže starí klienti zostanú kompatibilní aj počas kanárových aktualizácií. Čísla sa berú výlučne zo súboru `func.rs` vo výstupnom adresári: ak chýba, hoci sú prítomné iné generované súbory, alebo je neprečitateľný či nemožno ho analyzovať, generovanie sa okamžite zlyhá namiesto prečíslovania; úplné vymazanie výstupného adresára je explicitným spôsobom, ako prečíslovať.

## Obalenie vstupných parametrov

Vstupné parametre podnikovej logiky sa dekódujú jednotne na jednom mieste:

- Ak neexistujú žiadne vstupné parametre podnikovej logiky, nálož požiadavky je prázdna.
- Jediným vstupom podnikovej logiky je štruktúra: tá sa dekóduje priamo.
- Jediným vstupom podnikovej logiky je skalár, kontajner, n-tica alebo výčet, alebo existuje viacero vstupov: vygeneruje sa skrytá štruktúra `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Návraty typu `&str` sa zachovávajú, takže obalová štruktúra nesie životnosť; `&[u8]` sa uloží ako `Vec<u8>` a pri volaní sa z nej opätovne vytvorí odkaz.
- Záverečné po sebe idúce polia `Option<T>` automaticky získajú `#[icode(default)]`, takže starší klienti ich môžu vynechať.

Každá trasa zároveň vygeneruje `Service` implementujúci `RpcHandler` a konštruktor `service()` určený na použitie s `Router::put`.

## Dostupnosť typov

Skener sleduje `mod`, `use` a `pub use` podľa vstupných parametrov, návratových hodnôt, záznamov streamovania a chýb podnikovej logiky, pričom zahŕňa závislosti ciest v rámci pracovného priestoru, a generuje iba skutočne dostupné typy.

- Generické štruktúry a výčty sa monomorfizujú na základe ich konkrétnych typových argumentov.
- Aliasy typu `type` sa automaticky rozbalia; aliasy špecifikované pomocou `--bigint-type` nevygenerujú žiadne súbory a priamo použijú kódovač BigInt.
- Atribúty na úrovni poľa `#[icode(skip)]`, `#[icode(default)]` a doslovný `#[icode(default = ...)]` sa synchronizujú do schémy; samotný `#[icode(default)]` sa odvodí iba z `Default::default()`, ktorý možno staticky reprodukovať.
- Atribúty `#[icode(...)]` na úrovni kontajnera aj poľa sa prísne overujú; neznáme atribúty a `default = ...` vždy vyvolajú chybu.
- Generovanie zlyhá so zdrojovým súborom a číslom riadka v prípade, že implementácia `Default` je napísaná ručne, enumu chýba `#[default]` alebo ich má viacero, je prítomné pole typu `Result`, predvolená hodnota nie je literálom, pole bez explicitnej predvolenej hodnoty nasleduje po poli s predvolenou hodnotou alebo dosiahnuteľný typ nemá odvodzované `Encode`/`Decode`.

## Frontendové artefakty

Frontendové artefakty sú zrkadlom `icode.js`:

- Opakované zložené výrazy sa extrahujú do `_e.js` a `_d.js` a označia sa poznámkou `/*#__PURE__*/`; typy s identickým sieťovým formátom v rámci toho istého priestoru mien priamo preexportujú prvý kodek.
- Každý pomenovaný typ generuje súbory `<Name>E.js` a `<Name>D.js>`.
- Indexy polí štruktúr sa exportujú ako `export const Name = { field: 0 }`; čísla variantov enumu sa exportujú rovnako.
- Každá trasa generuje súbor `<route>.js`, ktorý importuje `req` a `stream` z `--runtime` a viaže číslo funkcie, enkoder vstupu, dekoder výsledku a dekoder chyby.
- `ty.d.ts` deklaruje pomenované n-tice štruktúr, konštanty indexov len na čítanie, unie enumov a varianty s užitočným zaťažením.
- Dokumentačné komentáre `///` sa prenášajú do JS a `.d.ts` a konvertujú sa do JSDoc.

## Obmedzenia

- `HashMap` a `HashSet` nemajú kodek icode; namiesto nich použite `BTreeMap` a `BTreeSet`.
- Rekurzívne typy sa odmietajú, pretože generovaný JS kodek nedokáže vyjadriť cykly.
- Vstupy typu `&[u8]` sa v obalovej štruktúre dekódujú ako `Vec<u8>` a pri vyvolaní sa opätovne požičiavajú, pretože icode nemá dekoder pre požičiavané byteové rezy.
- `Cow` podporuje iba `str`; explicitné životné cykly povoľujú iba `'_`, zatiaľ čo `'static` a pomenované životné cykly sa odmietajú; vstupy s požičiavaním na zápis nie sú podporované.
- `cfg` a `cfg_attr` nemožno použiť na podmienené zahŕňanie položiek API, polí štruktúr alebo variantov enumov; generátor nedokáže na príkazovejriadke vyhodnotiť cieľovú vlastnosť a nahlási chybu s umiestnením v zdrojovom kóde.
