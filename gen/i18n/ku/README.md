[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Îngilîzî](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Çînîya sade](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Ameûra skanîna bê-makro û hilberîna kodê ji bo staka teknîkî ya API-ya hio.

Ew koda çavkaniyê ya Rust di bin peldanekên diyarkirî de dixwîne, hemû cureyên formatê xêzî yên ku ji fonksiyonên asînkron ên giştî digihîjin analîz dike, belavkerekî Rust ê stabîl derdixe, herwiha modûlên şîfrekirin û şîfrevekirinê yên gerokê yên li ser asta bytean bi icode-ya Rust re li hev hatî derdixe.

## Danûstandin

```sh
cargo install --path gen
```

## Bikaranîn

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Parametre:

- `<api_dir>`: Peldaneka ku `mod.rs` an `lib.rs` dihewîne; her modûla jêrîn a giştî di binê wê de bi komeke rêçê re têkildar e.
- `--rs`: `func.rs`-a derxistî, `mod.rs` û peldanekên belavkerên her rêçê.
- `--js`: Modûlên şîfrekirin û şîfrevekirinê, sabît û peldaneka daxuyaniyên `.d.ts` yên derxistî.
- `--runtime`: Rêya importê ya dema pêkanînê ya aliyê pêşîn; bi xweber `./_.js` e.
- `--icode-pkg`: Navê pakêtê an rêya çavkaniyê ya dema pêkanînê ya icode-ya aliyê pêşîn; bi xweber `@i18n.site/icode` e.
- `--bigint-type`: Navên alternatîf ên cureyên ku divê bi şîfrekirin û şîfrevekirina BigInt a `u64n` an `i64n` re bên girêdan; dikarin çend caran bên dayîn an bi koma ve bên veqetandin.

## Rêzikên skanînê

Rêç modûlên jêrîn ên giştî ne di bin `api_dir` de; her `async fn` a giştî di nav modûlê de înterfeys e, û rêza parametreyan rêza formatê xêzî diyar dike. Modûlên giştî yên di bin rêçê de hîn jî di heman koma rêçê de tên bicihkirin.

Parametreyên çarçoveyê di îmzeya aliyê pêşîn de xuya nabin:

- `&Ctx`.
- `SetCookie` û `SetHeader`; heke yek ji wan xuya bibe, înterfeys wekî yê ku serşokên bersivê dinivîse tê nîşankirin.
- `Ext<T>`; piştî derxistina wê ji konteksta daxwazê, wekî `Ext(Rc<T>)` tê derbas kirin.
- `StreamTx<T>`; înterfeys wekî bangkirina herikbar a aliyê serverê tê nîşankirin, û cureya hêmanan `T` e.

Parametreyên din hemû parametreyên karsaziyê ne. Fonksiyon `hio_api_core::Result<T>` an `hio_api_core::Result<T, E>` vedigere; fonksiyonên herikbar `hio_api_core::Result<()>` an `hio_api_core::Result<(), E>` vedigere. Parametreyên `Result<T, E>` yên asta xêzî an hêmanên herikbar divê her du parametreyên cureyê bi zelalî binivîsin û wekî `core::result::Result` bên nîşandan.

Rêyên hilberên hilberandî divê ASCII bin. Piştî ku rê bi awayê bêalîgirî ya ASCII-yê tên kurtkirin, bi pelên hundirîn û bi hev re tên berawirdkirin; rêyên ne-ASCII an nakokî berî ku tu pel were nivîsandin pêvajoyê rawestînin.

## Jimarekirina stabîl a fonksiyonan

Pêşî hilberandinê, enumerasyona `Func` a carê berê tê xwendin. Jimareyên variantên heyî tên parastin; variantên jêbirî bi şîroveya `// Variant = Id,` tên parastin, û variantên nû ji piştî jimareya herî bilind a dîrokî berdewam dikin. Jimare bi tu awayî ji bo fonksiyonên din nayên veqetandin, û di dema nûvekirina testî de xerîdarên kevn hîn jî lihevhatî dimînin. Jimare tenê ji `func.rs`-a di peldaneka derxistinê de tên standin: heke ew tune be lê pelên din ên hilberandî hîn jî hebin, nexwendbar an ne-analîzkirî bin, hilberandin rasterast têk diçe û ji nû ve jimare nade; tenê jêbirina tevahiya peldaneka derxistinê ji bo jimarekirina nû eşkere ye.

## Pêçandina parametreyên têketinê

Parametreyên karsaziyê hemû li yek cihê tên şîfrevekirin:

- Heke tu parametreya karsaziyê tune be: barê daxwazê vala ye.
- Heke tenê parametreya karsaziyê strukturek be: ew rasterast tê şîfrevekirin.
- Heke tenê parametreya karsaziyê skaler, konteyner, tuple an enumerasyon be, an jî çend parametre hebin: `#[derive(icode::Decode)] struct __<Route><Fn>Args`-a veşartî tê hilberandin.
- `&str` deynkirinê diparêze, ji ber vê yekê struktureya pêçandî xwediyê dema jiyanê dibe; `&[u8]` wekî `Vec<u8>` tê hilanîn û di dema bangkirinê de dîsa tê deynkirin.
- `Option<T>`-ên li dawiyê û li pey hev bi xweber `#[icode(default)]` tên zêdekirin, da ku xerîdarên kevn bikarin wan paşguh bikin.

Her rêç herwiha `Service`-ekê ku `RpcHandler` pêk tîne û avakerekî `service()` ji bo `Router::put` hilberîne.

## Gihîştina cureyan

Skaner bi şopandina `mod`, `use` û `pub use` li ser parametreyên têketinê, nirxên vegerandî, hêmanên herikbar û çewtiyên karsaziyê, girêdanên rê yên di workspace-ê de digire nav xwe û tenê cureyên ku bi rastî digihîjin hilberîne.

- Strukture û enumerasyonên generîk li gorî argumanên cuda yek-cure tên kirin.
- Navên alternatîf ên `type` bi xweber tên vekirin; navên alternatîf ên ku bi `--bigint-type` hatine diyarkirin tu pelan nahilberînin û rasterast şîfrekirin û şîfrevekirina BigInt bi kar tînin.
- `#[icode(skip)]`, `#[icode(default)]` û nirxên rastîn ên `#[icode(default = ...)]` li ser qadan bi heman awayî dikevin schema-yê; `#[icode(default)]`-a tenê li gorî `Default::default()`-a ku dikare bi awayekî statîk bê dubarekirin tê derxistin.
- Her du cureyên `#[icode(...)]` yên asta konteynerê û qadan bi tundî tên analîzkirin; taybetmendiyên nenas û `default = ...` hemû çewtiyê didin.
- Heke `Default` bi destan hatiye nivîsandin, enumerasyon tune be an çend `#[default]` hebin, qadeke `Result` hebe, nirxa xweber ne nirxek rastîn be, piştî qadeke xweber qadeke din a bê nîşana xweber hebe, an cureyên gihîştî `Encode` an `Decode`-ê pêk neynin, hilberandin têk diçe û pel û hejmara rêzê ya çavkanî tê nîşandan.

## Hilberên aliyê pêşîn

Hilberên aliyê pêşîn li gorî `icode.js` tên standardkirin:

- Îfadeyên pêkhatî yên dubare di `_e.js` û `_d.js` de tên derxistin û bi `/*#__PURE__*/` tên nîşankirin; di heman navenda navan de, cureyên bi formatê xêzî yê heman rasterast belavkera yekem a şîfrekirin û şîfrevekirinê ji nû ve derdixin.
- Her cureya bi nav `<Name>E.js` û `<Name>D.js` hilberîne.
- Indeksa qadên struktureyan wekî `export const Name = { field: 0 }` tê derxistin; jimareyên variantên enumerasyonê jî bi heman awayî tên derxistin.
- Her rêç `<route>.js` hilberîne, ku `req` û `stream` ji `--runtime` import dike û jimareya fonksiyonê, şîfrekera parametreyên têketinê, şîfrevekera encamê û şîfrevekera çewtiyê girêdide.
- Daxuyaniyên `ty.d.ts` struktureyên bi nav, tuple-yên bi nav, sabîtên indeksê yên tenê-xwendinê, yekîtiyên enumerasyonê û variantên bi barê pêk tînin.
- Şîroveyên `///` bi heman awayî dikevin JS û `.d.ts`-ê û tên veguherandin bo JSDoc.

## Sînordarî

- `HashMap` û `HashSet` kodkirin û vekodkirina icode nînin; ji kerema xwe `BTreeMap` û `BTreeSet` bi kar bînin.
- Tîpên rekursîf tên redkirin, ji ber ku kodkirin û vekodkirina JS ya hilberandî nikare çerxên xweser temsîl bike.
- Parametreya têketinê ya `&[u8]` di struktureya pakêtker de wekî `Vec<u8>` tê vekodkirin, di dema bangkirinê de jî deyn tê kirin, ji ber ku icode vekodkerê ji bo parçeyên byte-yên deynkirî nîne.
- `Cow` tenê ji bo `str` tê piştgirîkirin; ji bo demjîyên eşkere tenê `'_` destûr e, `'static` û demjîyên bi nav tên redkirin; parametreya têketinê ya deynkirina guhêrbar nayê piştgirîkirin.
- `cfg` û `cfg_attr` nikarin bendên API-yê, qadên strukturê û guhertoyên enum kontrol bikin; hilberîner nikare di xeta fermanê de feature-yên armancê bihesibîne û şaşiyê bi cihê koda çavkaniyê ve dide.
