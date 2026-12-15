[![ceadúnas](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Béarla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplíofa Síneach](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Uirlis scanaidh agus gineadh cód gan mhacraí do shuíomh API hio.

Léann sé cód foinse Rust ó shárthimpeallacht chomhchoiteann, réitíonn gach cineál foirmte sreinge atá inrochtana ó fheidhmeanna asioncronacha poiblí, agus aschuireann sé díriúir Rust seasmhach in éineacht le modúil brabhsálaí ionchódaithe/asmhúnlaithe atá comhoiriúnach ó thaobh baithe de le icode Rust.

## Suiteáil

```sh
cargo install --path gen
```

## Úsáid

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paraiméadair:

- `<api_dir>`: An tsárthimpeallacht ina bhfuil `mod.rs` nó `lib.rs`; mapálann gach fo-mhodúl poiblí faoi aice do ghrúpa bealaigh.
- `--rs`: Sárthimpeallacht aschuir do `func.rs`, `mod.rs`, agus comhaid díriúcháin gach bealaigh.
- `--js`: Sárthimpeallacht aschuir do mhodúil ionchódaithe/asmhúnlaithe, tairisigh, agus ráiteais `.d.ts`.
- `--runtime`: Bealach allmhairiúcháin don rith-ama tosaigh, réamhshocraithe `./_.js`.
- `--icode-pkg`: Ainm pacáiste nó bealach foinse don rith-ama icode tosaigh, réamhshocraithe `@i18n.site/icode`.
- `--bigint-type`: Ailiasanna cineáil le mapáil chuig ionchódú/asmhúnlú BigInt `u64n` nó `i64n`; féadtar iad a sheoladh go minic nó scartha le camóga.

## Gnáthchleachtais Scanaidh

Is fo-mhodúil phoiblí faoi `api_dir` iad bealaigh; is comhéadan gach `async fn` poiblí laistigh de mhodúl, agus sainíonn ord na bparaiméadair ord na foirmte sreinge. Fanann modúil phoiblí nestaithe faoi bhealach laistigh den ghrúpa bealaigh sin.

Eisítear paraiméadair an chinnéalaigh ó chomharthaí an tosaigh:

- `&Ctx`.
- `SetCookie` agus `SetHeader`—má thagann aon cheann acu chun solais, marcáiltear an comhéadan mar cheann a scríobhann ceannteidil an fhreagartha.
- `Ext<T>`—baintear é as comhthéacs an iarratais agus seoltar isteach é mar `Ext(Rc<T>)`.
- `StreamTx<T>`—margóidh sé an comhéadan mar ghlao sruthaithe ar thaobh an fhreastalaí; is `T` an cineál iontrála.

Is paraiméadair ionchuir ghnó iad gach paraiméadar eile. Tugann an fheidhm `hio_api_core::Result<T>` nó `hio_api_core::Result<T, E>` ar ais; tugann feidhmeanna sruthaithe `hio_api_core::Result<()>` nó `hio_api_core::Result<(), E>` ar ais. Ní mór do pharaiméadair ionchuir `Result<T, E>` ar leibhéal an tsreinge nó d'élémintí srutha an dá pharaiméadar cineáil a shonrú go soiléir, agus léirítear iad mar `core::result::Result`.

Bealaí na dtáirgí a ghintear caithfear a bheith in ASCII. Tar éis clapadh cás ASCII, seiceáiltear na bealaí chun dúblach a aimsiú i gcomparáid le comhaid ionsuite agus lena chéile; má bhíonn bealaí neamh-ASCII nó coinbhleachtaí ann, cuirtear an próiseas ar fionraí sula scríobhtar aon chomhad.

## Uimhriú cobhsaí feidhmeanna

Sula ndéantar giniúint, léitear an `Func` enum roimhe seo. Coinníonn na claochail atá ann cheana a n-uimhreacha; coinnítear claochail scriosta mar thráchtanna `// Variant = Id,`; leanann claochail nua tar éis an uimhreach stairiúil is airde. Ní athsheoltar uimhreacha riamh chuig feidhmeanna eile, mar sin fanann sean-chliaintí comhoiriúnach le linn uasghráduithe canary. Ní thagann uimhreacha ach ó `func.rs` sa fhichín aschuir: má tá sé in easnamh agus má tá comhaid eile a ghintear fós ann, do-inochta, nó do-pháirseáilte, teipeann ar an nginiúint go hiomlán in ionad uimhreacha a athshocrú; is é an bealach soiléir chun uimhreacha a athshocrú an fhichín aschuir iomlán a scriosadh.

## Imscaradh paraiméadair ionchuir

Dechódáiltear paraiméadair ionchuir gnó go hionann ag pointe amháin:

- Gan pharaiméadair ionchuir gnó: tá lucht an iarratais folamh.
- Is struchtúr é an t-aon ionchur gnó: déantar an struchtúr a dhíchódú go díreach.
- Is scálár, coimeádán, nóipéad, nó enum é an t-aon ionchur gnó, nó tá roinnt ionchur ann: gintear `#[derive(icode::Decode)] struct __<Route><Fn>Args` i bhfolach.
- Coinnítear iasachtaí `&str`, mar sin iompraíonn an struchtúr imscartha saolré; stóráiltear `&[u8]` mar `Vec<u8>` agus iasachtar é arís ag am an ghlaonna.
- Faigheann réimsí `Option<T>` a leanann a chéile ag an deireadh `#[icode(default)]` go huathoibríoch, ionas gur féidir le sean-chliaintí iad a fhágáil as.

Gintear `Service` freisin do gach bealach, lena gcomhlíontar `RpcHandler`, agus tógálaí `service()` le húsáid le `Router::put`.

## Inrochtaineacht cineálacha

Leanann an scanóir `mod`, `use`, agus `pub use` trí pharaiméadair ionchuir, luachanna ar ais, iontrálacha sruthaithe, agus earráidí gnó, agus clúdaíonn sé spleáchais bealaí laistigh den spás oibre; ní ghintear ach cineálacha atá inrochtaine go fírinneach.

- Monamorfófar struchtúir agus enumanna ginearálta bunaithe ar a gcuid argóintí cineáil choncréadacha.
- Leathnaítear ailt `type` go huathoibríoch; ní ghintear comhaid as ailt a shonraítear trí `--bigint-type`, agus úsáidtear códec BigInt go díreach.
- Sinkítear `#[icode(skip)]`, `#[icode(default)]`, agus `#[icode(default = ...)]` litríneach ar leibhéal réimse isteach sa scéim; ní dhéantar `#[icode(default)]` simplí a tháirgeadh ach ó `Default::default()` is féidir a athchruthú go statach.
- Déantar `#[icode(...)]` ar leibhéal coimeádáin agus ar leibhéal réimse a pharáid go docht; cruthaíonn tréithe anaithnide agus `default = ...` earráidí i gcónaí.
- Teipeann ar an nginiúint, ag tabhairt faoi deara an chomhad foinsí agus uimhir na líne, nuair a bhíonn tionscnamh `Default` scríofa le lámh, nuair nach bhfuil `#[default]` ag enum nó nuair a bhíonn roinnt acu aige, nuair a bhíonn réimse `Result` ann, nuair nach literal é an luach réamhshocraithe, nuair a leanann réimse gan réamhshocrú follasach réimse a bhíonn réamhshocraithe, nó nuair nach bhfuil díorthuithe `Encode`/`Decode` ag cineal inrochtana.

## Comhaid tosaigh

Leagann comhaid tosaigh síos `icode.js`:

- Asctarófar slonnanna compordacha atá á n-athdhéanamh go `_e.js` agus `_d.js`, agus marcófar iad le `/*#__PURE__*/`; asctarófar an chéad chódaitheoir go díreach do chineálacha a bhfuil foirmeacha comhionanna acu ar an líne sa spás ainmneach céanna.
- Gineann gach cineal ainmnithe `<Name>E.js` agus `<Name>D.js`.
- Asctarófar innéacsanna réimsí struchtúir mar `export const Name = { field: 0 }`; asctarófar uimhreacha bheirteanna enum ar an gcaoi chéanna.
- Gineann gach bealach `<route>.js`, ag allmhairiú `req` agus `stream` ó `--runtime`, agus ag ceangal uimhir an fheidhme, an chódaitheora ionchuir, an déchódaithe toraidh, agus an déchódaithe earráide.
- Dearbhann `ty.d.ts` teaghlacha ainmnithe struchtúir, tairisigh innéacs léite-amháin, aontuithe enum, agus beirteanna a iompraíonn lucht.
- Seoltar tráchtanna doiciméadaithe `///` trí JS agus `.d.ts`, agus iompraítear iad mar JSDoc.

## Teorainneacha

- Níl códaitheoir icode ag `HashMap` ná `HashSet`; bain úsáid as `BTreeMap` agus `BTreeSet` ina n-áit.
- Diúltófar do chineálacha athchúrsacha mar nach féidir leis an gcódaitheoir JS a ghintear ciorcail a léiriú.
- Déantar ionchuir `&[u8]` a dhíchódú mar `Vec<u8>` sa struchtúr mbréige agus iad a athbhaint ag am an ghlaonna, mar nach bhfuil déchódaitheoir icode ann do shliotáin bhiteanna iasachta.
- Ní thacaíonn `Cow` ach le `str`; ní cheadaíonn saolréanna follasacha ach `'_`, agus diúltófar do `'static` agus do shaolréanna ainmnithe; ní thacaítear le hionchuir iasachta inathraitheacha.
- Ní féidir `cfg` ná `cfg_attr` a úsáid chun míreanna API, réimsí struchtúir, nó beirteanna enum a gheata; ní féidir leis an ngineadóir an ghné spriocdhírithe a mheas ar an líne chomhmand, agus tuairiscíonn sé earráid le suíomh an fhoinsithe.
