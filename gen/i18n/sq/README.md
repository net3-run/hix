[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Angleze](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Kinezisht e thjeshtuar](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Një mjet skanimi pa makro dhe gjenerimi kodi për grumbullin e API-së hio.

Lexon kodin burimor Rust nga një direktori konvencionale, zgjidh të gjitha llojet e formatit të transmetimit që mund të arrihen nga funksionet publike async dhe nxjerr një dispeçer të qëndrueshëm Rust, së bashku me module shifrimi/de-shifrimi për shfletues që janë të përputhshme në nivel byte me icode të Rust-it.

## Instalimi

```sh
cargo install --path gen
```

## Përdorimi

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrat:

- `<api_dir>`: Direktoria që përmban `mod.rs` ose `lib.rs`; çdo nën-modul publik brenda saj i korrespondon një grupi rrugësh.
- `--rs`: Direktoria e daljes për `func.rs`, `mod.rs` dhe skedarët e dispeçerit për secilën rrugë.
- `--js`: Direktoria e daljes për modulet e shifrimit/de-shifrimit, konstantet dhe deklaratat `.d.ts`.
- `--runtime`: Shtegu i importit për runtime-in e frontend-it, me vlerën e paracaktuar `./_.js`.
- `--icode-pkg`: Emri i paketës ose shtegu i burimit për runtime-in icode të frontend-it, me vlerën e paracaktuar `@i18n.site/icode`.
- `--bigint-type`: Aliaset e llojeve që mapohen në shifrimin/de-shifrimin e `u64n` ose `i64n` BigInt; mund të përcaktohen disa herë ose të ndahen me presje.

## Konventat e skanimit

Rrugët janë nën-module publike brenda `api_dir`; çdo `async fn` publik brenda një moduli përbën një ndërfaqe, ndërsa rendi i parametrave përcakton rendin e formatit të transmetimit. Nën-modulet publike të ngulitura brenda një rrugë mbeten në atë grup rrugësh.

Parametrat e framework-ut përjashtohen nga nënshkrimet e frontend-it:

- `&Ctx`.
- `SetCookie` dhe `SetHeader`—nëse shfaqet ndonjëri prej tyre, ndërfaqja shënohet si ajo që shkruan kokat e përgjigjes.
- `Ext<T>`—nxirret nga konteksti i kërkesës dhe i kalohet si `Ext(Rc<T>)`.
- `StreamTx<T>`—shënon ndërfaqen si thirrje me transmetim nga ana e serverit; lloji hyrës është `T`.

Të gjithë parametrat e tjerë janë parametra hyrës të biznesit. Funksioni kthen `hio_api_core::Result<T>` ose `hio_api_core::Result<T, E>`; funksionet me transmetim kthejnë `hio_api_core::Result<()>` ose `hio_api_core::Result<(), E>`. Parametrat hyrës ose elementet e transmetimit në nivel transmetimi të tipit `Result<T, E>` duhet t'i specifikojnë qartë të dyja parametrat e llojit dhe paraqiten si `core::result::Result`.

Udhëtimet e artefakteve të gjeneruara duhet të jenë ASCII. Pas rrokullimit të shkronjave ASCII, udhëtimet kontrollohen për duplikata kundër skedarëve të integruar dhe njëri me tjetrin; udhëtimet jo-ASCII ose konfliktet ndërpriten përpara se të shkruhet ndonjë skedar.

## Numërimi i qëndrueshëm i funksioneve

Përpara gjenerimit, lexohet `Func`-i i mëparshëm. Variantet ekzistuese ruajnë numrat e tyre; variantet e fshira ruhen si komente `// Variant = Id,`; variantet e reja vazhdojnë pas numrit më të lartë historik. Numrat nuk i caktohen kurrë funksioneve të tjera, prandaj klientët e vjetër mbeten të përputhshëm gjatë përditësimeve canary. Numrat vijnë vetëm nga `func.rs` në direktorinë e daljes: nëse mungon ndërsa skedarët e tjerë të gjeneruar janë ende të pranishëm, të pa-lexueshëm, ose të pa-parsueshëm, gjenerimi dështon menjëherë në vend që të ri-numërojë; fshirja e tërë direktorisë së daljes është mënyra e qartë për të ri-numëruar.

## Mbështjellja e parametrave hyrës

Parametrat hyrës të biznesit dekodohen në mënyrë uniforme në një pikë të vetme:

- Nuk ka parametra hyrës të biznesit: ngarkesa e kërkesës është bosh.
- Hyrja e vetme e biznesit është një strukturë: struktura dekodohet drejtpërdrejt.
- Hyrja e vetme e biznesit është një skalar, kontejner, tuple ose enum, ose ka shumë hyrje: gjenerohet një `#[derive(icode::Decode)] struct __<Route><Fn>Args` e fshehtë.
- Borrimet `&str` ruhen, prandaj struktura mbështjellëse mbart një jetësim; `&[u8]` ruhet si `Vec<u8>` dhe riborrohet në kohën e thirrjes.
- Fushat e fundit radhazi `Option<T>` marrin automatikisht `#[icode(default)]`, prandaj klientët më të vjetër mund t'i lënë jashtë.

Çdo rrugë gjeneron gjithashtu një `Service` që implementon `RpcHandler` dhe një ndërtues `service()` për përdorim me `Router::put`.

## Arritshmëria e tipeve

Skeneri gjurmon `mod`, `use` dhe `pub use` përgjatë parametrave hyrës, vlerave të kthyera, hyrjeve të rrjedhës dhe gabimeve të biznesit, duke mbuluar varësitë e udhëtimeve brenda hapësirës së punës, dhe gjeneron vetëm tipe vërtet të arritshme.

- Strukturat dhe enum-et e përgjithshme monomorfizohen bazuar në argumentet e tyre konkrete të tipeve.
- Alias-et e `type` zgjerohen automatikisht; alias-et e përcaktuara përmes `--bigint-type` nuk gjenerojnë skedarë dhe përdorin drejtpërdrejt koduesin BigInt.
- `#[icode(skip)]`, `#[icode(default)]` dhe literalja `#[icode(default = ...)]` në nivel fushë sinkronizohen në skemë; një `#[icode(default)]` i thjeshtë nxirret vetëm nga një `Default::default()` që mund të riprodhohet statikisht.
- Si `#[icode(...)]` në nivel kontejneri, ashtu edhe në nivel fushë, analizohen me rreptësi; atribute të panjohura dhe `default = ...` prodhojnë gjithmonë gabime.
- Gjenerimi dështon me skedarin burim dhe numrin e rreshtit kur një implementim `Default` shkruhet manualisht, një enum s'ka `#[default]` ose ka disa, ekziston një fushë e tipit `Result`, vlera e paracaktuar nuk është një literal, një fushë pa paracaktim të shprehur vjen pas një fushe me paracaktim, ose një tip i arritshëm s'ka derivimet `Encode`/`Decode`.

## Artefakte të frontend-it

Artefaktet e frontend-it pasqyrojnë `icode.js`:

- Shprehjet e përbëra që përsëriten nxirren në `_e.js` dhe `_d.js` dhe shënohen me `/*#__PURE__*/`; tipat me formate identike në nivel kabllor brenda të njëjtit hapësirë emrash ri-eksportojnë drejtpërdrejt kodifikuesin e parë.
- Çdo tip me emër gjeneron `<Name>E.js` dhe `<Name>D.js`.
- Indekset e fushave të strukturave eksportohen si `export const Name = { field: 0 }`; numrat e varianteve të enum-ëve eksportohen në mënyrë të ngjashme.
- Çdo rrugë gjeneron `<route>.js`, duke importuar `req` dhe `stream` nga `--runtime` dhe duke lidhur numrin e funksionit, kodifikuesin e hyrjes, dekodifikuesin e rezultatit dhe dekodifikuesin e gabimeve.
- `ty.d.ts` deklaron tupla me emra të strukturave, konstante indeksi vetëm për lexim, bashkime enum-ësh dhe variante që mbartin ngarkesë.
- Komentet dokumentuese `///` transmetohen në JS dhe `.d.ts`, duke u shndërruar në JSDoc.

## Kufizime

- `HashMap` dhe `HashSet` s'kanë kodifikues icode; përdorni në vend të tyre `BTreeMap` dhe `BTreeSet`.
- Tipat rekursivë refuzohen, sepse kodifikuesi JS i gjeneruar nuk mund të shprehë cikle.
- Hyrjet e tipit `&[u8]` dekodifikohen si `Vec<u8>` në strukturën mbështjellëse dhe riborrohen gjatë thirrjes, sepse icode s'ka dekodifikues për feta bajtesh të borruara.
- `Cow` mbështet vetëm `str`; jetësimet e shprehura lejojnë vetëm `'_`, ndërsa `'static` dhe jetësimet me emër refuzohen; hyrjet me borxh të ndryshueshëm nuk mbështeten.
- `cfg` dhe `cfg_attr` nuk mund të përdoren për të kufizuar elemente të API-së, fusha strukturash apo variante enum-ësh; gjeneratori nuk mund të vlerësojë veçorinë e synuar në linjën e komandave dhe do të raportojë një gabim me vendndodhjen e kodit burim.
