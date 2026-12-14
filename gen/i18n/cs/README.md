[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Zjednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Nástroj pro skenování bez makel a generování kódu pro technologický stack hio API.

Čte Rustový zdrojový kód v dohodnutém adresáři, analyzuje všechny typy lineárního formátu dosažitelné z veřejných asynchronních funkcí a vytváří stabilní Rustový distribuční modul a modul pro kódování a dekódování v prohlížeči, který je na úrovni bajtů kompatibilní s icode v Rustu.

## Instalace

```sh
cargo install --path gen
```

## Použití

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametry:

- `<api_dir>`: Adresář obsahující `mod.rs` nebo `lib.rs`; každý veřejný podmodul pod ním odpovídá jedné skupině tras.
- `--rs`: Výstupní adresář pro `func.rs`, `mod.rs` a jednotlivé distribuční moduly tras.
- `--js`: Výstupní adresář pro modul kódování a dekódování, konstanty a deklarace `.d.ts`.
- `--runtime`: Cesta pro import runtimeu frontendu, výchozí `./_.js`.
- `--icode-pkg`: Název balíčku nebo cesta ke zdrojovému kódu runtimeu icode frontendu, výchozí `@i18n.site/icode`.
- `--bigint-type`: Alias typu, který má být mapován na kódování a dekódování BigInt `u64n` nebo `i64n`; lze jej zadat opakovaně nebo oddělit čárkami.

## Dohoda o skenování

Trasy jsou veřejné podmoduly v `api_dir`; každá veřejná `async fn` v modulu představuje rozhraní a pořadí parametrů odpovídá pořadí v lineárním formátu. Veřejné moduly vložené pod trasou se stále řadí do stejné skupiny tras.

Parametry frameworku se nezahrnují do podpisu frontendu:

- `&Ctx`.
- `SetCookie` a `SetHeader`; výskyt kteréhokoli z nich označí rozhraní jako zapisující do odpovědních hlaviček.
- `Ext<T>`; po extrakci z kontextu požadavku se předává jako `Ext(Rc<T>)`.
- `StreamTx<T>`; označí rozhraní jako serverové streamované volání, přičemž typ položek je `T`.

Všechny ostatní parametry jsou vstupními parametry obchodní logiky. Funkce vrací `hio_api_core::Result<T>` nebo `hio_api_core::Result<T, E>`; streamované funkce vrací `hio_api_core::Result<()>` nebo `hio_api_core::Result<(), E>`. Vstupní parametry `Result<T, E>` na úrovni lineárního formátu nebo prvky streamu musí uvádět oba typové parametry a zobrazit se jako `core::result::Result`.

Cesty generovaných výstupů musí být v ASCII. Po skládání velkých a malých písmen v cestách podle ASCII se zkontroluje jejich shoda s vestavěnými soubory i navzájem; ne-ASCII cesty nebo konflikty zastaví generování před zápisem jakéhokoli souboru.

## Stabilní číslování funkcí

Před generováním se načte předchozí výčet `Func`. Existující varianty si zachovají svá čísla, odstraněné varianty se ponechají v komentářích `// Variant = Id,` a nové varianty navazují na největší historické číslo. Čísla se nepřidělují jiným funkcím, takže během postupného nasazování zůstanou starší klienti kompatibilní. Čísla se berou pouze z `func.rs` ve výstupním adresáři; pokud tento soubor chybí, ale ostatní generované soubory stále existují, jsou nečitelné nebo nelze je analyzovat, generování selže namísto opětovného číslování. Explicitní opětovné číslování provedete odstraněním celého výstupního adresáře.

## Obalování vstupních parametrů

Vstupní parametry obchodní logiky se dekódují jednotně na jednom místě:

- Žádné vstupní parametry obchodní logiky: tělo požadavku je prázdné.
- Jediným vstupním parametrem obchodní logiky je struktura: struktura se dekóduje přímo.
- Jediným vstupním parametrem obchodní logiky je skalár, kontejner, tuple nebo výčet, nebo existuje více vstupních parametrů: vytvoří se skrytá struktura `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` si zachovává půjčení, takže obalová struktura obsahuje životnost; `&[u8]` se ukládá jako `Vec<u8>` a při volání se opět půjčuje.
- Po sobě jdoucí `Option<T>` na konci se automaticky doplní o `#[icode(default)]`, takže je starší klienti mohou vynechat.

Pro každou trasu se rovněž vytvoří `Service` implementující `RpcHandler` a konstruktor `service()` určený pro `Router::put`.

## Dosažitelnost typů

Skenovač sleduje `mod`, `use` a `pub use` prostřednictvím vstupních parametrů, návratových hodnot, prvků streamu a obchodních chyb, přičemž zahrnuje cestové závislosti v daném pracovním prostoru a vytváří pouze skutečně dosažitelné typy.

- Generické struktury a výčty se monostaticky specializují podle konkrétních argumentů.
- Aliasy `type` se automaticky rozbalí; aliasy zadané pomocí `--bigint-type` soubory nevytvářejí a přímo používají kódování a dekódování BigInt.
- Atributy `#[icode(skip)]`, `#[icode(default)]` a literální `#[icode(default = ...)]` na polích se synchronizují do schématu; samotný `#[icode(default)]` se odvozuje pouze pomocí `Default::default()`, kterou lze staticky reprodukovat.
- Atributy `#[icode(...)]` na úrovni kontejneru i polí se přísně analyzují; neznámé atributy i `default = ...` vyvolají chybu.
- Generování selže a uvede zdrojový soubor i číslo řádku, pokud je ručně implementován `Default`, výčet chybí nebo obsahuje více `#[default]`, pole má typ `Result`, výchozí hodnota není literál, po poli s výchozí hodnotou následuje další pole bez atributu výchozí hodnoty, nebo dosažitelnému typu chybí derivace `Encode` či `Decode`.

## Výstupy pro frontend

Výstupy pro frontend odpovídají `icode.js`:

- Opakující se složené výrazy se extrahují do `_e.js` a `_d.js` a označí se `/*#__PURE__*/`; typy se stejným lineárním formátem ve stejném prostoru jmen se přímo reexportují jako první dekódovací modul.
- Pro každý pojmenovaný typ se vytvoří `<Name>E.js` a `<Name>D.js>`.
- Indexy polí struktur se exportují jako `export const Name = { field: 0 }`; čísla variant výčtů se exportují obdobně.
- Pro každou trasu se vytvoří `<route>.js`, který z `--runtime` importuje `req` a `stream` a propojí číslo funkce, kodér vstupních parametrů, dekódovač výsledků a dekódovač chyb.
- `ty.d.ts` deklaruje pojmenované tuple struktur, konstanty indexů pro čtení, unie výčtů a varianty s tělem.
- Komentáře `///` se přenášejí do JS a `.d.ts` a převádějí se na JSDoc.

## Omezení

- `HashMap` a `HashSet` nemají icode kódování a dekódování, použijte prosím `BTreeMap` a `BTreeSet`.
- Rekurzivní typy budou zamítnuty, protože generované JS kódování a dekódování nedokáže vyjádřit cykly.
- Vstupní parametr `&[u8]` se v obalové struktuře dekoduje jako `Vec<u8>` a při volání se znovu půjčuje, protože icode nemá dekodér pro půjčované byteové řezy.
- `Cow` podporuje pouze `str`; explicitní životní cykly umožňují pouze `'_`, `'static` a pojmenované životní cykly budou zamítnuty; vstupní parametry s proměnným půjčováním nejsou podporovány.
- `cfg` a `cfg_attr` nelze použít k omezení položek API, polí struktur ani variant výčtových typů; generátor nedokáže vyhodnotit cílový feature na příkazovém řádku a vyvolá chybu s umístěním v zdrojovém kódu.
