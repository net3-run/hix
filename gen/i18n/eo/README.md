[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simpligita Ĉina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Senmakroa skanada kaj kodgenera ilo por la teknologia stako de la hio API.

Ĝi legas Rust-fontkodon en konvenciaj direktorioj, parsas ĉiujn atingeblajn liniajn formatajn tipojn de publikaj asinkronaj funkcioj, kaj eligas stabilan Rust-distribuilon kaj retumilan kodmalkodan modulon bajte kongruan kun Rust icode.

## Instalado

```sh
cargo install --path gen
```

## Uzo

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametroj:

- `<api_dir>`: direktorio enhavanta `mod.rs` aŭ `lib.rs`; ĉiu publika submodulo sub ĝi respondas al unu rutena grupo.
- `--rs`: la eliraj `func.rs`, `mod.rs` kaj direktorioj de ĉiu rutena distribuilo.
- `--js`: la eliraj kodmalkodaj moduloj, konstantoj kaj direktorio de `.d.ts`-deklaroj.
- `--runtime`: la importvojo de la frontenda rultempo, defaŭlte `./_.js`.
- `--icode-pkg`: la paka nomo aŭ fontkoda vojo de la frontenda icode-rultempo, defaŭlte `@i18n.site/icode`.
- `--bigint-type`: tipoj aliasaj, kiuj devas esti mapitaj al `u64n` aŭ `i64n` BigInt-kodmalkodado; ili povas esti plurfoje transdonitaj aŭ apartigitaj per komoj.

## Skanaj konvencioj

Rutoj estas publikaj submoduloj sub `api_dir`; ĉiu publika `async fn` en modulo estas interfaĉo, kaj la ordo de la parametroj estas la ordo de la linia formato. Publikaj moduloj nestitaj sub ruto ankoraŭ apartenas al tiu rutena grupo.

Kadraj parametroj ne eniras la frontendan subskribon:

- `&Ctx`.
- `SetCookie` kaj `SetHeader`; apero de iu el ili markas la interfaĉon por skribi respondajn kapon.
- `Ext<T>`, kiu post eltiro el la petkonteksto estas transdonita kiel `Ext(Rc<T>)`.
- `StreamTx<T>`, kiu markas la interfaĉon kiel server-fluan vokon, kun `T` kiel elementotipo.

Ĉiuj aliaj parametroj estas komercaj eniraj parametroj. Funkcioj returnas `hio_api_core::Result<T>` aŭ `hio_api_core::Result<T, E>`; fluaj funkcioj returnas `hio_api_core::Result<()>` aŭ `hio_api_core::Result<(), E>`. Eniraj parametroj aŭ fluaj elementoj de tipo `Result<T, E>` devas eksplicite indiki ambaŭ tipojn kaj estas renderitaj kiel `core::result::Result`.

La vojoj de la generitaj produktoj devas esti en ASCII. Post kiam la vojoj estas transformitaj al ĉefa- kaj minusklaj literoj laŭ ASCII, ili estas kontrolataj kontraŭ enkonstruitaj dosieroj kaj unu kontraŭ la alia; ne-ASCII-vojoj aŭ konfliktoj haltigas la procedon antaŭ ol ajna dosiero estas skribita.

## Stabilaj funkcio-numeroj

Antaŭ generado, la sistemo legas la antaŭan `Func`-enumon. Ekzistantaj variantoj konservas siajn numerojn; forigitaj variantoj estas konservitaj per komentoj `// Variant = Id,`, kaj novaj variantoj daŭrigas post la plej alta historia numero. Numeroj ne estas asignataj al aliaj funkcioj; dum griza ĝisdatigo, malnovaj klientoj restas kongruaj. Numeroj devenas nur el `func.rs` en la elira direktorio: se ĝi mankas dum aliaj generitaj dosieroj ankoraŭ ekzistas sed estas nelegeblaj aŭ neparseblaj, la generado tuj malsukcesas anstataŭ remeti numerojn; nur forigo de la tuta elira direktorio estas eksplicita remetiĝo de numeroj.

## Enpakado de eniraj parametroj

Ĉiuj komercaj eniraj parametroj estas malkodataj en unu loko:

- Se ne ekzistas komercaj eniraj parametroj, la petkorpo estas malplena.
- Se la sola komerca enira parametro estas strukturo, la strukturo estas rekte malkodata.
- Se la sola komerca enira parametro estas skalaro, ujo, tupleto aŭ enumo, aŭ se ekzistas pluraj eniraj parametroj, estas generata kaŝita `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` konservas la pruntan vivdaŭron, do la enpakanta strukturo ankaŭ havas vivdaŭron; `&[u8]` estas konservata kiel `Vec<u8>` kaj pruntata nur dum la voko.
- Sinsekvaj `Option<T>` ĉe la fino aŭtomate ricevas `#[icode(default)]`, tiel ke malnovaj klientoj povas preterlasi ilin.

Por ĉiu ruto estas ankaŭ generata `Service`, kiu efektivigas `RpcHandler`, kaj konstruilo `service()` por uzo kun `Router::put`.

## Atingebleco de tipoj

La skanilo sekvas `mod`, `use` kaj `pub use` tra eniraj parametroj, returnaj valoroj, fluaj elementoj kaj komercaj eraroj, kovrante la vojajn dependecojn de la koncerna laborspaco, kaj generas nur vere atingeblajn tipojn.

- Generikaj strukturoj kaj enumoj estas unuformigitaj laŭ konkretaj argumentoj.
- `type`-aliasoj estas aŭtomate disvolvataj; aliasoj specifitaj per `--bigint-type` ne generas dosierojn, sed rekte uzas BigInt-kodadon kaj -malkodadon.
- `#[icode(skip)]`, `#[icode(default)]` kaj laŭvortaj `#[icode(default = ...)]` sur kampoj estas samtempe transprenataj en la skemon; nuda `#[icode(default)]` estas derivata nur laŭ `Default::default()`, kiu povas esti statike reproduktita.
- Ĉiuj `#[icode(...)]` sur ujo- kaj kampnivoj estas strikte parsataj; nekonataj atributoj kaj `default = ...` ĉiuj kaŭzas eraron.
- Se `Default` estas mane skribita, se enumo mankas aŭ havas plurajn `#[default]`, se ekzistas `Result`-kampo, se la defaŭlta valoro ne estas laŭvorta, se post kampoj kun defaŭlto restas ne-markitaj kampoj, aŭ se atingebla tipo ne havas `Encode`- aŭ `Decode`-derivadon, la generado malsukcesas kaj indikas la fontdosieron kaj lininumeron.

## Frontendaj produktoj

La frontendaj produktoj kongruas kun `icode.js`:

- Repetitaj kompleksaj esprimoj estas eltiritaj al `_e.js` kaj `_d.js` kaj markitaj per `/*#__PURE__*/`; tipoj kun la sama nomo kaj sama linia formato en la sama nomspaco re-eksportas rekte la unuan kodmalkodilon.
- Por ĉiu nomita tipo estas generataj `<Name>E.js` kaj `<Name>D.js`.
- La kampaj indeksoj de strukturoj estas eksportataj kiel `export const Name = { field: 0 }`; la numeroj de enumvariantoj estas eksportataj sammaniere.
- Por ĉiu ruto estas generata `<route>.js`, kiu importas `req` kaj `stream` el `--runtime` kaj ligas la funkcian numeron, la enirparametran kodilon, la rezultan malkodilon kaj la eraran malkodilon.
- `ty.d.ts` deklaras strukturojn, nomitajn tupletojn, legeblajn indikajn konstantojn, enumajn uniojn kaj variantojn kun korpo.
- Komentoj komencantaj per `///` estas transdonataj al JS kaj `.d.ts` kaj konvertataj en JSDoc.

## Limigoj

- `HashMap` kaj `HashSet` ne havas icode-kodadon/malkodadon; uzu anstataŭe `BTreeMap` kaj `BTreeSet`.
- Rekursiaj tipoj estos rifuzitaj, ĉar la generita JS-kodado/malkodado ne povas priskribi ciklojn.
- `&[u8]` eniga parametro en envolva strukturo estas malkodata kiel `Vec<u8>`, kaj poste pruntata dum la voko, ĉar icode ne havas malkodilon por pruntitaj bajtaj sekcioj.
- `Cow` subtenas nur `str`; eksplicitaj vivdaŭroj permesas nur `'_`; `'static` kaj nomitaj vivdaŭroj estos rifuzitaj; enigaj parametroj kun ŝanĝebla prunto ne estas subtenataj.
- `cfg` kaj `cfg_attr` ne povas regi API-elementojn, strukturfakojn kaj enumeraciajn variantojn; la generanto ne povas taksi la celan funkcion en la komandlinio kaj raportos eraron kun fontkoda pozicio.
