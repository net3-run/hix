[![licenca](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![angleščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![poenostavljena kitajščina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Orodje za skeniranje brez makrov in generiranje kode za API celico hio.

Prebere Rustovo izvorno kodo iz privzete mape, določi vse tipe žičnega formata, dosegljive iz javnih asinhronih funkcij, ter izpiše stabilnega Rustovega razporejalca skupaj z brskalnikovskimi moduloma za kodiranje in dekodiranje, ki sta bajtno združljiva z Rustovim icode.

## Namestitev

```sh
cargo install --path gen
```

## Uporaba

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametri:

- `<api_dir>`: Mapa, ki vsebuje `mod.rs` ali `lib.rs`; vsak javni podmodul v njej ustreza skupini poti.
- `--rs`: Izhodna mapa za datoteko `func.rs`, `mod.rs` in datoteke razporejalcev po poteh.
- `--js`: Izhodna mapa za module za kodiranje in dekodiranje, konstante in izjave `.d.ts`.
- `--runtime`: Pot za uvoz sprednjega dela (runtime), privzeto `./_.js`.
- `--icode-pkg`: Ime paketa ali pot do izvora sprednjega dela icode runtime, privzeto `@i18n.site/icode`.
- `--bigint-type`: Tipni psevdonimi, ki se preslika v kodiranje/dekodiranje tipa `u64n` ali `i64n` BigInt; parameter lahko podate večkrat ali ločeno z vejicami.

## Pravila skeniranja

Poti so javni podmoduli v `api_dir`; vsaka javna `async fn` v modulu je vmesnik, vrstni red parametrov pa določa vrstni red žičnega formata. Gnezdeni javni moduli znotraj poti ostanejo v isti skupini poti.

Parametri ogrodja so izključeni iz podpisa sprednjega dela:

- `&Ctx`.
- `SetCookie` in `SetHeader`—če se pojavi kateri od njiju, se vmesnik označi kot pisanje glave odgovora.
- `Ext<T>`—izvleče se iz konteksta zahtevka in se preda kot `Ext(Rc<T>)`.
- `StreamTx<T>`—označi vmesnik kot pretokovni klic na strani strežnika; vhodni tip je `T`.

Vsi drugi parametri so poslovni vhodni parametri. Funkcija vrne `hio_api_core::Result<T>` ali `hio_api_core::Result<T, E>`; pretokovne funkcije vrnejo `hio_api_core::Result<()>` ali `hio_api_core::Result<(), E>`. Vhodni parametri tipa `Result<T, E>` na ravni žice ali elementi pretoka morajo izrecno navesti oba tipna parametra in se prikažejo kot `core::result::Result`.

Poti generiranih artefaktov morajo biti v ASCII-ju. Po normalizaciji velikosti pisave ASCII se poti preverjajo na podvojenke glede na vgrajene datoteke in med seboj; ne-ASCII poti ali konflikti prekinijo proces preden se katera koli datoteka zapiše.

## Stabilno številčenje funkcij

Pred generiranjem se prebere prejšnji enumeracijski tip `Func`. Obstoječe različice ohranijo svoje številke; izbrisane različice se ohranijo kot komentarji `// Variant = Id,`; nove različice se nadaljujejo po najvišji zgodovinski številki. Številke se nikoli ne ponovno dodelijo drugim funkcijam, zato stari odjemalci ostanejo združljivi med kanarskimi nadgradnjami. Številke izvirajo izključno iz datoteke `func.rs` v izhodnem imeniku: če te ni, medtem ko so druge generirane datoteke še vedno prisotne, nečitljive ali ne razčlenljive, generiranje neposredno ne uspe, namesto ponovnega številčenja; brisanje celotnega izhodnega imenika je izrecen način za ponovno številčenje.

## Ovijanje vhodnih parametrov

Poslovni vhodni parametri se dekodirajo enotno na enem samem mestu:

- Ni poslovnih vhodnih parametrov: telo zahtevka je prazno.
- Edini poslovni vhod je struktura: struktura se dekodira neposredno.
- Edini poslovni vhod je skalar, vsebnik, n-torka ali enumeracijski tip ali pa je vhodov več: generira se skrita struktura `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Posojila `&str` se ohranijo, zato struktura ovijača nosi življenjski rok; `&[u8]` se shrani kot `Vec<u8>` in se ponovno posodi ob klicu.
- Zaporedna končna polja `Option<T>` samodejno dobijo `#[icode(default)]`, zato jih lahko starejši odjemalci izpustijo.

Vsaka pot generira tudi `Service`, ki implementira `RpcHandler`, in konstruktor `service()` za uporabo z `Router::put`.

## Dosegljivost tipov

Skenirnik sledi `mod`, `use` in `pub use` vzdolž vhodnih parametrov, povratnih vrednosti, elementov pretoka in poslovnih napak, zajema odvisnosti poti znotraj delovnega prostora ter generira le resnično dosegljive tipe.

- Splošne strukture in enumeracijski tipi se monomorfizirajo glede na svoje konkretne tipe argumentov.
- Psevdonimi `type` se samodejno razširijo; psevdonimi, določeni s `--bigint-type`, ne generirajo datotek in neposredno uporabljajo kodek BigInt.
- Na ravni polja `#[icode(skip)]`, `#[icode(default)]` in literalni `#[icode(default = ...)]` se sinhronizirajo v shemo; samostojni `#[icode(default)]` se izpelje samo iz `Default::default()`, ki ga je mogoče statično reproducirati.
- Tako `#[icode(...)]` na ravni vsebnika kot na ravni polja se strogo razčlenjujeta; neznani atributi in `default = ...` vedno povzročijo napake.
- Generiranje ne uspe in poroči o izvorni datoteki in številki vrstice, če je ročno napisana implementacija `Default`, če enumeraciji manjka `#[default]` ali pa ga ima več, če je prisotno polje `Result`, če privzeta vrednost ni literal, če polje brez eksplicitne privzete vrednosti sledi polju s privzeto vrednostjo ali če dosegljivemu tipu manjkata izvoda `Encode`/`Decode`.

## Frontendni artefakti

Frontendni artefakti zrcalijo `icode.js`:

- Ponavljajoči se sestavljeni izrazi so izločeni v `_e.js` in `_d.js` ter označeni z `/*#__PURE__*/`; tipi z enako žično obliko v istem imenskem prostoru neposredno ponovno izvozijo prvi kodek.
- Vsak poimenovani tip ustvari `<Name>E.js` in `<Name>D.js`.
- Indeksi polj struktur so izvoženi kot `export const Name = { field: 0 }`; številke različic enumeracij so izvožene na podoben način.
- Vsaka pot ustvari `<route>.js`, ki uvaža `req` in `stream` iz `--runtime` ter veže številko funkcije, kodiralec vhodnih podatkov, dekodiralec rezultatov in dekodiralec napak.
- `ty.d.ts` deklarira poimenovane tuple struktur, konstante indeksov za samo branje, unije enumeracij in različice, ki nosijo obremenitev.
- Dokumentacijski komentarji `///` se prenašajo v JS in `.d.ts` ter se pretvorijo v JSDoc.

## Omejitve

- `HashMap` in `HashSet` nimata kodeka icode; namesto njiju uporabite `BTreeMap` in `BTreeSet`.
- Rekurzivni tipi so zavrnjeni, ker ustvarjeni JS kodek ne more izraziti ciklov.
- Vhodni podatki `&[u8]` se v ovijalni strukturi dekodirajo kot `Vec<u8>` in se ob času klica ponovno izposodijo, ker icode nima dekodirala za izposojene nize bajtov.
- `Cow` podpira samo `str`; eksplicitna življenjska obdobja dovoljujejo samo `'_`, medtem ko sta `'static` in poimenovana življenjska obdobja zavrnjena; vhodni podatki z mutabilno izposojo niso podprti.
- `cfg` in `cfg_attr` se ne moreta uporabljati za omejevanje elementov API-ja, polj struktur ali različic enumeracij; generator ne more ovrednotiti ciljne lastnosti s ukazne vrstice in bo poročal o napaki s krajem v izvorni kodi.
