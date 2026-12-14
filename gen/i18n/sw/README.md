[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Kiingereza](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Kichina Rahisi](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Zana ya ukaguzi bila makro na uzalishaji wa msimbo wa stack ya teknolojia ya API ya hio.

Hina msimbo wa chanzo wa Rust katika direktori zilizowekewa kanuni, huchanganua aina zote za muundo wa mistari zinazofikika kutoka vitendaji vya asynchronous vilivyo wazi, kisha hutoa kigawaji thabiti cha Rust pamoja na moduli za ukodi na utatuzi za kivinjari zilizolingana na kiwango cha baiti cha icode ya Rust.

## Ufungaji

```sh
cargo install --path gen
```

## Matumizi

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Vigezo:

- `<api_dir>`: Direktori yenye `mod.rs` au `lib.rs`; kila moduli ndogo iliyowekwa wazi ndani yake inalingana na kundi moja la njia.
- `--rs`: Direktori za `func.rs`, `mod.rs` na vigawaji vya njia zinazotolewa.
- `--js`: Direktori za moduli za ukodi na utatuzi, viwango na taarifa za `.d.ts` zinazotolewa.
- `--runtime`: Njia ya kuingiza wakati wa uendeshaji wa mbele; chaguo-msingi ni `./_.js`.
- `--icode-pkg`: Jina la kifurushi au njia ya msimbo wa chanzo wa icode ya mbele; chaguo-msingi ni `@i18n.site/icode`.
- `--bigint-type`: Aina ya jina linalohitaji kurejelewa kwenye ukodi na utatuzi wa BigInt wa `u64n` au `i64n`; linaweza kuingizwa mara kadhaa au kutenganishwa kwa alama ya koma.

## Kanuni za ukaguzi

Njia ni moduli ndogo zilizowekwa wazi chini ya `api_dir`; kila `async fn` iliyowekwa wazi ndani ya moduli ni kiolesura, na mpangilio wa vigezo ndio mpangilio wa muundo wa mistari. Moduli zilizo wazi zilizofungwa ndani ya njia bado huingizwa katika kundi la njia hilo.

Vigezo vya fremu havitaji kuingizwa katika saini ya mbele:

- `&Ctx`.
- `SetCookie` na `SetHeader`; kuonekana kwa kimoja kati ya hivyo kunafanya kiolesura kubaridiwe kama kuandika vichwa vya jibu.
- `Ext<T>`, inayochotolewa kutoka muktadha wa ombi na kuingizwa kama `Ext(Rc<T>)`.
- `StreamTx<T>`, inayofanya kiolesura kubaridiwe kama wigo wa upande wa seva, huku aina ya kila kipengele ikiwa `T`.

Vigezo vingine vyote ni vigezo vya kuingiza vya biashara. Kazi inarudisha `hio_api_core::Result<T>` au `hio_api_core::Result<T, E>`; kazi ya mtiririko inarudisha `hio_api_core::Result<()>` au `hio_api_core::Result<(), E>`. Vigezo vya kuingiza vya `Result<T, E>` katika kiwango cha mistari au vipengele vya mtiririko lazima viwe na vigezo viwili vya aina, na vionyeshwe kama `core::result::Result`.

Njia za bidhaa zinazozalishwa lazima ziwe za ASCII. Baada ya njia kugeuzwa bila kujali ukubwa wa herufi kwa mujibu wa ASCII, zinahusishwa na faili zilizojengewa ndani na kati yenyewe; njia zisizo za ASCII au mgongano wowote hushindwa kabla ya kuandika faili yoyote.

## Nambari thabiti za vitendaji

Kabla ya uzalishaji, mfumo husoma enumeration ya `Func` ya mara ya mwisho. Aina zilizopo zinaendelea na nambari zao, aina zilizofutwa zinaachwa kama maoni ya `// Variant = Id,`, na aina mpya hufuata baada ya nambari kubwa zaidi ya kihistoria. Nambari hazitawekwa tena kwenye vitendaji vingine; wakati wa masasisho ya hatua kwa hatua, wateja wa zamani bado wanendana. Nambari hutolewa tu kutoka `func.rs` iliyomo katika direktori ya matokeo: ikiwa faili hiyo haipo huku faili nyingine zilizozalishwa zikipo, zisizoweza kusomwa au zisizoweza kuchanganuliwa, uzalishaji hushindwa moja kwa moja badala ya kupanga upya nambari; kufuta direktori nzima ya matokeo ndilo kupanga upya nambari kwa dhati.

## Ufungashaji wa vigezo vya kuingiza

Vigezo vyote vya kuingiza vya biashara hutengwa katika sehemu moja:

- Hakuna vigezo vya kuingiza vya biashara: mzigo wa ombi ni mtupu.
- Kiolesura kimoja tu cha kuingiza cha biashara ni struct: struct huo hutengwa moja kwa moja.
- Kiolesura kimoja tu cha kuingiza cha biashara ni thamani ya msingi, chombo, tupeli au enum, au kuna vigezo vingi vya kuingiza: mfumo huzalisha `#[derive(icode::Decode)] struct __<Route><Fn>Args` iliyofichwa.
- `&str` hushikilia mkopo, hivyo struct ya kufungasha hupata muda wa maisha; `&[u8]` huhifadhiwa kama `Vec<u8>`, kisha hupewa mkopo wakati wa kuitwa.
- `Option<T>` zinazofuata mfululizo mwishoni hupewa `#[icode(default)]` kiotomatiki, hivyo wateja wa zamani wanaweza kuzipuuza.

Njia kila moja pia huzalisha `Service` inayotekeleza `RpcHandler` na kijenzi cha `service()` kinachotumiwa na `Router::put`.

## Ufikivu wa aina

Kikaguzi hufuatilia `mod`, `use` na `pub use` kupitia vigezo vya kuingiza, thamani zinazorudishwa, vipengele vya mtiririko na makosa ya biashara, huku hujumuisha utegemezi wa njia katika eneo lote la kazi; aina zinazozalishwa ni zile zinazofikika kweli tu.

- Maundo na enum za jeneriki hageuzwa kuwa aina moja kwa kila mfano halisi.
- Majina ya `type` hupanuliwa kiotomatiki; majina yaliyotajwa kwa `--bigint-type` hayazalishi faili, bali hutumia moja kwa moja ukodi na utatuzi wa BigInt.
- `#[icode(skip)]`, `#[icode(default)]` na thamani ya moja kwa moja `#[icode(default = ...)]` zinapatikana kwenye uchora; `#[icode(default)]` isiyo na thamani hutolewa tu kutokana na `Default::default()` inayoweza kuzalishwa kimantiki.
- `#[icode(...)]` za kiwango cha chombo na kiwango cha uga huchanganuliwa kwa ukali; sifa zisizojulikana na `default = ...` zote husababisha hitilafu.
- Uzalishaji hushindwa na kutoa faili na nambari ya mstari inayohusika ikiwa: `Default` imeandikwa mikono, enum haipo au ina `#[default]` nyingi, uga wa `Result` upo, thamani ya chaguo-msingi si ya moja kwa moja, kuna uga usio na alama ya chaguo-msingi baada ya uga wa chaguo-msingi, au aina inayofikika haipati `Encode` au `Decode`.

## Bidhaa za mbele

Bidhaa za mbele zinalingana na `icode.js`:

- Maonyesho changamano yanayorudiwa huchotolewa kwenye `_e.js` na `_d.js`, na kuelekezwa kwa `/*#__PURE__*/`; aina zilizo na muundo sawa wa mistari katika nafasi moja ya majina hurejeleza moja kwa moja uandishi na uangelizi wa kwanza.
- Aina kila moja yenye jina huzalisha `<Name>E.js` na `<Name>D.js>`.
- Vitambulisho vya uga wa struct hurejelezwa kama `export const Name = { field: 0 }`; nambari za aina za enum pia hurejelezwa kwa namna hiyo.
- Njia kila moja huzalisha `<route>.js`, inayoingiza `req` na `stream` kutoka `--runtime`, na kuunganisha nambari ya kazi, muandishi wa vigezo vya kuingiza, muangalizi wa matokeo na muangalizi wa makosa.
- Taarifa za `ty.d.ts` hufafanua struct yenye jina, tupeli, viwango vya kuingia visivyo na jina, viashiria vya kusoma tu, enum za pamoja na aina zenye mzigo.
- Maoni ya `///` hupitishwa kwenye JS na `.d.ts`, kisha yakageuzwa kuwa JSDoc.

## Vikomo

- `HashMap` na `HashSet` hazina usirishaji na utafsiri wa icode; tumia `BTreeMap` na `BTreeSet` badaliki.
- Aina za rekursi zitarudishwa, kwa sababu usirishaji na utafsiri wa JS uliotengenezwa hauwezi kuwakilisha mizunguko.
- Kipengele cha `&[u8]` katika muundo wa kifungashio kinatafsiriwa kama `Vec<u8>`; wakati wa kuita kinakopeshwa tena, kwa sababu icode haina kitanachasiri cha vipande vya byte vilivyokopeshwa.
- `Cow` inaruhusu `str` pekee; maisha ya wazi yanaruhusu `'_` tu, huku `'static` na maisha yaliyopewa majina yakiikiriwa; kipelezo cha kukopesha kinachobadilika hakiungwi mkono.
- `cfg` na `cfg_attr` haziwezi kuzuia vipengele vya API, viwanja vya muundo na tofauti za enum; jenereta haiwezi kukokotoa feature inayolengwa kwenye mstari wa amri, na itatoa hitilafu yenye mahali pa msimbo chanzo.
