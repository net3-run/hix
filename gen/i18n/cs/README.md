[![licence](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![angličtina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![zjednodušená čínština](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Nástroj pro skenování a generování kódu bez makr pro zásobník hio API.

Čte zdrojový kód Rustu ze standardního adresáře, identifikuje všechny typy wire-formátu dosažitelné z veřejných async funkcí a generuje stabilní dispatchovací modul Rustu spolu s moduly pro kódování a dekódování v prohlížeči, které jsou bajtově kompatibilní s Rust icode.

## Instalace

```sh
cargo install --path gen
```

## Použití

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametry:

- `<api_dir>`: Adresář obsahující `mod.rs` nebo `lib.rs`; každý veřejný podmodul v něm odpovídá jedné skupině cest.
- `--rs`: Výstupní adresář pro soubory `func.rs`, `mod.rs` a dispatchovací soubory pro jednotlivé cesty.
- `--js`: Výstupní adresář pro moduly kódování a dekódování, konstanty a deklarace `.d.ts`.
- `--runtime`: Cesta k importu front-endového runtime, výchozí hodnota `./_.js`.
- `--icode-pkg`: Název balíčku nebo cesta ke zdroji front-endového runtime icode, výchozí hodnota `@i18n.site/icode`.
- `--bigint-type`: Alias typů, které mají být mapovány na kódování a dekódování BigInt `u64n` nebo `i64n`; lze uvést opakovaně nebo oddělené čárkou.

## Konvence skenování

Cesty jsou veřejné podmoduly v `api_dir`; každá veřejná `async fn` v modulu představuje rozhraní a pořadí parametrů určuje pořadí ve wire-formátu. Vnořené veřejné moduly pod cestou zůstávají v rámci dané skupiny cest.

Parametry frameworku se do front-endových podpisů nezahrnují:

- `&Ctx`.
- `SetCookie` a `SetHeader` — pokud se kterýkoli z nich objeví, rozhraní se označí jako zapisující odpovědní hlavičky.
- `Ext<T>` — extrahuje se z kontextu požadavku a předává se jako `Ext(Rc<T>)`.
- `StreamTx<T>` — označuje rozhraní jako server-side streamovací volání; vstupní typ je `T`.

Všechny ostatní parametry jsou vstupními parametry obchodní logiky. Funkce vrací `hio_api_core::Result<T>` nebo `hio_api_core::Result<T, E>`; streamovací funkce vrací `hio_api_core::Result<()>` nebo `hio_api_core::Result<(), E>`. Vstupní parametry nebo prvky streamu typu `Result<T, E>` na úrovni wire musí explicitně uvádět oba typové parametry a zobrazují se jako `core::result::Result`.

Cesty vygenerovaných artefaktů musí být v ASCII. Po převodu na malá písmena se cesty prověří na duplikáty vůči vestavěným souborům i navzájem; ne-ASCII cesty nebo konflikty způsobí ukončení procesu ještě před zápisem jakýchkoli souborů.

## Stabilní číslování funkcí

Před generováním se načte předchozí výčet `Func`. Stávající varianty si zachovávají svá čísla; odstraněné varianty se ponechávají jako komentáře `// Variant = Id,`; nové varianty navazují na nejvyšší historické číslo. Čísla se nikdy nepřidělují jiným funkcím, takže starší klienti zůstávají kompatibilní i během kanárových aktualizací. Čísla pocházejí výhradně ze souboru `func.rs` ve výstupním adresáři: pokud tento soubor chybí, zatímco ostatní vygenerované soubory stále existují, jsou nečitelné nebo nelze jejich obsah analyzovat, generování selže namísto přečíslování; výslovným způsobem, jak čísla přečíslovat, je smazat celý výstupní adresář.

## Vnoření vstupních parametrů

Vstupní parametry obchodní logiky se dekodují jednotně v jediném bodě:

- Žádné vstupní parametry obchodní logiky: užitečné zatížení požadavku je prázdné.
- Jediným vstupem obchodní logiky je struktura: struktura se dekoduje přímo.
- Pokud je jediným vstupem obchodní logiky skalár, kontejner, tuple nebo výčet, nebo pokud existuje více vstupů, vygeneruje se skrytá struktura `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Půjčky typu `&str` se zachovávají, takže obalová struktura nese životní dobu; `&[u8]` se ukládá jako `Vec<u8>` a při volání se znovu půjčuje.
- Konsekutivní pole `Option<T>` na konci automaticky získají `#[icode(default)]`, takže je starší klienti mohou vynechat.

Pro každou trasu se rovněž vygeneruje `Service` implementující `RpcHandler` a konstruktor `service()` určený k použití s `Router::put`.

## Dosažitelnost typů

Skener sleduje `mod`, `use` a `pub use` v návaznosti na vstupní parametry, návratové hodnoty, položky streamování a chyby obchodní logiky, pokrývá závislosti cest v rámci pracovního prostoru a generuje pouze skutečně dosažitelné typy.

- Generické struktury a výčty se monomorfizují na základě jejich konkrétních typových argumentů.
- Aliasy typu `type` se automaticky rozbalí; aliasy specifikované pomocí `--bigint-type` negenerují soubory a přímo používají kodek BigInt.
- Atributy na úrovni polí `#[icode(skip)]`, `#[icode(default)]` a doslovné `#[icode(default = ...)]` se synchronizují do schématu; pouhý `#[icode(default)]` se odvozuje pouze z `Default::default()`, které lze staticky reprodukovat.
- Atributy `#[icode(...)]` na úrovni kontejneru i polí se přísně analyzují; neznámé atributy a `default = ...` vždy vyvolají chybu.
- Generování selže se zdrojovým souborem a číslem řádku, pokud je ručně napsána implementace `Default`, enumu chybí `#[default]` nebo jich má více, je přítomno pole typu `Result`, výchozí hodnota není literál, pole bez explicitní výchozí hodnoty následuje po poli s výchozí hodnotou, nebo dosažitelný typ nemá odvozené `Encode`/`Decode`.

## Frontendové artefakty

Frontendové artefakty kopírují `icode.js`:

- Opakované složené výrazy jsou extrahovány do `_e.js` a `_d.js`, označeny `/*#__PURE__*/`; typy se stejným formátem na drátě ve stejném prostoru jmen přímo reexportují první kodek.
- Každý pojmenovaný typ generuje `<Name>E.js` a `<Name>D.js`.
- Indexy polí struktur jsou exportovány jako `export const Name = { field: 0 }`; čísla variant enumů jsou exportována obdobně.
- Každá trasa generuje `<route>.js`, importuje `req` a `stream` z `--runtime` a váže číslo funkce, enkoder vstupu, dekoder výsledku a dekoder chyby.
- `ty.d.ts` deklaruje pojmenované n-tice struktur, konstanty indexů pouze pro čtení, unie enumů a varianty nesoucí užitečná data.
- Dokumentační komentáře `///` se přenášejí do JS a `.d.ts` a převádějí se na JSDoc.

## Omezení

- `HashMap` a `HashSet` nemají kodek icode; použijte místo nich `BTreeMap` a `BTreeSet`.
- Rekurzivní typy jsou odmítnuty, protože generovaný JS kodek nedokáže vyjádřit cykly.
- Vstupy typu `&[u8]` jsou dekódovány jako `Vec<u8>` ve wrapperové struktuře a znovu zapůjčeny v době volání, protože icode nemá dekoder pro zapůjčené řezy bajtů.
- `Cow` podporuje pouze `str`; explicitní životnosti umožňují pouze `'_`, zatímco `'static` a pojmenované životnosti jsou odmítnuty; vstupy s proměnným zapůjčením nejsou podporovány.
- `cfg` a `cfg_attr` nelze použít k omezení položek API, polí struktur nebo variant enumů; generátor nedokáže na příkazové řádce vyhodnotit cílovou funkci a oznámí chybu spolu s umístěním ve zdrojovém kódu.
