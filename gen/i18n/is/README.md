[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Kínverska (einfölduð)](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Skönnunar- og kóðagerðarverkfæri án makkra fyrir hio API-tækjasafnaðinn.

Það les Rust-frumkóða í samræmdum möppum, greinir allar línuskilategundir sem aðgengilegar eru frá opinberum ósamhverfum föllum og skilar stöðugum Rust-býlilíkum ásamt vafra-kóðunar- og -afkóðunareiningum sem samsvara Rust icode á bygtastigi.

## Uppsetning

```sh
cargo install --path gen
```

## Notkun

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Stikar:

- `<api_dir>`: Mappa sem inniheldur `mod.rs` eða `lib.rs`; hver opinber undirmeðölun undir henni samsvarar einni leiðasafnsgrúpu.
- `--rs`: Úttaksmöppur fyrir `func.rs`, `mod.rs` og leiðabýlilík.
- `--js`: Úttaksmöppur fyrir kóðunar- og afkóðunareiningar, fasta og `.d.ts`-tilkynningar.
- `--runtime`: Inntaksstígur framhliðarkeyrsluumsjónarinnar, sjálfgefið `./_.js`.
- `--icode-pkg`: Pakkanið eða frumkóðastígur icode-keyrsluumsjónar framhliðarinnar, sjálfgefið `@i18n.site/icode`.
- `--bigint-type`: Tegundarnöfn sem þurfa að kortast á `u64n` eða `i64n` BigInt-kóðun/afkóðun; má gefa upp margsinnis eða aðskilja með kommum.

## Samræmd skönnun

Leiðir eru opinberar undirmeðölunir undir `api_dir`; hvert opinbert `async fn` í meðöluninni er viðmót, og röð stikanna samsvarar röð línuskilanna. Opinberar meðölunir sem eru innfelldar undir leið tilheyra enn sömu leiðasafnsgrúpu.

Rammastikar birtast ekki í framhliðarskráningu:

- `&Ctx`.
- `SetCookie` og `SetHeader`; ef annað þeirra birtist er viðmótið merkt sem skrifandi á svörunarhaus.
- `Ext<T>`; dregið úr beiðslusamhenginu og sent sem `Ext(Rc<T>)`.
- `StreamTx<T>`; merkir viðmótið sem þjónustustreymiskall, og tegund hvers liðs er `T`.

Aðrir stikar eru allir viðskiptainntakstikar. Fall skilar `hio_api_core::Result<T>` eða `hio_api_core::Result<T, E>`; streymisfall skilar `hio_api_core::Result<()>` eða `hio_api_core::Result<(), E>`. `Result<T, E>`-inntakstikur á línustigi eða streymisliðir verða að tilgreina báðar tegundirnar og birtast sem `core::result::Result`.

Stígar úttaksafurða verða að vera ASCII. Eftir að stígarnir eru samræmdir með ASCII-há- og lágstöfum eru þeir athugaðir gegn innbyggðum skrám og hvorum öðrum; ó-ASCII-stígir eða árekstrar valda því að framleiðslunni verður stöðvuð áður en einhver skrá er skrifuð.

## Stöðug fallanúmer

Fyrir framleiðslu er síðasta `Func`-tölustærðin lesin. Núverandi breytur halda númerum sínum, eyddar breytur eru varðveittar með athugasemdinni `// Variant = Id,`, og nýjar breytur taka við eftir hæsta númerið í sögunni. Númer eru ekki endurúthlutað öðrum föllum, og gömlu viðskiptavinirnir haldast samhæfðir meðan á gráðuppfærslu stendur. Númer koma aðeins úr `func.rs` í úttaksmöppunni; ef hún vantar en aðrar framleiðsluskrár eru enn til, ólesanlegar eða ógreinanlegar, mistekst framleiðslun beint í stað þess að endurúthluta númerum; að eyða allri úttaksmöppunni er eini hátturinn til að endurhæfa númerun.

## Umbúðir inntakstikja

Viðskiptainntakstikar eru allir afkóðaðir á einum stað:

- Engir viðskiptainntakstikar: beiðslubyrðan er tóm.
- Eina viðskiptainntakstikinn er skrá: skráin er afkóðuð beint.
- Eina viðskiptainntakstikinn er einfalt gildi, ílát, tvíliða eða tölustærð, eða fleiri en einn stikur er til: falin `#[derive(icode::Decode)] struct __<Route><Fn>Args` er búin til.
- `&str` varðveitir lánunina, þannig að umbúðaskráin fær lífsskeið; `&[u8]` er geymt sem `Vec<u8>` og lánað aftur við kall.
- `Option<T>`-stikar sem koma í hóp í enda fá sjálfkrafa `#[icode(default)]`, svo gömlir viðskiptavinir geti sleppt þeim.

Fyrir hverja leið er einnig búið til `Service` sem útfærir `RpcHandler` og smiðurinn `service()` sem `Router::put` notar.

## Aðgengileiki tegunda

Skönnunin fylgir `mod`, `use` og `pub use` í gegnum inntakstikja, afkastategundir, streymisliði og viðskiptavillur, þar á meðal leiðaháðan vinnslusvæðisins, og framleiðir aðeins tegundir sem eru raunverulega aðgengilegar.

- Almennar skrár og tölustærðir eru einþættar út frá tilteknum inntakstegundum.
- `type`-samheiti eru sjálfkrafa víkkuð; samheiti sem tilgreind eru með `--bigint-type` mynda enga skrá og nota einfaldlega BigInt-kóðun/afkóðun.
- `#[icode(skip)]`, `#[icode(default)]` og bókstaflegu `#[icode(default = ...)]` á reitum eru flutt beint inn í skemmann; ómerkt `#[icode(default)]` er aðeins leitt út frá `Default::default()` sem hægt er að endurskapa stöðugt.
- `#[icode(...)]` á ílátastigi og reitastigi eru bæði stranglega greind; óþekktir eiginleikar og `default = ...` valda alltaf villum.
- Ef `Default` er handritað, tölustærð vantar eða hefur fleiri en eitt `#[default]`, `Result`-reit er til, sjálfgefið gildi er ekki bókstaflegt, eftir sjálfgefan reit eru enn ómerktir reitir, eða aðgengileg tegund vantar `Encode` eða `Decode`-útleiðslu, mistekst framleiðslun og gefur til kynna upprunaskrá og línunúmer.

## Framhliðarafurðir

Framhliðarafurðirnar samsvara `icode.js`:

- Endurteknar samsettar tjónir eru dregnar út í `_e.js` og `_d.js` og merktar með `/*#__PURE__*/`; í sama nafnrými eru tegundir með sama línuskilaskráningu endurfluttar beint frá fyrsta kóðunar- og afkóðunarstætti.
- Fyrir hverja nafngreinda tegund eru búnar til `<Name>E.js` og `<Name>D.js`.
- Reitavísar skráa eru fluttir út sem `export const Name = { field: 0 }`; númer breyta í tölustærðum eru einnig flutt út.
- Fyrir hverja leið er búin til `<route>.js` sem inniheldur `req` og `stream` úr `--runtime` og tengir fallanúmer, inntakstikja-kóðara, niðurstöðuaflýsingara og villuaflýsingara.
- `ty.d.ts` tilkynnir nafngreinda tvíliðuskra, óbreyfanlegar vísunarfasta, sameiningar tölustærða og breytur með byrði.
- `///`-athugasemdir eru fluttar beint yfir í JS og `.d.ts` og umbreyttar í JSDoc.

## Takmarkanir

- `HashMap` og `HashSet` hafa enga icode-kóðun né afkóðun; notið `BTreeMap` og `BTreeSet` í staðinn.
- Endurkvæmar tegundir verða hafnar, því JS-kóðun og afkóðun sem er búið til getur ekki framlögð hringrás.
- Inntakstæki af gerðinni `&[u8]` í umbúðarbyggingu er afkóðað sem `Vec<u8>` og lánað við kall, því icode hefur engan afkóðara fyrir lánaðar bætisnið.
- `Cow` styður aðeins `str`; skýr líftími leyfir aðeins `'_`, en `'static` og nefndur líftími verða hafinn; breytileg lánun sem inntakstæki er ekki studd.
- `cfg` og `cfg_attr` geta ekki stýrt API-liðum, sviðum bygginga né skiptingum töluleiða; mynstur getur ekki metið markfeature á skipanalínu og mun gefa villu með staðsetningu í frumkóða.
