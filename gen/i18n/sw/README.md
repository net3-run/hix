[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Kiingereza](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Kichina Rahisi](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Zana ya kuskeni na kuzalisha msimbo bila makro kwa safu ya API ya hio.

Haisoma msimbo chanzo wa Rust kutoka kwenye direktori ya kawaida, hutambua aina zote za umbo la waya zinazoweza kufikiwa kutoka kwenye vitendaji vya async vilivyo vya umma, na hutolea msimbo thabiti wa kugawa wa Rust pamoja na moduli za kivinjari za uchanganuzi/udekodishaji zinazolingana kwa baiti na icode ya Rust.

## Ufungaji

```sh
cargo install --path gen
```

## Matumizi

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Vigezo:

- `<api_dir>`: Direktori yenye `mod.rs` au `lib.rs`; kila moduli ndogo ya umma iliyo chini yake hulingana na kundi la njia.
- `--rs`: Direktori ya matoleo ya `func.rs`, `mod.rs`, na faili za kugawa za kila njia.
- `--js`: Direktori ya matoleo ya moduli za uchanganuzi/udekodishaji, vigezo, na maelezo ya `.d.ts`.
- `--runtime`: Njia ya kuingiza runtime ya mbele, chaguo-msingi `./_.js`.
- `--icode-pkg`: Jina la kifurushi au njia ya chanzo ya runtime ya icode ya mbele, chaguo-msingi `@i18n.site/icode`.
- `--bigint-type`: Alias za aina za kuhusisha na `u64n` au `i64n` za uchanganuzi/udekodishaji wa BigInt; zinaweza kutolewa mara kwa mara au kwa kutenganisha kwa koma.

## Kanuni za Uskeni

Njia ni moduli ndogo za umma zilizo chini ya `api_dir`; kila `async fn` ya umma ndani ya moduli ni kiolesura, na mpangilio wa vigezo huamua mpangilio wa umbo la waya. Moduli za umma zilizo vifungu chini ya njia hubaki kwenye kundi hilo la njia.

Vigezo vya fremu havijumuishwi katika saini za mbele:

- `&Ctx`.
- `SetCookie` na `SetHeader`—ikiwa mojawapo ya hizo huonekana, kiolesura huchapishwa kuandika vichwa vya jibu.
- `Ext<T>`—huchotolewa kutoka katika muktadha wa ombi na hupitishwa kama `Ext(Rc<T>)`.
- `StreamTx<T>`—huchapisha kiolesura kuwa wigo wa upitishaji upande wa seva; aina ya kuingia ni `T`.

Vigezo vyote vingine ni vigezo vya pembejeo za biashara. Kazi hurejesha `hio_api_core::Result<T>` au `hio_api_core::Result<T, E>`; kazi za upitishaji hurejesha `hio_api_core::Result<()>` au `hio_api_core::Result<(), E>`. Vigezo vya pembejeo au vipande vya upitishaji vya `Result<T, E>` katika kiwango cha waya lazima vibainishe wazi vigezo vyote viwili vya aina na huchapishwa kama `core::result::Result`.

Njia za vimeengenezwa lazima ziwe za ASCII. Baada ya kubadilisha herufi za njia kuwa herufi ndogo za ASCII, njia hupimwa kwa rudufu dhidi ya faili za ndani na dhidi ya njia nyingine; njia zisizo za ASCII au migongano husitisha kabla ya faili yoyote kuandikwa.

## Uainishaji thabiti wa nambari za vitendaji

Kabla ya utengenezaji, enum ya `Func` ya awali hufunuliwa kusomwa. Varianti zilizopo hushikilia nambari zao; varianti zilizofutwa hushikiliwa kama maoni ya `// Variant = Id,`; varianti mpya huzidi baada ya nambari ya juu zaidi ya kihistoria. Nambari hazirudwi tena kufafanua vitendaji vingine, hivyo wateja wa zamani hubaki wanaoendana wakati wa masasisho ya canary. Nambari hutolewa tu kutoka `func.rs` iliyomo kwenye direktori ya tokeo: ikiwa haipo huku faili nyingine zilizozalishwa zikibaki, zikishindwa kusomwa, au zikishindwa kutafsiriwa, utengenezaji hushindwa moja kwa moja badala ya kuainisha nambari upya; kufuta direktori nzima ya tokeo ndiyo njia ya wazi ya kuainisha nambari upya.

## Ufungashaji wa vigezo vya ingizo

Vigezo vya biashara vya ingizo huchambuliwa kwa mtindo mmoja kwenye sehemu moja:

- Hakuna vigezo vya biashara vya ingizo: mzigo wa ombi ni mtupu.
- Ingizo pekee la biashara ni muundo: muundo huo huchambuliwa moja kwa moja.
- Ingizo pekee la biashara ni thamani ya scalar, kimbunga, tuple, au enum, au kuna vigezo vingi vya ingizo: muundo liche wa `#[derive(icode::Decode)] struct __<Route><Fn>Args` huzalishwa.
- Ukodi wa `&str` huhifadhiwa, hivyo muundo wa kifungashaji hushikilia lifetime; `&[u8]` huhifadhiwa kama `Vec<u8>` na kukodishwa tena wakati wa kuitwa.
- Nyanja za `Option<T>` zinazofuatana mwishoni hupata `#[icode(default)]` kiotomatiki, hivyo wateja wa zamani wanaweza kuzipuuza.

Kila njia pia huzalisha `Service` inayotekeleza `RpcHandler` na kijenzi cha `service()` kwa ajili ya kutumiwa na `Router::put`.

## Ufikikaji wa aina

Kikaguzi hufuatilia `mod`, `use`, na `pub use` pamoja na vigezo vya ingizo, thamani za kurudisha, vifungu vya mtiririko, na makosa ya biashara, huku kikiwasha utegemezi wa njia ndani ya nafasi ya kazi, na huzalisha aina zinazofikika kweli pekee.

- Miundo na enum za kijeneriki hufafanuliwa kama aina halisi kulingana na hoja zao za aina.
- Aina mbadala za `type` hupanuliwa kiotomatiki; aina mbadala zilizobainishwa kwa `--bigint-type` hazizalishi faili na hutumia kikodi cha BigInt moja kwa moja.
- Nyanja za kiwango cha nyanja `#[icode(skip)]`, `#[icode(default)]`, na `#[icode(default = ...)]` hufikishwa kwenye skemu; `#[icode(default)]` isiyo na maelezo hutokana tu na `Default::default()` inayoweza kuzalishwa tena wakati wa ukokotoaji.
- `#[icode(...)]` za kiwango cha kimbunga na za kiwango cha nyanja zote huchambuliwa kwa ukali; sifa zisizojulikana na `default = ...` daima huzalisha makosa.
- Mzalisho hushindwa, ikielezwa faili ya chanzo na namba ya mstari, wakati utekelezaji wa `Default` umeandikwa mikono, enum haikuwa na `#[default]` au ina nyingi, uga wa `Result` upo, thamani ya chaguo-msi si literal, uga usio na chaguo-msi cha wazi unafuata uga wenye chaguo-msi, au aina inayofikiwa haikuwa na vyanzo vya `Encode`/`Decode`.

## Vitu vya frontend

Vitu vya frontend vinakalibu `icode.js`:

- Mizunguko ya usemi changamano hutolewa katika `_e.js` na `_d.js`, yakiwekewa alama ya `/*#__PURE__*/`; aina zenye maumbo sawa ya waya ndani ya nafasi ileile ya jina hurejelea moja kwa moja codec ya kwanza.
- Aina kila moja yenye jina huzalisha `<Name>E.js` na `<Name>D.js`.
- Viashiria vya uga wa struct hutolewa kama `export const Name = { field: 0 }`; nambari za tofauti za enum hutolewa kwa namna hiyo hiyo.
- Njia kila moja huzalisha `<route>.js`, ikileta `req` na `stream` kutoka `--runtime`, na kuunganisha namba ya kazi, kizipia cha ingizo, kizipia cha matokeo, na kizipia cha hitilafu.
- `ty.d.ts` inatangaza tupu zenye majina za struct, viwianishi vya fahirisi visivyobadilika, muungano wa enum, na tofauti zilizobeba mizigo.
- Maoni ya hadithi ya `///` hupitishwa hadi JS na `.d.ts`, yakibadilishwa kuwa JSDoc.

## Vikwazo

- `HashMap` na `HashSet` hazina codec ya icode; tumia `BTreeMap` na `BTreeSet` badala yake.
- Aina za kurudia zikatazwa kwa sababu codec ya JS iliyozalishwa haiwezi kuonyesha mizunguko.
- Ingizo za `&[u8]` hufafanuliwa kama `Vec<u8>` katika struct ya kioo na kukopeshwa tena wakati wa kuita, kwa sababu icode haina kizipia cha vipande vya byte vilivyokopeshwa.
- `Cow` inasaidia `str` pekee; maisha yaliyoelezwa wazi yanaruhusu `'_` pekee, huku `'static` na maisha yenye jina zikikatizwa; ingizo za kukopa zinazobadilika hazisaidiwi.
- `cfg` na `cfg_attr` haziwezi kutumiwa kuzuia vipengele vya API, uga wa struct, au tofauti za enum; jenereta haiwezi kutathmini kipengele kinacholengwa kwenye mstari wa amri na itaripota hitilafu pamoja na eneo la msimbaji wa chanzo.
