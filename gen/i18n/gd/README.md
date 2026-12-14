[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Beurla](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Sìneach Shìmplidh](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Inneal sganaileachd gun mheadar agus gineadh còd airson stac teicneòlas API hio.

Lèsas e tùs-còd Rust ann an fo-sgriobhan cailearsamh, parsas e gach seòrsa fòrmat-loidhne ruigsinneach bho gach gnìomh neo-sho-chomharrach poblach, agus sgaoileas e sgaoilearan Rust seasmhach is mòidean còdadh/dhi-chòdadh brabhsair co-ionann ri icode Rust aig ìre bhiot.

## Stàladh

```sh
cargo install --path gen
```

## Cleachdadh

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Paramaidean:

- `<api_dir>`: fo-sgriobh a gheibh `mod.rs` no `lib.rs` ann, gach fo-mhòid phoblach fo sin a' freagairt ri buidheann slighe.
- `--rs`: toradh `func.rs`, `mod.rs` is fo-sgriobhan gach sgaoilear slighe.
- `--js`: mòidean còdadh/dhi-chòdadh, cunbhalachdan is fo-sgriobh dearbhadh `.d.ts`.
- `--runtime`: slighe thar-àirits ro-innle, co-dhiù `./_.js`.
- `--icode-pkg`: ainm pacaid ro-innle icode no slighe tùs, co-dhiù `@i18n.site/icode`.
- `--bigint-type`: aliasan seòrsa a dh'fheumas mapadh gu `u64n` no `i64n` còdadh/dhi-chòdadh BigInt, faodar a mhaidheadh a-rithist no air an sgaradh le comas.

## Cailearsamh Sganaileachd

Slighean iad na fo-mhòidean poblach fo `api_dir`; gach `async fn` poblach taobh a-staigh mòid na h-eadar-aghaidh, agus òrdugh nam paramaidean na h-òrdugh fòrmat-loidhne. Tha fo-mhòidean poblach ann an slighe fhathast an buidheann slighe sin.

Chan eil paramaidean frèam a' dol dhan ainm-ro-innle:

- `&Ctx`.
- `SetCookie` is `SetHeader`; ma nochdas aon dhiubh, thig an t-eadar-aghaidh air a chomharrachadh mar sgrìobhadh cinn-freagairt.
- `Ext<T>`, air a thoirt às cunntas-faighne, an uair sin air a ghluasad mar `Ext(Rc<T>)`.
- `StreamTx<T>`, a' comharrachadh an t-eadar-aghaidh mar ghairm sruthaidh taobh-frithealaich, seòrsa an nì `T`.

Tha na paramaidean eile uile nam paramaidean-innse gnìomhaireachd. Thilleas gnìomh `hio_api_core::Result<T>` no `hio_api_core::Result<T, E>`; thilleas gnìomhan sruthaidh `hio_api_core::Result<()>` no `hio_api_core::Result<(), E>`. Feumaidh paramaid-innse no nì sruthaidh `Result<T, E>` aig ìre-loidhne an dà pharamaid sheòrsa a mhìneachadh, agus air a render mar `core::result::Result`.

Feumaidh slighean toraidh a bhith ASCII. Tha slighean air an lughdachadh ann an ASCII, an uair sin air an sgrùdadh an aghaidh faidhlichean togte is a chèile airson dùblachadh; bidh slighean neo-ASCII no co-phàirtean a' cur casg air ro dh'fhaighinn a sgrìobhadh.

## Àireamhachd Gnìomhan Seasmhach

Ro gheineadh, lèasas e an enum `Func` mu dheireadh. Gheibh h-atharrachaidhean a tha ann a-nis an àireamh aca; gheibh atharrachaidhean air an toirt air falach a dhret mar chomharrachadh `// Variant = Id,`; bidh atharrachaidhean ùra a' leanntas às deidh an àireamh as motha eachdraidheil. Chan eil àireamhan air an ath-mhapadh do ghnìomhan eile; rè ùrachaidhean gràdh, tha eòil nas sine fhathast co-chòrdail. Tha àireamhan a' tighinn a-mhàin bho `func.rs` anns an fho-sgriobh toraidh: ma tha e a dhìth ach faidhlichean ginead eile ann fhathast, neo neo-leasadh no neo-pharsoleadh, fhailligidh gineadh gun a bhith a' h-àireamhachadh a-rithist; tha an fho-sgriobh toraidh gu lèir a thoirt air falach na h-àireamhachadh soilleir.

## Cuibhreachd Paramaidean-Innse

Tha paramaidean-innse gnìomhaireachd air an dhi-chòdadh aig aon àite:

- Gun pharamaidean-innse gnìomhaireachd: tha aodach fhaighne falamh.
- Aon pharamaid-innse gnìomhaireachd a tha struct: dhi-chòdaich an struct sin gu dìreach.
- Ma tha aon pharamaid-innse gnìomhaireachd na scalar, cùlaidh, tuba no enum, no ma tha iomadh paramaid ann: gin `#[derive(icode::Decode)] struct __<Route><Fn>Args` falaichte.
- Glasaidh `&str` an t-usaid, mar sin tha beatha aig an struct cuibhreachaidh; `&[u8]` air a stòradh mar `Vec<u8>`, air a chleachdadh a-rithist aig an gairm.
- Cuiridh `Option<T>` leantainneach aig an deireadh `#[icode(default)]` gu fèin-ghnìomhach ri; faodaidh eòil nas sine leigeil thairis.

Ginidh gach slighe cuideachd `Service` a chuireas `RpcHandler` an gnìomh agus cruthaichear `service()` airson `Router::put`.

## Ruigsinneachd Seòrsa

Leanas an sganailear paramaidean-innse, luachan tilleadh, nìichean sruthaidh is mearachdan gnìomhaireachd, a' lorg `mod`, `use` is `pub use`, a' fàs slighean eisgeachd anns an obair-raon, a' gin seòrsan gu fìor ruigsinneach a-mhàin.

- Tha structan is enuman coitcheann air an aon-mhorphachadh a rèir pharamaid sheòrsa sònraichte.
- Leudaidh aliasan `type` gu fèin-ghnìomhach; chan eil aliasan sònraichte le `--bigint-type` a' gin faidhlichean, cleachd còdadh/dhi-chòdadh BigInt gu dìreach.
- Cumaidh `#[icode(skip)]`, `#[icode(default)]` is literal `#[icode(default = ...)]` aig ìre-rùin san sgeama; thèid `#[icode(default)]` bàrr a mhìneachadh a-mhàin bho `Default::default()` a ghabhas a dhèanamh gu staitigeach.
- Thèid `#[icode(...)]` aig ìre-cùlaidh is ìre-rùin a pharsoleadh gu teann; bidh aistearachdan anaionnach is `default = ...` a' cur mearachd an-còmhnaidh.
- Ma tha `Default` sgrìobhte le làmh, enum a dhìth `#[default]` no a' cumail iomadh `#[default]`, rùin `Result`, luach co-dhiù chan eil e litir, rùin co-dhiù le rùinean neo-chomharrachadh a leanas, no seòrsa ruigsinneach a dhìth air `Encode` no `Decode` a ghabhail, fhailligidh gineadh is faighinn a-mach an t-ainm-faidhliche tùsail is àireamh-lìne.

## Toradh Ro-innle

Bidh toradh ro-innle a' mìreach `icode.js`:

- Tha eileamaidean ioma-chàraid ath-cheann air an toirt a-mach gu `_e.js` is `_d.js`, air an comharrachadh le `/*#__PURE__*/`; seòrsan le fòrmat-loidhne co-ionann san aon ainm-àite a' toirt a-mach a-rithist a' chiad chòdaire.
- Ginidh gach seòrsa ainmichte `<Name>E.js` is `<Name>D.js`.
- Thèid ìomhaighear rùin struct air a thoirt a-mach mar `export const Name = { field: 0 }`; thèid àireamhan atharrachaidh enum air an toirt a-mach cuideachd.
- Ginidh gach slighe `<route>.js`, a' tar-àireach `req` is `stream` bho `--runtime`, a' ceangal àireamhan gnìomhan, còdairean-innse, dhi-chòdairean toraidh is dhi-chòdairean mearachd.
- Dearbhas `ty.d.ts` tubatan ainmichte struct, cunbhalachdan ìomhaighear a' leughadh a-mhàin, eagrachaidh enum is atharrachaidhean le aodach.
- Glasaidh comharrachaidhean `///` tro JS is `.d.ts`, air an tionndadh gu JSDoc.

## Crìochan

- Chan eil de-chòdachadh icode aig `HashMap` no `HashSet`; cleachd `BTreeMap` agus `BTreeSet` an àite.
- Thèid seòrsaichean ath-chùrsach a dhiùltadh, oir chan urrainn don de-chòdachadh JS a thèid a ghineadh cearcallan a riochdachadh.
- Ann am structar pacaidh, thèid paramadair a-steach `&[u8]` a de-chòdachadh mar `Vec<u8>`, agus thèid a ghabhail air iasad a-rithist aig àm an ghairm, oir chan eil de-chòdaiche icode ann airson sleamhnanan bhìocan a ghabhail air iasad.
- Chan eil `Cow` a' toirt taic ach do `str`; chan eil beatha shoilleir air a cheadachadh ach `'_`; thèid `'static` agus beathaichean ainmichte a dhiùltadh; chan eil paramadairean a-steach iasaid atharraichte air an toirt taic.
- Chan urrainn do `cfg` no `cfg_attr` eileamaidean API, raointean structair no caisgean eunmheatair a ghlasadh; cha bhi an gineadair comasach air an feature targaid a mheasadh air an loidhne-àithne, agus gheibh e mearachd le suim a' chòd-tùs.
