[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angol](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Egyszerűsített kínai](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

A hio API technológiai stackjének makrómentes szkennelő- és kódgeneráló eszköze.

A konvenció szerinti könyvtárakban lévő Rust-forráskódot olvassa be, elemezve a nyilvános aszinkron függvényekből elérható összes vonalformátum-típust; stabil Rust-elosztót, valamint a Rust icode-val bájtszinten megegyező böngészőbeli kódoló- és dekódolómódulokat állít elő.

## Telepítés

```sh
cargo install --path gen
```

## Használat

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paraméterek:

- `<api_dir>`: a `mod.rs` vagy `lib.rs` fájlt tartalmazó könyvtár, amely alatt minden nyilvános almodul egy útvonalcsoportnak felel meg.
- `--rs`: a kimeneti `func.rs`, `mod.rs` és az egyes útvonal-elosztó könyvtárok.
- `--js`: a kimeneti kódoló- és dekódolómódulok, konstansok és `.d.ts`-nyilatkozatok könyvtára.
- `--runtime`: a front-end futásidejének importálási útvonala, alapértelmezetten `./_.js`.
- `--icode-pkg`: a front-end icode-futásidejének csomagnév vagy forráskódpálya, alapértelmezetten `@i18n.site/icode`.
- `--bigint-type`: azok a típusaliasok, amelyeket `u64n`-re vagy `i64n`-re kell leképezni a BigInt-kódolás és -dekódolás során; többször is megadhatók, vagy vesszővel elválaszthatók.

## Szkennelési konvenció

Az útvonalak az `api_dir` alatti nyilvános almodulok; a modulon belüli minden nyilvános `async fn` egy interfész, amelynek paramétersorrendje a vonalformátum sorrendje. Az útvonal alatt beágyazott nyilvános modulok továbbra is ugyanahhoz az útvonalcsohoportnak felelnek meg.

A keretrendszeri paraméterek nem kerülnek be a front-end aláírásba:

- `&Ctx`.
- `SetCookie` és `SetHeader`: bármelyik előfordulása esetén az interfészt válaszfejléc-írásként jelöli.
- `Ext<T>`: a kérés kontextusából kinyerve `Ext(Rc<T>)` formában adódik át.
- `StreamTx<T>`: az interfészt szerveroldali streamhívásként jelöli, amelynek elemtípusa `T`.

A többi paraméter mind üzleti bemeneti paraméter. A függvény `hio_api_core::Result<T>` vagy `hio_api_core::Result<T, E>` értéket ad vissza; a streamfüggvények `hio_api_core::Result<()>` vagy `hio_api_core::Result<(), E>` értéket adnak vissza. A vonalszintű `Result<T, E>` bemeneti paraméter és streamelem mindkét típusparaméterét meg kell adni, és `core::result::Result` formában jelenik meg.

A generált termékek útvonalainak ASCII-karaktereket kell tartalmazniuk. Az útvonalakat ASCII szerinti nagybetű-kisbetű-összevonás után összevetik a beépített fájlokkal és egymással; nem ASCII útvonal vagy ütközés esetén a művelet bármely fájl kiírása előtt megszakad.

## Stabil függvényszámok

A generálás előtt a rendszer betölti az előző `Func` enumerációt. A meglévő változatok megőrzik számukat, a törölt változatokat `// Variant = Id,` megjegyzésként őrizzük meg, az új változatok pedig a történelmi legnagyobb számot követik. A számokat nem rendeljük át más függvényekhez, így a szürkeüzemmel végzett frissítés során a régi kliensek továbbra is kompatibilisek maradnak. A számok kizárólag a kimeneti könyvtárban lévő `func.rs`-ből erednek: ha ez hiányzik, miközben más generált fájlok még léteznek, de nem olvashatók vagy nem elemezhetők, a generálás közvetlenül sikertelen, ahelyett hogy újraszámolná; a számok explicit újraszámolásához a teljes kimeneti könyvtár törlése szükséges.

## Bemeneti paraméterek beburkolása

Az üzleti bemeneti paramétereket egységesen egyetlen helyen dekódoljuk:

- Üzleti bemeneti paraméter nélkül: a kérés terhei üres.
- Ha az egyetlen üzleti bemeneti paraméter struktúra: a struktúrát közvetlenül dekódoljuk.
- Ha az egyetlen üzleti bemeneti paraméter skalár, konténer, tuple vagy enumeráció, vagy több bemeneti paraméter van jelen: rejtett `#[derive(icode::Decode)] struct __<Route><Fn>Args` generálódik.
- A `&str` megőrzi a kölcsönzést, ezért a beburkoló struktúra életciklussal rendelkezik; a `&[u8]`-t `Vec<u8>`-ként tároljuk, a híváskor kölcsönözzük vissza.
- A végén egymást követő `Option<T>` elemekhez automatikusan hozzáadódik a `#[icode(default)]`, így a régi kliensek elhagyhatják őket.

Minden útvonalhoz létrejön továbbá egy `RpcHandler`-t implementáló `Service`, valamint a `Router::put` által használt `service()` konstruktor.

## Típuselérhetőség

A szkennelő a bemeneti paramétereken, visszatérési értékeken, streamelemeken és üzleti hibákon keresztül követi a `mod`, `use` és `pub use` utalásokat, lefedve a munkaterület útvonalfüggéseit, és csak a ténylegesen elérhető típusokat generálja.

- A generikus structok és enumok a konkrét típusargumentumok szerint monomorfizálódnak.
- A `type` aliasok automatikusan kibontásra kerülnek; a `--bigint-type` által megadott alias nem generál fájlt, hanem közvetlenül BigInt-kódolást és -dekódolást használ.
- A mezőket jelölő `#[icode(skip)]`, `#[icode(default)]` és a literál `#[icode(default = ...)]` szinkronban kerül a séma-ba; a sima `#[icode(default)]` csak a statikusan reprodukálható `Default::default()` alapján következtet.
- A konténerszintű és mezőszintű `#[icode(...)]` attribútumok egyaránt szigorúan értelmeződnek; az ismeretlen attribútumok és a `default = ...` mindig hibát eredményeznek.
- Kézzel írt `Default` implementáció, enumnél hiányzó vagy többszörös `#[default]`, `Result` mező, nem literál alapérték, alapértékű mező után nem alapértékű mező, vagy elérhető típusok `Encode` és `Decode` derive hiánya esetén a generálás sikertelen lesz, és megadja a forrásfájl-utat és a sorszámot.

## Frontend-kimenetek

A frontend-kimenetek az `icode.js`-hez igazodnak:

- Az ismétlődő összetett kifejezéseket `_e.js`-be és `_d.js`-be emelik ki, `/*#__PURE__*/` jellel; ugyanazon a névtéren azonos huzalformátumú típusok esetén közvetlenül az első kódoló/dekódolót exportálják újra.
- Minden nevesített típushoz `<Name>E.js` és `<Name>D.js` fájl jön létre.
- A struct mezőindexei `export const Name = { field: 0 }` formában exportálódnak; az enum variánsok számozása ugyanígy exportálásra kerül.
- Minden útvonalhoz `<route>.js` fájl jön létre, amely a `--runtime`-ból importálja a `req`-et és a `stream`-et, és köti a függvényazonosítót, a bemeneti kódolót, az eredmény dekódolóját és a hiba dekódolóját.
- A `ty.d.ts` a struct nevesített tuple-jait, a csak olvasható indexkonstansokat, az enum uniókat és a terheléssel rendelkező variánsokat deklarálja.
- A `///` kommentek átkerülnek a JS-be és a `.d.ts`-be, JSDoc-konverzióval.

## Korlátozások

- A `HashMap` és a `HashSet` nincs icode-kódolása és -dekódolása, ezért `BTreeMap` és `BTreeSet` használata javasolt.
- A rekurzív típusok elutasításra kerülnek, mivel a generált JS-kódolás és -dekódolás nem képes kifejezni a ciklust.
- A `&[u8]` bemeneti paramétert a csomagoló struktúrában `Vec<u8>` alakban dekódolják, majd a híváskor hivatkozássá alakítják, mivel az icode nem rendelkezik hivatkozási bájtág-dekódolóval.
- A `Cow` kizárólag `str` típust támogat; a kifejezett élettartamok közül csak az `'_` engedélyezett, az `'static` és a nevesített élettartamok elutasításra kerülnek; mutablis hivatkozási bemeneti paraméter nem támogatott.
- A `cfg` és a `cfg_attr` nem használható API-elemek, struktúra-mezők vagy enum-változatok feltételes kapcsológatásához; a generátor nem tudja parancssori szinten kiértékelni a cél feature-t, ezért a forráskód pozícióját tartalmazó hibaüzenetet ad.
