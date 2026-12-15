[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Amûreke skanîkirin û hilberandina kodê ya bê-makro ji bo staka API-ya hio.

Ew koda çavkaniyê ya Rustê ji peldankeke kevneşopî dixwîne, hemû cureyên formata têkiliyê yên ku ji fonksiyonên async ên giştî tên gihîştin çareser dike, û dispacherêke Rustê ya stabîl bi modulên encode/decode yên gerokê re derdixe ku ji aliyê bytean ve bi Rust icode re lihevhatî ne.

## Sazkirin

```sh
cargo install --path gen
```

## Bikaranîn

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametere:

- `<api_dir>`: Peldankeke ku `mod.rs` an `lib.rs` dihewîne; her sub-moduleke giştî ya di binê wê de bi komeke rê ve tê girêdan.
- `--rs`: Peldaneka derxistinê ji bo `func.rs`, `mod.rs` û pelên dispacherê yên her rêyê.
- `--js`: Peldaneka derxistinê ji bo modulên encode/decode, sabîtekan û daxuyaniyên `.d.ts`.
- `--runtime`: Rêya importê ji bo runtime-a pêşveçûnê, default `./_.js`.
- `--icode-pkg`: Navê pakêtê an rêya çavkaniyê ji bo runtime-a icode ya pêşveçûnê, default `@i18n.site/icode`.
- `--bigint-type`: Aliasên cureyê ku bi `u64n` an `i64n` re ji bo encode/decode-a BigInt tên girêdan; dikarin gelek caran an bi komayî bên dayîn.

## Konvansiyonên Skanîkirinê

Rê, sub-modulên giştî ne yên di binê `api_dir` de; her `async fn` ya giştî di nav modulekê de interfaceyek e, û rêza parameterean rêza formata têkiliyê diyar dike. Modulên giştî yên navxweyî di binê rêyekê de di heman koma rêyê de dimînin.

Parametereyên çarçoveyê ji îmzayên pêşveçûnê tên derxistin:

- `&Ctx`.
- `SetCookie` û `SetHeader`—heke yek ji wan xuya bibe, interface wekî ku serşokên bersivê dinivîse tê nîşankirin.
- `Ext<T>`—ji konteksta daxwazê tê derxistin û wekî `Ext(Rc<T>)` tê derbas kirin.
- `StreamTx<T>`—interface wekî bangkirina herikîna aliyê serverê nîşan dike; cureya ketinê `T` e.

Hemû parametereyên din parametereyên karsaziyê ne. Fonksiyon `hio_api_core::Result<T>` an `hio_api_core::Result<T, E>` vedigere; fonksiyonên herikînê `hio_api_core::Result<()>` an `hio_api_core::Result<(), E>` vedigere. Parametereyên ketinê yên `Result<T, E>` di asta têkiliyê de an hêmanên herikînê divê her du parametereyên cureyê bi awayekî eşkere diyar bikin û wekî `core::result::Result` tên nîşandan.

Rêyên artefaktên çêkirî divê ASCII bin. Piştî yekîtkirina tîpa mezin/biran a ASCII-yê, rê li hemberî pelên hundirîn û li hemberî hev ji bo dubarebûnê tên kontrolkirin; rêyên ne-ASCII an nakokî berî ku pel tên nivîsandin pêvajoyê bişkînin.

## Jimardina fonksiyonan a stabîl

Berî çêkirinê, enum-a `Func` a berê tê xwendin. Variantên heyî hejmarên xwe diparêzin; variantên jêbirî wekî şîroveyên `// Variant = Id,` tên parastin; variantên nû piştî bilindtirîn hejmara dîrokî berdewam dikin. Hejmar qet ji bo fonksiyonên din nayên veqetandin, ji ber vê yekê xerîdarên kevn di dema nûvekirinên canary de jî lihevhatî dimînin. Hejmar tenê ji `func.rs` di peldanka derketinê tên standin: heke ew tune be, lê pelên din ên çêkirî hîn jî hebin, nexwendbar bin, an neparsebar bin, çêkirin rasterast têk diçe, ne ku ji nû ve hejmar bikin; jêbirina tevahiya peldanka derketinê awayê eşkere yê ji nû ve hejmarkirinê ye.

## Pêçandina parametreyên têketinê

Parametreyên têketinê yên bazirganî di yek xalê de bi awayekî yekgirtî tên decode kirin:

- Tu parametreya têketinê ya bazirganî tune ye: barê daxwazê vala ye.
- Têketina yekane ya bazirganî struct e: struct rasterast tê decode kirin.
- Têketina yekane ya bazirganî scalar, container, tuple an enum e, an jî çend têketin hene: struct-a veşartî ya `#[derive(icode::Decode)] struct __<Route><Fn>Args` tê çêkirin.
- Borrows-ên `&str` tên parastin, ji ber vê yekê struct-a wrapper dema jiyanê (lifetime) digire; `&[u8]` wekî `Vec<u8>` tê hilanîn û di dema bangkirinê de ji nû ve tê borrow kirin.
- Qadên `Option<T>` yên li dawiyê û li pey hev bi awayekî xweber `#[icode(default)]` werdigirin, da ku xerîdarên kevn bikaribin wan derbaskirin.

Her route jî `Service`-ek çêdike ku `RpcHandler` pêk tîne, û constructor-ek `service()` ji bo bikaranînê bi `Router::put` re.

## Gihîştbariya cureyan

Scanner li ser `mod`, `use` û `pub use` li ser parametreyên têketinê, nirxên vegerandinê, entry-ên streaming û xeletiyên bazirganî dişopîne, girêdayîbûnên rêyê di hundirê workspace de digire nav xwe û tenê cureyên bi rastî gihîştbar çêdike.

- Struct û enum-ên generic li gorî argumanên wan ên cureyê yên konkret tên monomorphize kirin.
- Alias-ên `type` bi awayekî xweber tên berfirehkirin; alias-ên ku bi `--bigint-type` tên diyarkirin tu pelan çênakin û rasterast codec-a BigInt bi kar tînin.
- Di asta qadê de `#[icode(skip)]`, `#[icode(default)]` û `#[icode(default = ...)]` yên literal di schema de tên hevahengkirin; `#[icode(default)]`-eke tenê ji `Default::default()`-eke ku bi awayekî statîk dikare were dubarekirin tê derxistin.
- Hem `#[icode(...)]`-ên di asta container de û hem jî yên di asta qadê de bi tundî tên parse kirin; attribute-ên nenas û `default = ...` her tim xeletî çêdikin.
- Hilberandin dikeve devê xwe bi pelê çavkanî û hejmara rêzê dema ku impl-ek `Default` bi destan hatibe nivîsandin, enumek `#[default]` tune be an jî gelek hebin, qadeke `Result` hebe, nirxa default ne literal be, qadeke bê default-a eşkere piştî qadeke default were danîn, an jî cureyek gihîştî derîvên `Encode`/`Decode` tune bin.

## Artêfaktên pêş-biçûk

Artêfaktên pêş-biçûk `icode.js` dişibin:

- Derbirînên pêkhatî yên dubarekirî tên derxistin bo `_e.js` û `_d.js` û bi `/*#__PURE__*/` tên nîşankirin; cureyên ku di heman namespaceê de formên wire-yê yekwek in, codec-a yekem rasterast ji nû ve derdixin.
- Her cureyek bi nav `<Name>E.js` û `<Name>D.js` diafirîne.
- Indeksa qadên structê wek `export const Name = { field: 0 }` tên derxistin; hejmarên variantên enumê jî bi heman awayî tên derxistin.
- Her rêç `<route>.js` diafirîne, `req` û `stream` ji `--runtime` hildigire, û hejmara fonksiyonê, encoder-a inputê, decoder-a encamê û decoder-a xeletiyê girêdide.
- `ty.d.ts` tuple-yên bi navê structê, sabîtên indeksê yên tenê-xwendinê, unionên enumê û variantên hilgirê payloadê ragihîne.
- Şîroveyên belgeyê yên `///` tên veguhastin bo JS û `.d.ts` û tên veguherandin bo JSDoc.

## Sînordarî

- `HashMap` û `HashSet` codec-a icode tune ne; li şûna wan `BTreeMap` û `BTreeSet` bi kar bînin.
- Cureyên recursive tên redkirin, ji ber ku codec-a JS-a hilberandî nikare çerxan temsîl bike.
- Inputên `&[u8]` di struct-a wrapperê de wek `Vec<u8>` tên decodekirin û di dema bangkirinê de ji nû ve tên borrowkirin, ji ber ku icode ji bo slice-yên byte-yên borrowkirî decoder tune ye.
- `Cow` tenê ji bo `str` piştgirî dide; lifetimesên eşkere tenê `'_` dihêlin, lê `'static` û lifetimesên bi nav tên redkirin; inputên borrow-a guhêrbar nayên piştgirîkirin.
- `cfg` û `cfg_attr` nikarin ji bo kontrolkirina itemên API, qadên structê an variantên enumê bên bikaranîn; generator nikare feature-a hedefê li ser command line binirxîne û xeletiyek bi cihê pelkoda çavkanîyê ragihîne.
