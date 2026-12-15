[![trwydded](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Saesneg](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Tsieinëeg Symlig](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Offer sganio a chynhyrchu cod heb ficro-macro ar gyfer stac API hio.

Mae'n darllen cod ffynhonnell Rust o gyfeiriadur confensiynol, yn datrys pob math ffurf-wifred y gellir cyrraedd o swyddogaethau async cyhoeddus, ac yn allbynnu dosbarthwr Rust sefydlog ynghyd â modiwlau codio/dadgodio porwr sy'n gydnaws ar lefel y maen â icode Rust.

## Gosod

```sh
cargo install --path gen
```

## Defnydd

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paramedrau:

- `<api_dir>`: Y cyfeiriadur sy'n cynnwys `mod.rs` neu `lib.rs`; mae pob is-fodwl cyhoeddus ynddo yn cyfateb i grŵp llwybr.
- `--rs`: Cyfeiriadur allbynnu ar gyfer ffeiliau `func.rs`, `mod.rs`, a dosbarthwyr per-llwybr.
- `--js`: Cyfeiriadur allbynnu ar gyfer modiwlau codio/dadgodio, cysonion, a datganiadau `.d.ts`.
- `--runtime`: Llwybr mewnforio ar gyfer y rhaglen waith y rhan flaen, ddiofyn `./_.js`.
- `--icode-pkg`: Enw pecyn neu lwybr ffynhonnell ar gyfer y rhaglen waith icode y rhan flaen, ddiofyn `@i18n.site/icode`.
- `--bigint-type`: Aliasau mathau i'w mapio i godio/dadcodio BigInt `u64n` neu `i64n`; gellir eu pasio droeon neu eu gwahanu â choma.

## Confensiynau Sganio

Mae llwybrau'n is-fodwlau cyhoeddus o dan `api_dir`; mae pob `async fn` cyhoeddus o fewn modwl yn rhyngwyneb, ac mae trefn y paramedrau'n pennu trefn y ffurf-wifred. Mae modwlau cyhoeddus sy'n nythol o dan llwybr yn aros yn y grŵp llwybr hwnnw.

Caiff paramedrau'r fframwaith eu heithrio o lofnodion y rhan flaen:

- `&Ctx`.
- `SetCookie` a `SetHeader`—os yw'r naill neu'r llall yn ymddangos, mae'r rhyngwyneb wedi'i farcio fel un sy'n ysgrifennu penodau ymateb.
- `Ext<T>`—yn cael ei dynnu o gytun y cais ac yn cael ei basio fel `Ext(Rc<T>)`.
- `StreamTx<T>`—yn marcio'r rhyngwyneb fel galwad ffrydio ochr gweinydd; y math mynediad yw `T`.

Mae pob paramedr arall yn baramedr mewnbwn busnes. Mae'r swyddogaeth yn dychwelyd `hio_api_core::Result<T>` neu `hio_api_core::Result<T, E>`; mae swyddogaethau ffrydio yn dychwelyd `hio_api_core::Result<()>` neu `hio_api_core::Result<(), E>`. Rhaid i baramedrau mewnbwn `Result<T, E>` ar lefel wifred neu elfennau ffryd nodi'r ddau baramedr math yn benodol, ac maent yn cael eu hysbrynol fel `core::result::Result`.

Rhaid i lwybrau'r arteffactau a gynhyrchir fod yn ASCII. Ar ôl troi achos ASCII, gwirir y lwybrau am ddeuoliaeth yn erbyn ffeiliau mewnol ac yn erbyn ei gilydd; mae lwybrau nad ydynt yn ASCII neu wrthdroi yn achosi torri'r broses cyn ysgrifennu unrhyw ffeiliau.

## Rhifio swyddogaethau sefydlog

Cyn y cynhyrchu, darllenir yr enum `Func` blaenorol. Mae amrywiadau presennol yn cadw eu rhifau; caiff amrywiadau a ddileir eu cadw fel sylwadau `// Variant = Id,`; mae amrywiadau newydd yn parhau ar ôl y rhif hanesyddol uchaf. Nid yw rhifau byth yn cael eu hail-ddynodi i swyddogaethau eraill, felly mae cleientiaid hynafol yn parhau'n gydnaws yn ystod uwchraddiadau canary. Daw'r rhifau dim ond o `func.rs` yn y cyfeiriadur allbwn: os nad yw'n bresennol tra bod ffeiliau eraill a gynhyrchir yn dal i fodoli, yn anghyfrwys, neu'n anghyfrifadwy, mae'r cynhyrchu yn methu'n llwyr yn hytrach na ailrifio; dileu'r cyfeiriadur allbwn cyfan yw'r ffordd benodol o ailrifio.

## Rhwystro paramedrau mewnbwn

Dadcodir paramedrau mewnbwn busnes yn unffurf mewn un pwynt:

- Dim paramedrau mewnbwn busnes: mae llwyth y cais yn wag.
- Yr unig fewnbwn busnes yw strwythur: dadcodir y strwythur yn uniongyrchol.
- Yr unig fewnbwn busnes yw sgalar, cynhwysydd, tupel, neu enum, neu mae sawl mewnbwn: cynhyrchir strwythur cudd `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- Cadwyd bythynnu `&str`, felly mae'r strwythur rhwystro yn caru oes; storir `&[u8]` fel `Vec<u8>` a chadwyd ei bythynnu eto ar adeg y galwad.
- Mae meysydd `Option<T>` olaf sy'n dilyn ei gilydd yn cael `#[icode(default)]` yn awtomatig, fel y gall cleientiaid hynafol eu heithrio.

Mae pob llwybr hefyd yn cynhyrchu `Service` sy'n gweithredu `RpcHandler` a chynhyrchydd `service()` i'w ddefnyddio gyda `Router::put`.

## Cyrraeddadwyedd mathau

Mae'r sganwr yn dilyn `mod`, `use`, a `pub use` ar hyd paramedrau mewnbwn, gwerthoedd dychwelyd, cofnodion ffrydio, a gwallau busnes, gan gynnwys dibyniaethau llwybr o fewn y gweithsfan, ac yn cynhyrchu dim ond mathau sy'n wirioneddol gyrraeddadwy.

- Mae strwythurau a enigmau generig yn cael eu monomorffio yn seiliedig ar eu hargymhelliadau math penodol.
- Mae aliasau `type` yn cael eu hangu'n awtomatig; nid yw aliasau a nodir drwy `--bigint-type` yn cynhyrchu ffeiliau ac yn defnyddio codwr BigInt yn uniongyrchol.
- Mae `#[icode(skip)]`, `#[icode(default)]`, a `#[icode(default = ...)]` llythrennol ar lefel maes yn cael eu cydamseru i'r schema; dim ond o `Default::default()` y gellir ei ailgynhyrchu'n statig y deillir `#[icode(default)]` ar ei ben ei hun.
- Mae `#[icode(...)]` ar lefel cynhwysydd a lefel maes yn cael eu dadansoddi'n llym; mae nodweddion anhysbys a `default = ...` bob amser yn cynhyrchu gwallau.
- Mae'r cynhyrchu yn methu gyda'r ffeil ffynhonnell a'r rhif llinell pan fydd `Default` yn cael ei ysgrifennu â llaw, pan fydd enum heb `#[default]` neu'n cael sawl un, pan fydd maes `Result` yn bresennol, pan nad yw'r gwerth rhagosodedig yn literal, pan fydd maes heb ragosodiad pendant yn dilyn maes rhagosodedig, neu pan fydd math cyrrhaeddadwy heb ddeilliadau `Encode`/`Decode`.

## Arteffactau'r rheng flaen

Mae arteffactau'r rheng flaen yn dryloywi `icode.js`:

- Caiff mynegiadau cymhleth sy'n cael eu hailadrodd eu tynnu i `_e.js` a `_d.js`, a'u marcio â `/*#__PURE__*/`; mae mathau â fformatau gwifren unigol o fewn yr enwranedd un yr un fath yn ail-allforio'r cydeoder cyntaf yn uniongyrchol.
- Mae pob math enwog yn cynhyrchu `<Name>E.js` a `<Name>D.js`.
- Caiff mynegai meysydd strwythur eu hail-allforio fel `export const Name = { field: 0 }`; caiff rhifau amrywiadau enum eu hail-allforio yn yr un ffordd.
- Mae pob llwybr yn cynhyrchu `<route>.js`, gan fewngofnodi `req` a `stream` o `--runtime`, ac yn rhwymo rhif y ffwythiant, y codiwr mewnbwn, y ddeoder canlyniad, a'r ddeoder gwall.
- Mae `ty.d.ts` yn datgan tuplau enwedig strwythur, cysonion mynegai darllen-unig, uno enwau, ac amrywiadau sy'n cludo llwyth.
- Caiff sylwadau dogfennu `///` eu cludo i JS a `.d.ts`, a'u trosi i JSDoc.

## Cyfyngiadau

- Nid oes gan `HashMap` a `HashSet` gydeoder icode; defnyddiwch `BTreeMap` a `BTreeSet` yn lle hynny.
- Caiff mathau ailadroddus eu gwrthod oherwydd na all y gydeoder JS a gynhyrchir fynegi cylchoedd.
- Caiff mewnbun `&[u8]` eu ddeoder fel `Vec<u8>` yn y strwythur gwrthydd a'i hailfenthygu ar adeg galw, oherwydd nad oes gan icode ddeoder ar gyfer darnau baid wedi'u benthyg.
- Mae `Cow` yn cefnogi `str` yn unig; mae bywydau penodol yn caniatáu `'_` yn unig, tra bo `'static` a bywydau enwedig yn cael eu gwrthod; nid yw mewnbun benthyg newidiol yn cael eu cefnogi.
- Nid yw `cfg` a `cfg_attr` yn gallu cael eu defnyddio i reoli eitemau API, meysydd strwythur, neu amrywiadau enum; ni all y cynhyrchydd werthuso'r nodwedd dargedu ar y llinell orchymyn a bydd yn adrodd gwall gyda lleoliad y cod ffynhonnell.
