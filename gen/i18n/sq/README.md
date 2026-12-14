[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Kinezisht e thjeshtuar](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Mjeti i skanimit zero-makro dhe i gjenerimit të kodit për stekën e API-së hio.

Ai lexon kodin burimor Rust nën direktorët e përcaktuar sipas konventës, analizon të gjitha tipat e formatit të linjës të arritshëm nga funksionet publike asinkrone dhe prodhon një shpërndarës të qëndrueshëm Rust, si edhe module shifrimi-dezifrimi për shfletues në përputhje me nivelin e byte-ave të icode Rust.

## Instalimi

```sh
cargo install --path gen
```

## Përdorimi

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametrat:

- `<api_dir>`: Direktoria që përmban `mod.rs` ose `lib.rs`; çdo nënmodul publik brenda saj i përgjigjet një grupi rrugëtimi.
- `--rs`: Direktoret e daljes për `func.rs`, `mod.rs` dhe shpërndarësit e rrugëtimit.
- `--js`: Direktoret e daljes për modulet e shifrimi-dezifrimi, konstantet dhe deklaratat `.d.ts`.
- `--runtime`: Rruga e importit për runtime-in e frontend-it; parazgjedhja `./_.js`.
- `--icode-pkg`: Emri i paketës ose rruga e kodit burimor për runtime-in icode të frontend-it; parazgjedhja `@i18n.site/icode`.
- `--bigint-type`: Aliaset e tipeve që duhen mapuar në shifrimi-dezifrimin BigInt `u64n` ose `i64n`; mund të përsëriten ose të ndahen me presje.

## Konventa e skanimit

Rrugëtimet janë nënmodulat publike nën `api_dir`; çdo `async fn` publike brenda moduli është një ndërfaqe dhe rendi i parametrave përcakton rendin e formatit të linjës. Nënmodulat publike të ngulitura brenda një rrugëtimi vazhdojnë t'i përkasin atij grupi rrugëtimi.

Parametrat e framework-ut nuk hyjnë në firmën e frontend-it:

- `&Ctx`.
- `SetCookie` dhe `SetHeader`; shfaqja e cilëndo e shënon ndërfaqen si të përgjegjshme për shkrimin e kokave të përgjigjes.
- `Ext<T>`; pas nxjerrjes nga konteksti i kërkesës, kalohet si `Ext(Rc<T>)`.
- `StreamTx<T>`; e shënon ndërfaqen si thirrje rrjedhëse nga serveri, me tip elementesh `T`.

Të gjithë parametrat e tjerë janë parametra hyrës të biznesit. Funksioni kthen `hio_api_core::Result<T>` ose `hio_api_core::Result<T, E>`; funksionet rrjedhëse kthejnë `hio_api_core::Result<()>` ose `hio_api_core::Result<(), E>`. Parametrat hyrës ose elementet rrjedhëse të nivelit të linjës të tipit `Result<T, E>` duhet t'i specifikojnë të dyja parametrat e tipit dhe të paraqiten si `core::result::Result`.

Rrugët e produkteve të gjeneruara duhet të jenë ASCII. Pas shkrirjes së madhësisë së shkronjave sipas ASCII-së, ato kontrollohen për dublime me skedarët e integruar dhe me njëri-tjetrin; rrugët jo-ASCII ose konfliktet ndërprerjen përpara se të shkruhet ndonjë skedar.

## Numërimi i qëndrueshëm i funksioneve

Para gjenerimit lexohet enumerimi i mëparshëm `Func`. Variantet ekzistuese ruajnë numrat; variantet e fshira ruhen me komentin `// Variant = Id,`; variantet e reja vazhdojnë nga numri më i lartë historik. Numrat nuk u caktohen funksioneve të tjera, kështu që klientët e vjetër mbeten të përputhshëm gjatë përditësimeve graduale. Numërimi merret vetëm nga `func.rs` në direktorinë e daljes: nëse mungon ndërsa skedarët e tjerë të gjeneruar ekzistojnë, janë të pallexueshëm ose të papërpunueshëm, gjenerimi dështon menjëherë në vend që të riniçohet numërimi; fshirja e gjithë direktorisë së daljes është mënyra e qartë e riniçimit të numërimit.

## Paketi i parametrave hyrës

Parametrat hyrës të biznesit dekodohen në një vend të vetëm:

- Pa parametra hyrës të biznesit: ngarkesa e kërkesës është bosh.
- Parametri i vetëm hyrës i biznesit është strukturë: dekodohet drejtpërdrejt.
- Parametri i vetëm hyrës i biznesit është skalar, kontejner, tuple ose enumerim, ose ka më shumë se një parametër hyrës: gjenerohet struktura e fshehtë `#[derive(icode::Decode)] struct __<Route><Fn>Args`.
- `&str` ruhet si referencë, prandaj struktura paketuese merr një jetësim; `&[u8]` ruhet si `Vec<u8>` dhe merret si referencë gjatë thirrjes.
- `Option<T>`-et e vazhdueshme në fund marrin automatikisht `#[icode(default)]`, kështu që klientët e vjetër mund t'i lënë mënjanë.

Për çdo rrugëtim gjenerohet gjithashtu një `Service` që implementon `RpcHandler` dhe një konstruktor `service()` për përdorim me `Router::put`.

## Arritshmëria e tipeve

Skeneri ndjek `mod`, `use` dhe `pub use` përmes parametrave hyrës, vlerave të kthyera, elementeve rrjedhëse dhe gabimeve të biznesit, duke mbuluar varësitë e rrugëve të hapësirës së punës përkatëse, dhe gjeneron vetëm tipat që janë vërtet të arritshëm.

- Strukturat dhe enumerimet gjenerike normalizohen sipas argumenteve konkrete.
- Aliaset `type` zgjerohen automatikisht; aliaset e përcaktuara me `--bigint-type` nuk prodhojnë skedarë, por përdorin drejtpërdrejt shifrimi-dezifrimin BigInt.
- `#[icode(skip)]`, `#[icode(default)]` dhe vlera letrare `#[icode(default = ...)]` në fusha sinkronizohen në skemë; `#[icode(default)]` i vetëm nxirret vetëm nga `Default::default()` që mund të riprodhohet statikisht.
- `#[icode(...)]` në nivelin e kontejnerit dhe të fushës analizohen rreptësisht; atributet e panjohura dhe `default = ...` shkaktojnë gabim.
- Kur `Default`-i është i shkruar me dorë, enumerimi mungon ose ka më shumë se një `#[default]`, ekziston fushë `Result`, vlera parazgjedhuse nuk është vlerë letrare, pas një fushe parazgjedhëse ka fusha të tjera pa etiketë parazgjedhëse, ose një tip i arritshëm mungon `Encode`, `Decode` të derivuara, gjenerimi dështon dhe tregohet skedari burim dhe numri i rreshtit.

## Produktet e frontend-it

Produktet e frontend-it përputhen me `icode.js`:

- Shprehjet e përbëra të përsëritura nxirren në `_e.js` dhe `_d.js` dhe shënohen me `/*#__PURE__*/`; në të njëjtin hapësirë emri, tipat me të njëjtin format linje ri-eksportohen drejtpërdrejt nga shifrim-dezifrimi i parë.
- Për çdo tip të emërtuar gjenerohen `<Name>E.js` dhe `<Name>D.js`.
- Indekset e fushave të strukturave eksportohen si `export const Name = { field: 0 }`; numrat e varianteve të enumerimeve eksportohen në të njëjtën mënyrë.
- Për çdo rrugëtim gjenerohet `<route>.js`, i cili importon `req` dhe `stream` nga `--runtime` dhe lidh numrin e funksionit, koduesin e parametrave hyrës, dekoduesin e rezultateve dhe dekoduesin e gabimeve.
- `ty.d.ts` deklaron tuple të emërtuara të strukturave, konstante indeksi të vetëm për lexim, bashkime enumerimesh dhe variante me ngarkesë.
- Komentet `///` përcillen në JS dhe `.d.ts`, duke u shndërruar në JSDoc.

## Kufizime

- `HashMap` dhe `HashSet` nuk kanë kodim/dekodim icode; përdorni në vend të tyre `BTreeMap` dhe `BTreeSet`.
- Llojet rekursive refuzohen, sepse kodimi/dekodimi i gjeneruar për JS nuk mund të shprehë cikle.
- Parametri hyrës `&[u8]` dekodohet si `Vec<u8>` brenda strukturës mbështjellëse dhe pastaj merret me referencë gjatë thirrjes, sepse icode nuk ka dekodues për referenca të segmenteve të byte-ave.
- `Cow` mbështet vetëm `str`; jetësimet e shprehura lejojnë vetëm `'_`; `'static` dhe jetësimet e emërtuara refuzohen; parametrat hyrës me referenca të ndryshueshme nuk mbështeten.
- `cfg` dhe `cfg_attr` nuk mund të kontrollojnë hyrjet e API-së, fushat e strukturave as variantet e enumerimeve; gjeneratori nuk mund të vlerësojë feature-in e synuar në linjën e komandave dhe do të raportojë gabim me pozicionin e kodit burim.
