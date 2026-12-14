[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![ተቀላፌ ቻይንኛ](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

የhio API የቴክኖሎጂ ስታክ ዜሮ-ማክሮ ስካነር እና የኮድ ማመንጫ መሣሪያ።

በተወሰነ አደራደር ውስጥ ያሉ የRust ምንጭ ፋይሎችን ያነበባል፣ በአደራደሩ ውስጥ ለሚገኙ ሁሉም የሚገኩ የሳንክሩናስ ፋንክሽኖች ይደረሱባቸው የሚችሉ የመስመር ቅርጽ ዓይነቶችን ይተነትናል፣ የረጅም ጊዜ የሚቆዩ የRust ዲስትሪቡተሮችን እና ከRust icode በባይት ደረጃ ጋር የሚስማሙ የዳሳሽና የማስተላለፊያ ሞዱሎችን ያወጣል።

## መጫን

```sh
cargo install --path gen
```

## አጠቃቀም

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

መለኪያዎች፦

- `<api_dir>`፦ `mod.rs` ወይም `lib.rs` የያዘ አደራደር፤ በውስጡ ያሉ ሁሉም የሚገኙ ንዑስ ሞዱሎች በየራሳቸው የመንገድ ስብስብ ይወክላሉ።
- `--rs`፦ የሚወጡት `func.rs`፣ `mod.rs` እና የእያንዳንዱ የመንገድ ዲስትሪቡተር አደራደር።
- `--js`፦ የሚወጡት የማስተላለፊያና የማግለያ ሞዱሎች፣ ቋሚዎች እና `.d.ts` መግለጫ አደራደር።
- `--runtime`፦ የፊት ገጽ የሥራ ጊዜ የማስገባት መንገድ፤ መነሻ እሴት `./_.js`።
- `--icode-pkg`፦ የፊት ገጽ icode የሥራ ጊዜ ፓኬጅ ስም ወይም የምንጭ መንገድ፤ መነሻ እሴት `@i18n.site/icode`።
- `--bigint-type`፦ ወደ `u64n` ወይም `i64n` BigInt ማስተላለፊያና ማግለያ ሊዛመዱ የሚገቡ የዓይነት ስሞች፤ በተደጋጋሚ ሊቀርቡ ወይም በኮማ ሊለያዩ ይችላሉ።

## የስካን ደንብ

መንገዶች በ`api_dir` ውስጥ ያሉ የሚገኙ ንዑስ ሞዱሎች ናቸው፤ በሞዱል ውስጥ ያሉ ሁሉም የሚገኙ `async fn` ኢንተርፌሶች ናቸው፣ የመለኪያዎች ቅደም ተከተልም የመስመር ቅርጽ ቅደም ተከተል ነው። በመንገድ ውስጥ የተዋሃዱ የሚገኙ ሞዱሎችም ወደዚያው የመንገድ ስብስብ ይካተታሉ።

የፍሬምወርክ መለኪያዎች ወደ ፊት ገጽ ፊርማ አይገቡም፦

- `&Ctx`።
- `SetCookie` እና `SetHeader`፤ ከሁለቱ አንዱ ቢታይ ኢንተርፌሱ የመልስ ራስን የሚጽፍ እንደሆነ ይመለከታል።
- `Ext<T>`፤ ከጥያቄው ከንቱ ከተወጣ በኋላ በ`Ext(Rc<T>)` ሆኖ ይላካል።
- `StreamTx<T>`፤ ኢንተርፌሱን የአገልጋይ ወደ ፊት የሚፈሰው ጥሪ እንደሆነ ይመለከታል፣ የአባሉ ዓይነትም `T` ነው።

ሌሎቹ መለኪያዎች ሁሉ የንግድ ግብዓቶች ናቸው። ፋንክሽኑ `hio_api_core::Result<T>` ወይም `hio_api_core::Result<T, E>` ይመልሳል፤ የሚፈሰው ፋንክሽን ደግሞ `hio_api_core::Result<()>` ወይም `hio_api_core::Result<(), E>` ይመልሳል። በመስመር ደረጃ ያሉ `Result<T, E>` ግብዓቶች ወይም የፍሰት አባሎች ሁለቱንም የዓይነት መለኪያዎች በግልጽ ሊገልጹ እና `core::result::Result` እንደሆነ ሊቀርጹ ይገ�

የሞግሎ ውጤቶች መንገድ ASCII መሆን አለበት። መንገዶች በ ASCII ኩራት ፊደል ከተደላቀቀ በኋላ ከላቀ ፋይሎች እና ከራሳቸው ይፈትሃሉ፤ ስሜ-ASCII መንገዶች ወይም ግጭቶች ምንም ፋይል ከመጻጻፍ በፊት ይቆማሉ።

## ጠንካራ ፋንክሽን ቁጥር

ከመፍጠር በፊት የቀዘረው `Func` enum ይነባል። ያሉት variantዎች ቁጥራቸውን ይጠበቃሉ፣ የተሰሩ variantዎች በ `// Variant = Id,` ክብብ ይጠበቃሉ፣ አዳዲስ variantዎች ከታሪክ ውጫዊ ቁጥር በኋላ ይቀጥላሉ። ቁጥር ለሌላ ፋንክሽን አይቀየርም፣ በግራዩዶ ንሱንጡ ጊዜ ጥብብ ክሊየንቶች ተቀባይነት ይኖራቸዋል። ቁጥሮች የሚመጡት ምንጩ ነገር በውጤት ሁጥጣ ውስጥ ባለው `func.rs` ብቻ ነው። እርሱ ከጠፋ ሌሎች ሞግሎ ፋይሎች ግን ከቆዩ፣ ከመነበብ ወይም ከመተርጎም አለመቻል፣ ሞግሎቱ በቀጥታ ይሸራላል እንጂ ቁጥር አይሰጥም፤ ሙሉውን ውጤት ሁጥጣ ማጥፋት ብቻ ግልፅ ቁጥር ማድረስ ነው።

## የኢንፕውት ጠቅቋ

የንግድ ኢንፕውቶች በአንድ ቦታ ተቀራክተው ይተርጎማሉ፦

- የንግድ ኢንፕውት የለም፦ የመጠይቅ ጭነት ባዶ ነው።
- ብቸኛው የንግድ ኢንፕውት struct ነው፦ structውን በቀጥታ ይተርጉሙ።
- ብቸኛው የንግድ ኢንፕውት scalar፣ container፣ tuple ወይም enum ነው፣ ወይም ብዙ ኢንፕውቶች አሉ፦ ተደብቆ የሚታይ `#[derive(icode::Decode)] struct __<Route><Fn>Args` ይፈጠራል።
- `&str` ተከፋፋት ይጠበቃል፣ ስለዚህ ጠቅቋው struct lifetime ይወስዳል፤ `&[u8]` በ `Vec<u8>` ይቀመጣል፣ በጥገና ጊዜ ደግሞ ተከፋፋት ይሆናል።
- በመጨረሻ ቀጣይ ተከላካይ `Option<T>` ግሉቶች `#[icode(default)]` በራስ-ገዢ ይጨምራል፣ ጥብብ ክሊየንቶች ማስወገድ ይችላሉ።

እያንዳንዱ route እንዲሁ `RpcHandler`ን የሚረዳ `Service` እና `Router::put` ለጠቀምቻ `service()` constructor ይፈጥራል።

## የመጋጠሚያ ግኘት

scanner ኢንፕውቶችን፣ መመለሻዎችን፣ stream አባላትን እና የንግድ ስህተቶችን ተከትሎ `mod`፣ `use` እና `pub use`ን ይከተላል፣ በworkspace ውስጥ ያሉ path ንፅህናዎችን ጨምሮ ትክክለኛው ግኝታ ያላቸው መጋጠሚያዎችን ብቻ ይፈጥራል።

- generic structዎች እና enumዎች በተግባር ዝግጅት ይቀየራሉ።
- `type` aliasዎች በራስ-ገዢ ይገጥማሉ፤ `--bigint-type` የሚገልጽ alias ፋይል አይፈጥርም፣ BigInt encode/decodeን በቀጥታ ይጠቀማል።
- በግልብ ላይ ያሉ `#[icode(skip)]`፣ `#[icode(default)]` እና ልዩ `#[icode(default = ...)]` ወደ schema ይተጣጡ፤ ብቻ `#[icode(default)]` በስታቲክ መንገድ ታይቶ የሚሰጥ `Default::default()` ይተርጎማል።
- በcontainer ሆነ ግልብ ደረጃ `#[icode(...)]` ቀስ-ጥር ይተርጎማል፤ ያልተገኙ attributeዎች እና `default = ...` ሁልጊዜ ስህተት ይሰጣሉ።
- እጅ-ጻፊ `Default`፣ enum ቢኖር ወይም ብዙ `#[default]` ያላቸው፣ `Result` ግልብ፣ ዝግጅቱ ልዩ ያልሆነ፣ ዝግጅት ግልብ ከኋላ ዝግጅት ያልባላት ግልብ፣ ወይም ግኝታ ያላቸው መጋጠሚያዎች `Encode`፣ `Decode` derive የሌላቸው፣ ሞግሎቱ ይሸራላል እና የምንጭ ፋይል እና መስመር ቁጥር ይሰጣል።

## የፊት-ገጽ ውጤቶች

የፊት-ገጽ ውጤቶች ከ `icode.js` ጋር ያያማሉ፦

- ድጋፎች ያላቸው compound expressions ወደ `_e.js` እና `_d.js` ይወጣሉ፣ በ `/*#__PURE__*/` ይመዘገቡ፤ በአንድ namespace ውስጥ ተመሳሳይ wire format ያላቸው መጋጠሚያዎች የመጀመሪያውን encoder/decoder በቀጥታ ይጨላሉ።
- እያንዳንዱ ስም ያለው መጋጠሚያ `<Name>E.js` እና `<Name>D.js` ይፈጥራል።
- struct ግልብ indexዎች እንደ `export const Name = { field: 0 }` ይወጣሉ፤ enum variant ቁጥሮች እንዲሁ ይወጣሉ።
- እያንዳንዱ route `<route>.js` ይፈጥራል፣ ከ `--runtime` `req` እና `stream` ያስገባል፣ ፋንክሽን ቁጥር፣ ኢንፕውት encoder፣ ፍጠረ decoder እና ስህተት decoderን ይያይዛል።
- `ty.d.ts` struct ንይር tupleዎችን፣ የአንድ-መነኻኻ index ቋሚዎችን፣ enum unionዎችን እና payload ያላቸው variantዎችን ይገልጻል።
- `///` ክብቦች ወደ JS እና `.d.ts` ያስተላለፋሉ፣ ወደ JSDoc ይቀየራሉ።

## ወሰኮች

- `HashMap` እና `HashSet` የ icode ኢንኮዲንግ/ዲኮዲንግ የላቸውም፤ በምትኩ `BTreeMap` እና `BTreeSet`ን ይጠቀሙ።
- ደጋጋሚ ዓይነቶች ይገደዳሉ፤ ምክንያቱም የሚፈጠረው የ JS ኢንኮዲንግ/ዲኮዲንግ ዑደትን መግለጽ አይችልም።
- `&[u8]` የግብዓት መለኪያዎች በሚያጠቃልል መዋቅር ውስጥ እንደ `Vec<u8>` ይደኮዳሉ፣ በጥሪው ጊዜ ደግሞ በቦሮ ይጠቀሙ፣ ምክንያቱም icode የተወሰዱ ባይት ክፍሎችን የሚደኮድ የላቸውም።
- `Cow` `str`ን ብቻ ይደግፋል፤ ግልጽ የሆኑ የሕይወት ጊዜዎች `'_`ን ብቻ ይፈቅዳሉ፣ `'static` እና ስያሜ ያላቸው የሕይወት ጊዜዎች ይገደዳሉ፤ ተለዋዋጭ የቦሮ ግብዓት መለኪያዎች አይደገፉም።
- `cfg` እና `cfg_attr` የ API አባላትን፣ የመዋቅር ሜዳዎችን እና የኢንሙ ውድገሚያዎችን ማስገደድ አይችሉም፤ ጀነሬተሩ በኮማንድ ላይ የሚፈለገውን ፊቸር ሊያሰላ አይችልም፣ ስለዚህ የሶርስ ኮድ ቦታን ጨምሮ ስህተት ይሰጣል።
