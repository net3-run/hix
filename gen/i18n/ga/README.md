[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Sínis Shimplithe](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Uirlis scanaidh gan aon maicreacht agus gineadh cód do phacáiste teicneolaíochta API hio.

Léann sé foinse Rust i ndiordú a leolaítear de réir choinbhinsiún, déanann sé anailís ar na cineálacha foirmle líne uile atá inrochtana ó fheidhmeanna asioncronacha poiblí, agus aschuireann sé dáileoir Rust seasmhach agus modúl bréacchódaithe/díbréacchódaithe don bhrabhsálaí a chomhchuibhíonn le icode Rust ar leibhéal an bháite.

## Suiteáil

```sh
cargo install --path gen
```

## Úsáid

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paraiméadair:

- `<api_dir>`: an diordú ina bhfuil `mod.rs` nó `lib.rs`; freagraíonn gach fo-mhodúl poibíl faoina chomh iolrú do ghrúpa rúitín.
- `--rs`: diorduithe aschuir do `func.rs`, `mod.rs` agus dáileoirí rúitín.
- `--js`: diordú aschuir do mhodúil bréacchódaithe/díbréacchódaithe, tairisí agus ráiteais `.d.ts`.
- `--runtime`: bealach allais don rúnchomhthimpeallacht tosaigh; is é `./_.js` an réamhshocrú.
- `--icode-pkg`: ainm an phacáiste nó bealach foinse don rúnchomhthimpeallacht icode tosaigh; is é `@i18n.site/icode` an réamhshocrú.
- `--bigint-type`: ainmchláir chineáil a gcaithfear a mhapáil go bréacchódú/díbréacchódú BigInt `u64n` nó `i64n`; is féidir iad a chur isteach arís nó iad a scaradh le camóga.

## Coinbhinsiún scanaidh

Is fo-mhodúil phoiblí faoi `api_dir` iad rúitíní; is é gach `async fn` poibíl sa mhodúl comhéadan amháin, agus is é ord na bparaiméadar ord na foirmle líne. Áirítear fo-mhodúil poiblí nestaithe faoi rúitín leis an ngrúpa rúitín céanna.

Ní théann paraiméadair an fhráma isteach sa shíniú tosaigh:

- `&Ctx`.
- `SetCookie` agus `SetHeader`; má tharlaíonn aon cheann díobh, comharthaítear an comhéadan mar sheiceáil ceannadlacha an fhreagartha.
- `Ext<T>`; bain é as comhthéacs an iarratais agus seol é mar `Ext(Rc<T>)`.
- `StreamTx<T>`; comharthaíonn sé an comhéadan mar ghlaodh sruthaithe ón bhfreastalaí, cineál earraí `T`.

Is iontrálacha gnó isteach iad na paraiméadair eile uile. Má thugann feidhm `hio_api_core::Result<T>` nó `hio_api_core::Result<T, E>` ar ais, tugann feidhm sruthaithe `hio_api_core::Result<()>` nó `hio_api_core::Result<(), E>` ar ais. Caithfear an dá pharaiméadar cineáil a shonrú i `Result<T, E>` ag leibhéal na foirmle líne agus iad a léiriú mar `core::result::Result`.

Caithfear bealaí táirgí ginte a bheith in ASCII. Tar éis bealaí a fhilliú de réir mhaicre/mhicre ASCII, déantar comparáid leo féin agus le comhaid ionsuite chun dúblacht a sheachaint; stopfar sula scríobhtar aon chomhad má bhíonn bealach nach ASCII é nó má tharlaíonn coinbhleacht.

## Uimhriú seasmhach feidhmeanna

Sula ngintear, léitear an eilímint `Func` ón uair dheireanach. Coinnítear uimhreacha na bealaí atá ann cheana, coinnítear bealaí scriosta mar chúiteamh `// Variant = Id,`, agus tosóidh bealaí nua ag an uimhir is mó stairiúil. Ní athshocrófar uimhreacha ar fheidhmeanna eile; beidh cleianta seanleagain comhoiriúnach fós le linn uasghráduithe céimnithe. Ní thagann uimhreacha ach ó `func.rs` sa diordú aschuir: mura bhfuil sé ann ach go bhfuil comhaid ginte eile ann fós, nó mura féidir leathrú nó parsáil a dhéanamh, teipfidh an gineadh díreach seachas uimhriú arís; ní dhéantar uimhriú arís go soiléir ach trí an diordú aschuir iomlán a scriosadh.

## Pacáistiú iontrálacha isteach

Déantar gach iontráil gnó isteach a dhíbréacchódú in áit amháin:

- Mura bhfuil aon iontráil gnó isteach ann: tá lucht an iarratais folamh.
- Má struchtúr é an t-aon iontráil gnó isteach: déantar an struchtúr sin a dhíbréacchódú go díreach.
- Má scála, coimeádán, teaghlach nó eilímint é an t-aon iontráil gnó isteach, nó má tá níos mó ná iontráil amháin ann: gintear `#[derive(icode::Decode)] struct __<Route><Fn>Args` i bhfolach.
- Coinnítear `&str` mar iasacht, mar sin baineann saolré leis an struchtúr pacáistithe; stóráiltear `&[u8]` mar `Vec<u8>` agus iasachtáiltear arís ag an nglaoch.
- Cuirtear `#[icode(default)]` go huathoibríoch le `Option<T>` a leanann go comhleanúnach ag an deireadh; is féidir le cleianta seanleagan iad a fágáil ar lár.

Gintear `Service` a chomhlíonann `RpcHandler` agus tógálaí `service()` le haghaidh `Router::put` do gach rúitín freisin.

## Inrochtaineacht cineálacha

Leanann an scánóir `mod`, `use` agus `pub use` trí iontrálacha isteach, luachanna ar ais, earraí sruthaithe agus earráidí gnó, agus clúdaíonn sé spleáchais bhealaigh an spáis oibre ina bhfuil siad; ní ghintear ach na cineálacha atá inrochtana i ndáiríre.

- Stéisealaítear struchtúir agus eilímintí ghinearálaithe de réir a bhfíor-pharaiméadar cineáil.
- Sáraítear ainmchláir chineáil `type` go huathoibríoch; ní ghintear comhad ar bith do na hainmchláir a shonraítear le `--bigint-type`, agus úsáidtear bréacchódú/díbréacchódú BigInt go díreach.
- Sioncrónaítear `#[icode(skip)]`, `#[icode(default)]` agus an litríneas `#[icode(default = ...)]` ar fheildí chuig an scéim; ní dhéantar `#[icode(default)]` gan aon luach a thiomáint ach ó `Default::default()` is féidir a athchruthú go statach.
- Déantar `#[icode(...)]` ag leibhéal an choimeádáin agus ag leibhéal na feilde a pharsáil go docht; earráid i gcás airí anaithnid nó `default = ...`.
- Má tá `Default` scríofa láimhe, má tá easpa nó níos mó ná aon `#[default]` amháin in eilímint, má tá feild `Result` ann, mura litríneas é an luach réamhshocraithe, má tá feild gan marcáil réamhshocraithe tar éis feilde réamhshocraithe, nó má tá cineál inrochtana nach bhfuil `Encode` nó `Decode` díorthaithe aige, teipfidh an gineadh agus tabharfar an comhad foinse agus an uimhir líne.

## Táirgí tosaigh

Táirgí tosaigh atá comhoiriúnach le `icode.js`:

- Asctarraítear slonnanna iolracha atá ag dul in iúl arís go `_e.js` agus `_d.js`, agus marcófar iad le `/*#__PURE__*/`; asctarraítear an chéad bhréacchódóir ar ais go díreach do chineálacha sa spás ainmneach céanna a bhfuil an fhoirmle líne chéanna acu.
- Gintear `<Name>E.js` agus `<Name>D.js` do gach cineál ainmnithe.
- Asctarraítear suimiúirí feilde struchtúir mar `export const Name = { field: 0 }`; asctarraítear uimhreacha bealaí eilíminte ar an mbealach céanna.
- Gintear `<route>.js` do gach rúitín; allasóidh sé `req` agus `stream` ó `--runtime` agus nascóidh sé uimhir na feidhme, bréacchódóir na n-iontrálacha isteach, díbréacchódóir na dtorthaí agus díbréacchódóir na n-earráidí.
- Sonraíonn `ty.d.ts` teaghlach ainmnithe struchtúir, tairisí innéacsanna léite-fhíor, aontú eilíminte agus bealaí le lucht.
- Iompraíonn tráchtanna `///` tríd go JS agus go `.d.ts`, agus déantar iad a thiontú go JSDoc.

## Srianuithe

- Níl aon chódoir ná díchódóir icode ag `HashMap` ná `HashSet`; bain úsáid as `BTreeMap` agus `BTreeSet` ina ionad.
- Díoltar do chineálacha athchúrsacha, toisc nach féidir leis an gcoideáil agus an díchodú JS a ghintear cearcail a léiriú.
- Dhíchódtar argóint ionchuir `&[u8]` mar `Vec<u8>` laistigh den struchtúr pacáistithe, agus déantar í a iasacht arís ag am an glaoigh, toisc nach bhfuil aon dhíchódóir icode ann do shliotáin bhaitheanna iasachta.
- Ní thacaíonn `Cow` ach le `str`; ní cheadaítear ach `'_` mar shaolré shoiléir, agus díoltar `'static` agus saolréanna ainmnithe; ní thacaítear le hargóintí ionchuir iasachta inathraithe.
- Ní féidir le `cfg` ná `cfg_attr` eilimintí API, réimsí struchtúir ná leaganacha enum a cheangal thar choinníoll; ní féidir leis an gineadóir an gné sabaite a mheas ag an gclár-líne, agus eisiúfar earráid in éineacht leis an suíomh sa chód foinse.
