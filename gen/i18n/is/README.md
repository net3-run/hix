[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Hjálpverkfæri til skönnunar og kóðagerðar án makróa fyrir hio API-kerfið.

Það les Rust-frumkóða úr venjulegri möppu, finnur allar tegundir í netformi sem eru aðgengilegar frá opnum async-föllum og skapar stöðugt Rust-dreifara ásamt vafraeiningum fyrir kóðun og afkóðun sem eru byte-samhæfar við Rust icode.

## Uppsetning

```sh
cargo install --path gen
```

## Notkun

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Stikar:

- `<api_dir>`: Mappan sem inniheldur `mod.rs` eða `lib.rs`; hver opin undireining undir henni samsvarar leiðahóp.
- `--rs`: Úttaksmappa fyrir `func.rs`, `mod.rs` og dreifaraskrír fyrir hverja leið.
- `--js`: Úttaksmappa fyrir kóðunar- og afkóðunareiningar, fasta og `.d.ts`-lýsingar.
- `--runtime`: Innflutningsstígill fyrir framhliðarkeyrslu, sjálfgefið `./_.js`.
- `--icode-pkg`: Pakkanið eða frumkóðastígill fyrir framhliðar icode-keyrslu, sjálfgefið `@i18n.site/icode`.
- `--bigint-type`: Tegundarheiti sem á að korta í `u64n` eða `i64n` kóðun og afkóðun BigInt; má tilgreina margsinnis eða aðskilinn með kommum.

## Skönnunarreglur

Leiðir eru opnar undireiningar undir `api_dir`; hvert opið `async fn` innan einingar er viðmót og röð stika ákvarðar röð netformsins. Flækjaðar opnar einingar undir leið halda innan sama leiðahóps.

Grindastikar eru útilokaðir úr framhliðarskráningum:

- `&Ctx`.
- `SetCookie` og `SetHeader`—ef annar þeirra kemur fyrir, er viðmótið merkt sem skref sem skrifar svararhausum.
- `Ext<T>`—útdregið úr beiðnisamhenginu og sent sem `Ext(Rc<T>)`.
- `StreamTx<T>`—merkir viðmótið sem streymingarkall frá þjón; innflutningstegundin er `T`.

Allir aðrir stikar eru viðskiptastikar fyrir inntak. Fallið skilar `hio_api_core::Result<T>` eða `hio_api_core::Result<T, E>`; streymingarföll skila `hio_api_core::Result<()>` eða `hio_api_core::Result<(), E>`. Inntakstikar eða streymingareiningar á netformi af gerð `Result<T, E>` verða að tilgreina báðar tegundarstikar skýrt og eru framsettar sem `core::result::Result`.

Slóðir myndaðra úttaksskráa verða að vera í ASCII. Eftir að háversmunur er sleginn út í ASCII, eru slóðir skoðaðar varðandi tvínöfn gagnvart innbyggðum skrám og sín á milli; slóðir sem innihalda ekki ASCII eða átök valda því að ferlið er stutt áður en nokkrar skrár eru skrifaðar.

## Stöðug númerun falla

Áður en myndan hefst er fyrri `Func`-töluröð lesin. Til staðarverandi greinar halda númerum sínum; eyddar greinar eru varðveittar sem `// Variant = Id,`-athugasemdir; nýjar greinar halda áfram eftir hæsta númerið sem hefur nokkru sinni verið notað. Númer eru aldrei endurúthlutað öðrum föllum, svo gamlir viðskiptavinir halda samhæfni við canary-uppfærslur. Númerin koma eingöngu úr `func.rs` í úttaksmöppunni: ef hún vantar en aðrar myndaðar skrár eru enn til staðar, ólestarlegar eða ógreinanlegar, mistekst myndan alveg í stað þess að endurnúmera; að eyða allri úttaksmöppunni er skýri hátturinn til að endurnúmera.

## Umbúðir inntaksstika

Viðskiptainntaksstikur eru afkóðaðar samræmt á einum stað:

- Ekkert viðskiptainntaksstik: beiðnibyrgið er tomt.
- Eina viðskiptainntakið er skipulag: skipulagið er afkóðað beint.
- Eina viðskiptainntakið er einfalt gildi, gagnasafn, rópa eða talninguröð, eða fleiri inntök eru til staðar: falin `#[derive(icode::Decode)] struct __<Route><Fn>Args` er myndað.
- `&str`-lán verða varðveitt, svo umbúðskipulagið ber líftíma; `&[u8]` er vistað sem `Vec<u8>` og lánað aftur við kallsstíma.
- Samfelldir `Option<T>`-reitur í endanum fá sjálfkrafa `#[icode(default)]`, svo eldri viðskiptavinir geta sleppt þeim.

Hver leið myndar einnig `Service` sem útfærir `RpcHandler` og `service()`-smíðara til notkunar með `Router::put`.

## Nálganleiki tegunda

Skanninn fylgir `mod`, `use` og `pub use` meðfram inntaksstikum, afturgildum, straumatriðum og viðskiptavillum, nær yfir slóðháðan innan vinnslurýmis, og myndar aðeinn þær tegundir sem eru í raun nálganlegar.

- Almenn skipulög og talninguröðir eru einfallaðar út frá áþreifanlegum tegundargögnum sínum.
- `type`-samheiti eru víkkuð sjálfkrafa; samheiti sem tilgreind eru með `--bigint-type` mynda enga skrá og nota BigInt-afkóðun beint.
- `#[icode(skip)]`, `#[icode(default)]` og bókstafleg `#[icode(default = ...)]` á reitastigi eru samstillt við skemdu; eitt án skýrslu `#[icode(default)]` er leitt aðeins af `Default::default()` sem hægt er að endurskapa stöðugt.
- `#[icode(...)]` bæði á gagnasafnsstigi og reitastigi eru greind strangt; óþekkt eiginleikar og `default = ...` valda alltaf villum.
- Framleiðsla mistekst með upprunaskránni og línunúmeri þegar `Default`-útfærsla er handskrifuð, enum skortir `#[default]` eða hefur fleiri en eitt, `Result`-svið er til staðar, sjálfgefið gildi er ekki bókstaflegt gildi, svið án skýrs sjálfgefins gildis kemur eftir sjálfgefið svið, eða aðgengileg tegund skortir `Encode`/`Decode`-afleiðslur.

## Framenda-afurðir

Framenda-afurðir endurspegla `icode.js`:

- Endurteknar samsettar tjánir eru færðar í `_e.js` og `_d.js` og merktar með `/*#__PURE__*/`; tegundir með eins netform innan sama nafnrýmis endursenda fyrstu afkóðunina beint.
- Sérhver nefnd tegund birtir `<Name>E.js` og `<Name>D.js`.
- Sviðavísar strúktúrs eru birtir sem `export const Name = { field: 0 }`; tölur enum-afbrigða eru birtar á sama hátt.
- Sérhver leið birtir `<route>.js`, innflytur `req` og `stream` úr `--runtime`, og festir fallnúmerið, inntakskóðara, úrslitaafkóðara og villuafkóðara.
- `ty.d.ts` lýsir nefndum strúktúrtöflum, læsðum vísastöðlum, enum-samspölum og afbrigðum sem bera gögn.
- `///`-skýringar eru færðar yfir í JS og `.d.ts` og umbreyttar í JSDoc.

## Takmarkanir

- `HashMap` og `HashSet` eiga enga icode-afkóðun; notaðu `BTreeMap` og `BTreeSet` í staðinn.
- Endurkvæmar tegundir eru hafnaðar vegna þess að framleidda JS-afkóðunin getur ekki lýst hringrásum.
- `&[u8]`-inntak er afkóðað sem `Vec<u8>` í umbúðunum og lánast aftur við köllun, þar sem icode hefur enga afkóðun fyrir lánarðar byte-sneiðar.
- `Cow` styður aðeins `str`; skýrir líftímar leyfa aðeins `'_`, en `'static` og nefndir líftímar eru hafnaðir; inntak með breytanlegu láni er ekki stutt.
- `cfg` og `cfg_attr` geta ekki verið notuð til að takmarka API-atriði, strúktúrsvid eða enum-afbrigði; kóðagerðin getur ekki metið markaða eiginleikann á skipanalínunni og mun tilkynna villu með staðsetningu upprunakóðans.
