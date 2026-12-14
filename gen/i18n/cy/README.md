[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Saesneg](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Tsineg syml](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Offeryn sganio heb drothyn a chynhyrchu cod ar gyfer y stack API hio.

Mae'n darllen cod ffynhonnell Rust o gylchoedd arferedig, yn dadansoddi pob math ffurff llinell sy'n gyrraeddadwy gan ffwythiannau asyn cron cyhoeddus, ac yn cynhyrchu dosbarthwr Rust sefydlog yn ogystal â modiwlau codio a dadgodio ar y porwr sy'n gyson â icode Rust ar lefel baitiau.

## Gosod

```sh
cargo install --path gen
```

## Defnydd

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paramedrau:

- `<api_dir>`: Cyfeiriadur sy'n cynnwys `mod.rs` neu `lib.rs`, lle mae pob is-modwl cyhoeddus isod yn cyfateb i un grŵp llwybrau.
- `--rs`: Cyfeiriadur allbwn ar gyfer `func.rs`, `mod.rs` a chylchoedd dosbarthwyr llwybrau.
- `--js`: Cyfeiriadur allbwn ar gyfer modiwlau codio a dadgodio, cysonion a datganiadau `.d.ts`.
- `--runtime`: Llwybr mewnforio amser rhedeg y blaen; yn ddiofol `./_.js`.
- `--icode-pkg`: Enw pecyn neu lwybr cod ffynhonnell ar gyfer amser rhedeg icode y blaen; yn ddiofol `@i18n.site/icode`.
- `--bigint-type`: Aliasau math sydd angen eu mapio at godio a dadgodio BigInt `u64n` neu `i64n`; gellir eu trosglwyddo droeon neu eu gwahanu â choma.

## Confensiynau sganio

Mae llwybrau yn is-modwlau cyhoeddus o dan `api_dir`; mae pob `async fn` cyhoeddus o fewn modwl yn rhyngwyneb, a dilyna trefn y paramedrau drefn y ffurff llinell. Mae modwlau cyhoeddus sy'n nythu o dan lwybr yn parhau i gael eu neilltuo i'r grŵp llwybr hwnnw.

Nid yw paramedrau'r fframwaith yn myned i llofnod y blaen:

- `&Ctx`.
- `SetCookie` a `SetHeader`; os yw un ohonynt yn ymddangos, nodir y rhyngwyneb fel un sy'n ysgrifennu penawdau ymateb.
- `Ext<T>`, caiff ei dynnu o gyd-destun y gofyniad ac ei drosglwyddo fel `Ext(Rc<T>)`.
- `StreamTx<T>`, sy'n nodi'r rhyngwyneb fel galwad ffrydio ar y gweinydd, gyda math yr elfen yn `T`.

Mae'r gweddill o'r paramedrau i gyd yn fewnbwn busnes. Mae'r ffwythiant yn dychwelyd `hio_api_core::Result<T>` neu `hio_api_core::Result<T, E>`; mae ffwythiant ffrydio yn dychwelyd `hio_api_core::Result<()>` neu `hio_api_core::Result<(), E>`. Rhaid nodi dau baramedr math ar gyfer `Result<T, E>` ar lefel y llinell neu elfennau ffrydio, a'u harddangos fel `core::result::Result`.

Rhaid i lwybrau'r cynnyrch gynhyrchu fod yn ASCII. Ar ôl plicio llythrennau mawr a bach yn ôl ASCII, gwirir wrth ffeiliau mewnol a'u gilydd; os oes lwybr nad yw'n ASCII neu wrthdaro, caiff y broses ei hofe cyn ysgrifennu unrhyw ffeil.

## Rhifau ffwythiannau sefydlog

Cyn cynhyrchu, darllenir yr enwgraff `Func` o'r tro diwethaf. Cadwir rhifau fersiynau presennol; caiff fersiynau a ddilewyd eu cadw fel sylwadau `// Variant = Id,`; mae fersiynau newydd yn dilyn o'r rhif mwyaf hanesyddol. Ni chaiff rhifau eu hail neilltuo i ffwythiannau eraill, ac yn ystod uwchraddio grisiau bydd cleientiaid hen yn dal yn gydnaws. Dim ond o `func.rs` yn y cyfeiriadur allbwn y daw'r rhifau: os yw'n absennol tra bod ffeiliau cynhyrchu eraill yn dal i fodoli, yn anghyfrifadwy neu'n anghydnaws â dadansoddiad, mae'r cynhyrchu yn methu yn syth yn hytrach na rhifoli o'r newydd; dim ond trwy ddileu'r cyfeiriadur allbwn cyfan y gellir ail-rifoli'n amlwg.

## Pecynnu mewnbwn

Mae mewnbwn busnes i gyd yn cael ei ddecodio mewn un lle:

- Heb fewnbwn busnes: mae corff y gofyniad yn wag.
- Os mai unig fewnbwn busnes yw strwythur: caiff y strwythur ei ddecodio'n uniongyrchol.
- Os mai unig fewnbwn busnes yw gwerth sylfaenol, cynhwysydd, tuple neu enwgraff, neu os oes sawl mewnbwn: cynhyrchir `#[derive(icode::Decode)] struct __<Route><Fn>Args` cudd.
- Mae `&str` yn cadw'r benthyg, felly mae'r strwythur pecynnu yn cymryd cylchred bywyd; mae `&[u8]` yn cael ei storio fel `Vec<u8>` a'i benthych eto wrth alw.
- Caiff dilyniant o `Option<T>` yn y gaeaf `#[icode(default)]` yn awtomatig, fel y gall cleientiaid hen ei hepgor.

Caiff pob llwybr hefyd gynhyrchu `Service` sy'n weithredu `RpcHandler` a chreadur `service()` ar gyfer `Router::put`.

## Cyrraeddadwyedd mathau

Mae'r sganner yn dilyn `mod`, `use` a `pub use` drwy fewnbwn, gwerthoedd dychwelyd, elfennau ffrydio a gwallau busnes, gan gwrando ar ddirnabyddion llwybr y gweithgoer presennol, ac yn cynhyrchu dim ond mathau sy'n wir gyrraeddadwy.

- Mae strwythurau ac enwgraffau generig yn cael eu monostateiddio yn ôl eu paramedrau penodol.
- Caiff aliasau `type` eu hagor yn awtomatig; ni chaiff aliasau a nodir gan `--bigint-type` ffeiliau eu cynhyrchu, ond defnyddir codio a dadgodio BigInt yn uniongyrchol.
- Caiff `#[icode(skip)]`, `#[icode(default)]` a'r gwerth llythrennol `#[icode(default = ...)]` ar feiddiau eu cyd-syncio â'r schema; dim ond `Default::default()` y gellir ei ail-gynhyrchu'n statig y mae `#[icode(default)]` noeth yn ei ddeillio ohono.
- Caiff `#[icode(...)]` ar lefel cynhwysydd a lefel feid eu dehongli'n manwl; mae unrhyw briodwedd anhysbys neu `default = ...` yn achosi gwall.
- Os yw `Default` wedi'i ysgrifennu â llaw, os yw enwgraff yn absennol neu'n cynnwys sawl `#[default]`, os oes meid `Result`, os nad yw'r gwerth rhagosodedig yn werth llythrennol, os oes meid heb nodi `default` ar ôl meid rhagosodedig, neu os yw math cyrraeddadwy yn methu ag arddangos `Encode` neu `Decode`, mae'r cynhyrchu yn methu ac yn rhoi'r ffeil a'r llinell ffynhonnell.

## Cynnyrch blaen

Mae cynnyrch y blaen yn cyfateb i `icode.js`:

- Tynnir mynegiadau cymhleth sy'n ailadrodd i `_e.js` a `_d.js`, wedi'u nodi â `/*#__PURE__*/`; mae mathau o'r un gofod enw sydd â'r un ffurff llinell yn ail-allforio'r dadgodwr cyntaf yn uniongyrchol.
- Caiff pob math enwog ei gynhyrchu fel `<Name>E.js` a `<Name>D.js>`.
- Caiff mynegai feiddiau strwythur eu hollforio fel `export const Name = { field: 0 }`; caiff rhifau fersiynau enwgraff eu hollforio hefyd.
- Caiff pob llwybr gynhyrchu `<route>.js`, sy'n mewnforio `req` a `stream` o `--runtime` ac yn ymwneud â rhif y ffwythiant, codwr y mewnbwn, dadgodwr y canlyniad a dadgodwr y gwall.
- Mae datganiadau `ty.d.ts` yn datgan tuple enwog strwythur, cysonion mynediad darllen-unig, uno enwgraff a fersiynau â llwyth.
- Caiff sylwadau `///` eu trosglwyddo i JS a `.d.ts`, gan eu trafod i JSDoc.

## Cyfyngiadau

- `HashMap` a `HashSet` nid oes ganddynt amgodi/adgodi icode; defnyddiwch `BTreeMap` a `BTreeSet` yn lle hynny.
- Bydd mathau ailadroddus yn cael eu gwrthod, gan nad yw amgodi/adgodi JS a gynhyrchir yn gallu fynegi cylchoedd.
- Caiff paramedr mewnbwn `&[u8]` mewn strwythurau pecynnus ei adgodi fel `Vec<u8>`, ac yna ei fenthyg wrth alw, gan nad oes gan icode adgodydd ar gyfer darnau bytedau a elwir.
- Dim ond `str` y mae `Cow` yn ei gefnogi; dim ond `'_` y mae bywydau eglur yn eu caniatáu, a bydd `'static` a bywydau enwyddol yn cael eu gwrthod; nid yw paramedrau mewnbwn a elwir yn newidiol yn cael eu cefnogi.
- Ni all `cfg` na `cfg_attr` reoli eitemau API, meysydd strwythurau na fariantau enwadau; ni all y cynhyrchwr werthuso nodwedd darged ar y llinell orchymyn, ac fe fydd yn rhoi gwall gyda lleoliad y ffynhonnell.
