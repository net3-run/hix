[![leasannas](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Beurla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Sìonais Shimplichte](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Uirlis scanadh agus gineadh còd gun mhacrao airson stac API hio.

Leughann e còd tùsail Rust à pasgan àbhaisteach, fuasglaidh e gach seòrsa cruth-wire a gheibhear bho ghnìomhan async poblach, agus cuiridh e a-mach dìreachair Rust seasmhach còmhla ri modalan encode/decode brabhsair a tha co-chòrdail gu bait le icode Rust.

## Stàladh

```sh
cargo install --path gen
```

## Cleachdadh

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paraiméadran:

- `<api_dir>`: Am pasgan a tha a' gabhail a-steach `mod.rs` no `lib.rs`; tha gach fo-mhodhal poblach fon phasgan sin air a mhapadh gu buidheann slighe.
- `--rs`: Am pasgan a-mach airson `func.rs`, `mod.rs`, agus faidhlichean dìreachair gach slighe.
- `--js`: Am pasgan a-mach airson modalan encode/decode, seasmhachan, agus dearbhaidhean `.d.ts`.
- `--runtime`: Slighe-iùil airson an runtime aghaidh-lìn, `./_.js` mar àbhaist.
- `--icode-pkg`: Ainm pacaid no slighe tùsail airson runtime icode aghaidh-lìn, `@i18n.site/icode` mar àbhaist.
- `--bigint-type`: Ailiasan seòrsa airson `u64n` no `i64n` a mhapadh gu encode/decode BigInt; faodar an cur a-steach iomadh turas no le coma eatarra.

## Àbhaisteachdan scanadh

Tha slighean nan fo-mhodalan poblach fon `api_dir`; tha gach `async fn` poblach taobh a-staigh modhail na eadar-aghaidh, agus tha òrdugh nam paraméadran a' mìneachadh òrdugh a' chruth-wire. Ma bhios modalan poblach nestail taobh a-staigh slighe, fuirichidh iad sa bhuidheann slighe sin.

Tha paraméadran a' fhrèam air an cur às àireamh bho shoidhnichean aghaidh-lìn:

- `&Ctx`.
- `SetCookie` agus `SetHeader`—ma nochdas gin dhiubh, comharraichidh an t-eadar-aghaidh gu bheil i a' sgrìobhadh ceannasan freagairt.
- `Ext<T>`—thèid a tharraing às an t-suidheachadh iarrtais agus a chur a-steach mar `Ext(Rc<T>)`.
- `StreamTx<T>`—comharraichidh e gu bheil an t-eadar-aghaidh na ghairm sruthaidh air taobh an fhrithealaiche; is e `T` an seòrsa inntrigidh.

Tha a h-uile paraméar eile na pharaméar ionchuir gnothachais. Thilleas an gnìomh `hio_api_core::Result<T>` no `hio_api_core::Result<T, E>`; thilleas gnìomhan sruthaidh `hio_api_core::Result<()>` no `hio_api_core::Result<(), E>`. Feumaidh paraméadran ionchuir `Result<T, E>` aig ìre-wire no eileamaidean srutha an dà pharaméar seòrsa a shònrachadh gu soilleir, agus thèid an taisbeanadh mar `core::result::Result`.

Feumaidh slighean nan artaifigeadan a chaidh a ghineadh a bhith ann an ASCII. Às dèidh cùis ASCII a chur gu aon chùis, thèid na slighean a sgrùdadh airson dùblachaidhean an aghaidh nam faidhlichean togte agus an aghaidh a chèile; ma tha slighean nach eil ann an ASCII no ma thèid còmhstri a lorg, thèid an obair a chur dheth mus tèid faidhle sam bith a sgrìobhadh.

## Àireamhachadh seasmhach gnìomhan

Mus tèid gineadh, thèid an `Func` enum a bh’ ann roimhe a leughadh. Cumaidh na caochladairean a th’ ann an àireamhan nan àite; cumaidh caochladairean a chaidh a sguabadh às mar bheachdan `// Variant = Id,`; agus leanaidh caochladairean ùra às dèidh an àireimh eachdraidheil as àirde. Cha tèid àireamhan a thoirt seachad air gnìomhan eile a-riamh, agus mar sin cumaidh seann luchd-ceannach co-chòrdail rè ùrachaidhean canary. Thig na h-àireamhan dìreach bho `func.rs` san raon-toraidh: mura h-eil e ann ach gu bheil faidhlichean eile a chaidh a ghineadh fhathast an làthair, do-leughaidh no do-pharsaidh, thèid an gineadh a chur dheth sa bhad seach àireamhan a-rithist; ’s e sguabadh às an raon-toraidh gu lèir an dòigh shoilleir air ath-àireamhachadh.

## Dìon pharamadairean ion-chuir

Thèid paramadairean ion-chuir gnìomhachais a dhì-chòdachadh ann an dòigh aon-ghnèitheach aig aon phuing:

- Mura h-eil paramadairean ion-chuir gnìomhachais ann, tha pìos-luchdaidh an iarrtais falamh.
- ’S e struct a-mhàin a th’ anns an aon ion-chur gnìomhachais: thèid an struct a dhì-chòdachadh gu dìreach.
- Ma tha an aon ion-chur gnìomhachais na scalar, coimeas, tuple no enum, no ma tha iomadh ion-chur ann, thèid struct falaichte `#[derive(icode::Decode)] struct __<Route><Fn>Args` a ghineadh.
- Thèid `&str` borrows a chumail, agus mar sin bheir an struct-dìon beatha-latha leis; thèid `&[u8]` a stòradh mar `Vec<u8>` agus a bhorrowadh a-rithist aig àm an ghairm.
- Gheibh raointean `Option<T>` a tha a’ leantainn a chèile aig an deireadh `#[icode(default)]` gu fèin-obrachail, agus mar sin faodaidh seann luchd-ceannach an leigeil seachad.

Gineidh gach slighe cuideachd `Service` a coileanas `RpcHandler` agus togair `service()` airson a chleachdadh le `Router::put`.

## Ruigsinneachd seòrsaichean

Tha an sganaiche a’ leantainn `mod`, `use`, agus `pub use` tro pharamadairean ion-chuir, luachan tilleadh, earrannan srutha agus mearachdan gnìomhachais, a’ còmhdach eisimeileachdan slighe taobh a-staigh an obair-chrios, agus cha ghineadh e ach na seòrsaichean a tha dha-rìribh ruigsinneach.

- Thèid structan agus enums coitcheann a mhonomorfachadh stèidhichte air na h-argamaidean seòrsa choncreateach aca.
- Thèid seòrsaichean-ainm `type` a leudachadh gu fèin-obrachail; cha ghineadh faidhlichean bho ainmean-seòrsa a chaidh ainmeachadh tro `--bigint-type`, agus cleachdaidh iad codec BigInt gu dìreach.
- Thèid `#[icode(skip)]`, `#[icode(default)]` agus an litreachas `#[icode(default = ...)]` aig ìre raoin a cho-chothromachadh dhan sgeama; cha tèid `#[icode(default)]` lom a thionndadh ach bho `Default::default()` a ghabhas ath-riochdachadh gu statach.
- Thèid `#[icode(...)]` aig ìre coimeas agus aig ìre raoin a pharsadh gu teann; brosnachaidh comharran neo-aithnichte agus `default = ...` mearachdan an-còmhnaidh.
- Tha gineadh a' fàilligeadh le àireamh an fhaidhle tùsaile is na loidhne nuair a tha `Default` impl air a sgrìobhadh le làimh, nuair nach eil `#[default]` aig enum no nuair a tha iomadh fear aige, nuair a tha raon `Result` an làthair, nuair nach eil an luach àbhaisteach na litireachd, nuair a thig raon gun àbhaist shoilleir às dèidh raon le àbhaist, no nuair nach eil derives aig `Encode`/`Decode` aig seòrsa ruigsinneach.

## Toraidhean fàire-roimhe

Tha toraidhean fàire-roimhe a' gabhail an fhoirm de `icode.js`:

- Tha abairtean cho-dhèanta a tha air an ath-aithris air an tarraing a-mach gu `_e.js` agus `_d.js`, comharrachadh le `/*#__PURE__*/`; tha seòrsaichean le foirmean uèir co-ionann taobh a-staigh an aon àrainn-ainm a' re-eagrachadh a' chiad chòdair gu dìreach.
- Gineadh gach seòrsa ainmichte `<Name>E.js` agus `<Name>D.js`.
- Tha àireamhan-innse raointean struct air an às-mhalairt mar `export const Name = { field: 0 }`; thèid àireamhan roghainnean enum air an às-mhalairt san aon dòigh.
- Gineadh gach slighe `<route>.js`, a' toirt a-steach `req` agus `stream` bho `--runtime`, agus a' ceangal àireamh a' ghnìomha, an còdair a-steach, an dì-chòdair toraidh, agus an dì-chòdair mhearachd.
- Tha `ty.d.ts` a' dearbhadh tuples ainmichte struct, cunbhalain àireamh-innse leughaidh-mhàin, aonaidhean enum, agus roghainnean a ghiùlain luchdas.
- Tha beachdan-taice `///` air an giùlan troimhe gu JS agus `.d.ts`, air an tionndadh gu JSDoc.

## Crìochan

- Chan eil còdair icode aig `HashMap` is `HashSet`; cleachd `BTreeMap` is `BTreeSet` an àite sin.
- Thathar a' dhiùltadh seòrsaichean ath-chùrsach oir chan urrainn don chòdair JS a gheibhear a gineadh cearcallan a chur an cèill.
- Tha a-steach `&[u8]` air an dì-chòdachadh mar `Vec<u8>` ann am struct còmhdaiche agus air am preast a-rithist aig àm gairm, oir chan eil dì-chòdair aig icode airson sleamhnaichean bait preastaichte.
- Tha `Cow` a' toirt taic do `str` a-mhàin; chan eil beathaichean soilleir a' ceadachadh ach `'_`, fhad's a thèid `'static` is beathaichean ainmichte a dhìon; chan eil a-steach preast le eadar-atharrachadh air an toirt taic.
- Chan urrainnear `cfg` is `cfg_attr` a chleachdadh gus nithean API, raointean struct, no roghainnean enum a gheàrradh; chan urrainn don ghineadair an gnìomhachd targaid a mheasadh air an loidhne-àithne agus nì e tuairmse mearachd còmhla ri suidheachadh an t-sòrsa-còd.
