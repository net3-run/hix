[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angleščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Poenostavljena kitajščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Orodje za brezmakro preiskovanje in generiranje kode v tehnološkem sklopu hio API.

Prebere izvorno kodo Rust v predpisanih imenikih, analizira vse tipe linearnih formatov, dosegljive iz javnih asinhronih funkcij, ter izpiše stabilnega razdelilnika Rust in modul za kodiranje/dekodiranje v brskalniku, ki je bajtno združen z icode za Rust.

## Namestitev

```sh
cargo install --path gen
```

## Uporaba

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: imenik, ki vsebuje `mod.rs` ali `lib.rs`; vsaka javna podmodul znotraj njega ustreza eni skupini pot.
- `--rs`: imeniki za izpis `func.rs`, `mod.rs` in posameznih razdelilnikov pot.
- `--js`: imenik za izpis modulov za kodiranje/dekodiranje, konstant in deklaracij `.d.ts`.
- `--runtime`: pot za uvoz izvajalne okolja na prednjem koncu, privzeto `./_.js`.
- `--icode-pkg`: ime paketa ali pot do izvorne kode izvajalke icode na prednjem koncu, privzeto `@i18n.site/icode`.
- `--bigint-type`: tipni vzdevki, ki jih je treba preslikati v kodiranje/dekodiranje BigInt `u64n` ali `i64n`; parameter je mogoče navesti večkrat ali ločiti z vejicami.

## Pravila preiskovanja

Poti so javni podmoduli v `api_dir`; vsaka javna `async fn` znotraj modula je vmesnik, vrstni red parametrov pa določa vrstni red linearnih formatov. Javni moduli, vneseni v pot, še vedno sodijo v isto skupino pot.

Parametri ogrodja ne vključijo podpisa na prednjem koncu:

- `&Ctx`.
- `SetCookie` in `SetHeader`; pojava katerega koli od njiju vmesnik označi kot tistega, ki piše glave odgovora.
- `Ext<T>`; po izvlečku iz zahtevkovnega konteksta se preda kot `Ext(Rc<T>)`.
- `StreamTx<T>`; vmesnik označi kot strimenski klic na strežniku, vrsta elementov pa je `T`.

Vsi preostali parametri so poslovni vhodni parametri. Funkcija vrne `hio_api_core::Result<T>` ali `hio_api_core::Result<T, E>`, strimenska funkcija pa `hio_api_core::Result<()>` ali `hio_api_core::Result<(), E>`. Vhodni parameter `Result<T, E>` na ravni linije ali element strima mora navesti oba tipna parametra in se prikaže kot `core::result::Result`.

Pote do generiranih izhodov morajo biti v ASCII. Po zamenjavi velikosti črk v ASCII se poti preverjajo proti vgrajenim datotekam in med seboj; ne-ASCII poti ali spori povzročijo prekinitev, še preden se izpiše katera koli datoteka.

## Stabilno številčenje funkcij

Pred generiranjem se prebere prejšnja enumeracija `Func`. Številke obstoječih variant se ohranijo, izbrisane variante pa se ohranijo s komentarji `// Variant = Id,`; nove variante se nadaljujejo po največji številki iz preteklosti. Številke se ne prenesejo na druge funkcije, zato so med postopnimi nadgradnjami stari odjemalci še vedno združljivi. Številke izvirajo samo iz `func.rs` v izhodnem imeniku: če ta datoteka manjka, medtem ko druge generirane datoteke še obstajajo, niso berljive ali jih ni mogoče analizirati, generiranje neposredno ne uspe, namesto da bi se številke ponovno dodelile; za izrecno ponovno številčenje je treba izbrisati celoten izhodni imenik.

## Ovijanje vhodnih parametrov

Poslovni vhodni parametri se dekodirajo na enem mestu:

- Če ni poslovnih vhodnih parametrov, je obremenitev zahtevka prazna.
- Če je edini poslovni vhodni parameter struktura, se ta struktura dekodira neposredno.
- Če je edini poslovni vhodni parameter skalar, vsebnik, n-tica ali enumeracija ali če je vhodnih parametrov več, se ustvari skrita struktura `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` ohrani izposojo, zato ovijalna struktura vključuje življenjski čas; `&[u8]` se shrani kot `Vec<u8>`, pri klicu pa se izposoji.
- Zaporednim `Option<T>` na koncu se samodejno doda `#[icode(default)]`, zato jih lahko stari odjemalci izpustijo.

Za vsako pot se ustvarita tudi `Service`, ki implementira `RpcHandler`, in konstruktor `service()`, ki ga uporablja `Router::put`.

## Dosegljivost tipov

Preiskovalec sledi `mod`, `use` in `pub use` prek vhodnih parametrov, vračanih vrednosti, strimskih elementov in poslovnih napak, pri čemer zajame potne odvisnosti celotnega delovnega prostora in ustvari samo resnično dosegljive tipe.

- Generične strukture in enumeracije se monostativizirajo glede na konkretne argumente.
- Vzdevki `type` se samodejno razširijo; za vzdevke, navedene z `--bigint-type`, se datoteke ne ustvarjajo, temveč se neposredno uporabi kodiranje/dekodiranje BigInt.
- Priloge `#[icode(skip)]`, `#[icode(default)]` in literalne priloge `#[icode(default = ...)]` na poljih se sinhronizirajo v shemo; gola `#[icode(default)]` se izpelje samo na podlagi `Default::default()`, ki ga je mogoče statično reproducirati.
- Priloge `#[icode(...)]` na ravni vsebnika in polja se strogo analizirajo; neznane lastnosti in `default = ...` povzročijo napako.
- Generiranje ne uspe, če je `Default` ročno napisan, enumeraciji manjka ali ima več `#[default]`, polje je tipa `Result`, privzeta vrednost ni literal, po privzetem polju sledi še neoznačeno polje ali dosegljivemu tipu manjkata izpeljavi `Encode` ali `Decode`; ob tem se navedeta izvorna datoteka in številka vrstice.

## Izhodi na prednjem koncu

Izhodi na prednjem koncu so usklajeni z `icode.js`:

- Ponavljajoče se sestavljene izraze se izvleče v `_e.js` in `_d.js` ter označi z `/*#__PURE__*/`; tipe z istim linearnim formatom v istem imenskem prostoru se neposredno ponovno izvozi kot prvi kodirnik/dekodirnik.
- Za vsak poimenovani tip se ustvarita `<Name>E.js` in `<Name>D.js`.
- Indeksi polj struktur se izvozijo kot `export const Name = { field: 0 }`; enako se izvozijo tudi številke variant enumeracij.
- Za vsako pot se ustvari `<route>.js`, ki iz `--runtime` uvozi `req` in `stream` ter poveže številko funkcije, kodirnik vhodnih parametrov, dekodirnik rezultatov in dekodirnik napak.
- Datoteka `ty.d.ts` deklarira poimenovane n-tice struktur, konstante z indeksi za branje, združene enumeracije in variante z nosilnostjo.
- Komentarji `///` se prenesejo v JS in `.d.ts` ter pretvorijo v JSDoc.

## Omejitve

- `HashMap` in `HashSet` nimata kodeka icode; uporabite `BTreeMap` in `BTreeSet`.
- Rekurzivni tipi bodo zavrnjeni, ker generirani JS kodek ne more izraziti ciklov.
- Vhodni parameter `&[u8]` se v ovrezni strukturi odkodira kot `Vec<u8>`, ob klicu pa se uporabi posojilo, ker icode nima odkoderja za posojeno bajtno seznamec.
- `Cow` podpira samo `str`; eksplicitna življenjska doba dovoljuje le `'_`, `'static` in poimenovane življenjske dobe bodo zavrnjene; spremenljivi posojeni vhodni parametri niso podprti.
- `cfg` in `cfg_attr` ne moreta krmiliti elementov API-ja, polj struktur in variant enumeracij; generator ne more na ukazni vrstici ovrednotiti ciljne funkcije, zato bo sporočil napako s pozicijo v izvorni kodi.
