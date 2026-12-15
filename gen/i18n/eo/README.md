[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simpligita ĉina](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Nul-makroa skanilo kaj kodgenerilo por la hio-API-stako.

Ĝi legas Rust-fontkodon el konvencia dosierujo, identigas ĉiujn dratajn formatotipojn atingeblajn el publikaj async-funkcioj, kaj eligas stabilan Rust-dispatcheron kune kun retumilaj enkodaj kaj malkodaj moduloj, kiuj estas bajtkongruaj kun Rust-icode.

## Instalado

```sh
cargo install --path gen
```

## Uzo

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametroj:

- `<api_dir>`: La dosierujo enhavanta `mod.rs` aŭ `lib.rs`; ĉiu publika submodulo sub ĝi mapas al vojaĝgrupo.
- `--rs`: Eliga dosierujo por `func.rs`, `mod.rs` kaj po-vojaĝaj dispatcheroj.
- `--js`: Eliga dosierujo por enkodaj kaj malkodaj moduloj, konstantoj kaj `.d.ts`-deklaroj.
- `--runtime`: Importa vojo por la antaŭflanka rultempo, defaŭlte `./_.js`.
- `--icode-pkg`: Paknomo aŭ fonta vojo por la antaŭflanka icode-rultempo, defaŭlte `@i18n.site/icode`.
- `--bigint-type`: Tipaj aliasoj por mapi al `u64n` aŭ `i64n`-BigInt-enkodado kaj malkodado; povas esti plurfoje donitaj aŭ apartigitaj per komoj.

## Skanaj konvencioj

Vojaĝoj estas publikaj submoduloj sub `api_dir`; ĉiu publika `async fn` en modulo estas interfaco, kaj la ordo de parametroj difinas la drata-ordin. Nestitaj publikaj moduloj sub vojaĝo restas en tiu vojaĝgrupo.

Kadraj parametroj estas ekskluditaj el la antaŭflankaj signaturoj:

- `&Ctx`.
- `SetCookie` kaj `SetHeader`—se iu el ili aperas, la interfaco estas markita kiel skribanta respondajn kaponojn.
- `Ext<T>`—ekstraktita el la petkonteksto kaj transdonita kiel `Ext(Rc<T>)`.
- `StreamTx<T>`—markas la interfacon kiel serverflankan flu-vokon; la eniga tipo estas `T`.

Ĉiuj aliaj parametroj estas komercaj enigaĵoj. La funkcio revenas `hio_api_core::Result<T>` aŭ `hio_api_core::Result<T, E>`; fluaj funkcioj revenas `hio_api_core::Result<()>` aŭ `hio_api_core::Result<(), E>`. Dratnivelaj `Result<T, E>`-enigaĵoj aŭ fluaj elementoj devas eksplicite indiki ambaŭ tipajn parametrojn kaj estas prezentataj kiel `core::result::Result`.

La vojoj de generitaj artefaktoj devas esti en ASCII. Post ASCII-majuskla faldado, la vojoj estas kontrolataj pri duplikatoj kontraŭ enkonstruitaj dosieroj kaj inter si; ne-ASCII-aj vojoj aŭ konfliktoj interrompas la procezon antaŭ ol ajna dosiero estas skribita.

## Stabila funkcio-numerado

Antaŭ generado, la antaŭa `Func`-enumo estas legita. Ekzistantaj variantoj konservas siajn numerojn; forigitaj variantoj estas konservitaj kiel `// Variant = Id,`-komentoj; novaj variantoj daŭrigas post la plej alta historia numero. Numeroj neniam estas reskribitaj al aliaj funkcioj, do malnovaj klientoj restas kongruaj dum kanaraj ĝisdatigoj. Numeroj devenas nur el `func.rs` en la eliga direktorio: se ĝi mankas dum aliaj generitaj dosieroj ankoraŭ ekzistas, estas neleĝeblaj aŭ neparseblaj, la generado tuj malsukcesas anstataŭ renumeri; forigi la tutan eligan direktorion estas la eksplcita maniero renumeri.

## Ĉirkaŭado de enigaj parametroj

Komercaj enigaj parametroj estas unuforme malkoditaj ĉe unu sola punkto:

- Neniaj komercaj enigaj parametroj: la petoŝarĝo estas malplena.
- La sola komerca enigaĵo estas strukturo: la strukturo estas malkodita rekte.
- La sola komerca enigaĵo estas skalaro, ujo, tupleto aŭ enumo, aŭ ekzistas pluraj enigaĵoj: estas generata kaŝita `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str`-pruntoj estas konservitaj, do la ĉirkaŭa strukturo portas vivdaŭron; `&[u8]` estas konservita kiel `Vec<u8>` kaj repruntita ĉe la vokmomento.
- Sinsekvaj finaaj `Option<T>`-kampoj aŭtomate ricevas `#[icode(default)]`, tiel ke malnovaj klientoj povas preterlasi ilin.

Ĉiu vojo ankaŭ generas `Service`-on efektivigantan `RpcHandler` kaj konstruilon `service()` por uzo kun `Router::put`.

## Atingebleco de tipoj

La skanilo spuras `mod`, `use` kaj `pub use` laŭ enigaj parametroj, revenaj valoroj, fluaj elementoj kaj komercaj eraroj, kovrante vojajn dependecojn ene de la labordomo, kaj generas nur vere atingeblajn tipojn.

- Ĝeneralaj strukturoj kaj enumoj estas monomorfigitaj surbaze de siaj konkretaj tipaj argumentoj.
- `type`-aliasoj estas aŭtomate vastigitaj; aliasoj specifitaj per `--bigint-type` ne generas dosierojn kaj rekte uzas la BigInt-kodilon.
- Kamp-nivelaj `#[icode(skip)]`, `#[icode(default)]` kaj laŭvortaj `#[icode(default = ...)]` estas sinkronigitaj en la skemon; nura `#[icode(default)]` estas derivita nur el `Default::default()`, kiun eblas statike reprodukti.
- Kaj ujo-nivelaj kaj kamp-nivelaj `#[icode(...)]` estas strikte parsataj; nekonataj atributoj kaj `default = ...` ĉiam produktas erarojn.
- Generado malsukcesas kun la fonta dosiero kaj lininombro, kiam `Default`-realigo estas permane skribita, enumo malhavas `#[default]` aŭ havas plurajn, `Result`-kampo estas ĉeesta, la defaŭlta valoro ne estas literalo, kampo sen eksplicita defaŭlto sekvas defaŭltan kampon, aŭ atingebla tipo ne havas `Encode`/`Decode`-derivojn.

## Frontendaj artefaktoj

Frontendaj artefaktoj spegulas `icode.js`:

- Repetitaj kombinitaj esprimoj estas eltiritaj en `_e.js` kaj `_d.js`, markitaj per `/*#__PURE__*/`; tipoj kun identaj retformatoj ene de la sama spaco reeksportas rekte la unuan kodilon.
- Ĉiu nomita tipo generas `<Name>E.js` kaj `<Name>D.js`.
- Indicoj de strukturfakoj estas eksportitaj kiel `export const Name = { field: 0 }`; nombroj de enumvariantoj estas eksportitaj simile.
- Ĉiu vojo generas `<route>.js`, importante `req` kaj `stream` el `--runtime`, kaj ligante la funkcian numeron, enigan kodilon, rezultan malkodilon kaj eraran malkodilon.
- `ty.d.ts` deklaras nomitajn strukturtuplojn, nurajn indickonstantojn, enumajn uniojn kaj variantojn kun pezaĵo.
- Komentoj per `///` estas transprenitaj en JS kaj `.d.ts`, konvertitaj al JSDoc.

## Limigoj

- `HashMap` kaj `HashSet` ne havas icode-kodilon; uzu anstataŭe `BTreeMap` kaj `BTreeSet`.
- Recursiaj tipoj estas rifuzataj, ĉar la generita JS-kodilo ne povas esprimi ciklojn.
- Enigaĵoj de tipo `&[u8]` estas malkoditaj kiel `Vec<u8>` en la envolva strukturo kaj repruntataj dum la voko, ĉar icode ne havas malkodilon por pruntitaj bajtaj tranĉaĵoj.
- `Cow` subtenas nur `str`; eksplicitaj vivdaŭroj permesas nur `'_`, dum `'static` kaj nomitaj vivdaŭroj estas rifuzataj; enigaĵoj kun ŝanĝebla prunto ne estas subtenataj.
- `cfg` kaj `cfg_attr` ne povas esti uzataj por limigi API-elementojn, strukturfakojn aŭ enumvariantojn; la generatoro ne povas taksi la celan funkcion sur la komandlinio kaj raportos eraron kun la loko en la fontkodo.
