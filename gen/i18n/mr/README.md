[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![सरल चीनी](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API तंत्रज्ञान-स्टॅकसाठी शून्य-मॅक्रो स्कॅनिंग व कोड जनरेशन टूल.

तो पुरवठ्यानुसार निर्देशकाखालील Rust स्रोत कोड वाचतो, जाहिरासिद्ध async फंक्शन्सपासून पोहोचता येणारे सर्व वायर-फॉर्मॅट प्रकार विश्लेषित करतो, स्थिर Rust डिस्पॅचर निष्कासित करतो, तसेच Rust icode च्या बाइट-स्तरावर जुळणाऱ्या ब्राउझर codec मॉड्यूल्स तयार करतो.

## स्थापना

```sh
cargo install --path gen
```

## वापर

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

पॅरामीटर्स:

- `<api_dir>`: `mod.rs` किंवा `lib.rs` असलेला निर्देशक, त्याखालील प्रत्येक जाहिरासिद्ध उपमॉड्यूल एका रूट गटाशी संबंधित.
- `--rs`: `func.rs`, `mod.rs` व प्रत्येक रूट डिस्पॅचर निर्देशकाची उत्पादने.
- `--js`: codec मॉड्यूल्स, स्थिरांक व `.d.ts` घोषणा निर्देशकाची उत्पादने.
- `--runtime`: फ्रंटएंड runtime साठी आयात मार्ग, मूळ `./_.js`.
- `--icode-pkg`: फ्रंटएंड icode runtime साठी पॅक नाव किंवा स्रोत कोड मार्ग, मूळ `@i18n.site/icode`.
- `--bigint-type`: `u64n` किंवा `i64n` BigInt codec ला मापता याच्य़ा प्रकाराची उप-नावे; पर्यायवार पुनरावृत्ती किंवा comma-वर्गीत करता येते.

## स्कॅनिंग पुरवठे

रूट्स हे `api_dir` खालील जाहिरासिद्ध उपमॉड्यूल्स आहेत; मॉड्यूलमधील प्रत्येक जाहिरासिद्ध `async fn` हे एक इंटरफेस असून, पॅरामीटर वृत्ती ही वायर-फॉर्मॅट वृत्ती आहे. रूटखालील घाटलेले जाहिरासिद्ध मॉड्यूल्स त्याच रूट गटात सामील होतात.

फ्रेमवर्क पॅरामीटर्स फ्रंटएंड signature मध्ये जातात नाहीत:

- `&Ctx`.
- `SetCookie` आणि `SetHeader` — यांपैकी कोणीही दिसल्यास इंटरफेसला response header लिहिणारे म्हणून चिन्हांकित केले जाते.
- `Ext<T>`, request context मधून काढून `Ext(Rc<T>)` म्हणून दिला जातो.
- `StreamTx<T>`, इंटरफेसला सर्व्हर-साइड streaming कॉल म्हणून चिन्हांकित करते; entry प्रकार `T` असतो.

उरलेले सर्व पॅरामीटर्स व्यवसाय input parameters आहेत. फंक्शन `hio_api_core::Result<T>` किंवा `hio_api_core::Result<T, E>` परत करतो; streaming फंक्शन `hio_api_core::Result<()>` किंवा `hio_api_core::Result<(), E>` परत करतो. वायर-स्तरावरील `Result<T, E>` input किंवा streaming element साठी दोन्ही प्रकार-पॅरामीटर्स स्पष्ट लिहिणे आवश्यक असून, ते `core::result::Result` म्हणून render होतात.

जनित उत्पादनांचे मार्ग ASCII असले पाहिजेत. मार्ग ASCII upper/lower case fold केल्यावर built-in फाईल्स व परस्परांशी जुळणी केली जाते; non-ASCII मार्ग किंवा टक्कर ही कोणतेही फाईल लिहिण्यापूर्वी थांबवतात.

## स्थिर फंक्शन क्रमांक

जनरेशनपूर्वी मागील `Func` enum वाचले जाते. आधीच्या variants चे क्रमांक राखले जातात; काढून टाकलेले variants `// Variant = Id,` comment म्हणून राखले जातात; नवीन variants मागील सर्वाधिक क्रमांकानंतर शृंखलाबद्ध होतात. क्रमांक इतर फंक्शन्सना देण्यात येत नाहीत; canary upgrade दरम्यान जुने clients आधीप्रमाणेच संगत राहतात. क्रमांक फक्त output director मधील `func.rs` मधून येतात: तो गहाळ असून इतर जनित फाईल्स अजून आहेत, वाचण्यायोग्य नाहीत किंवा parse होत नाहीत, तेव्हा जनरेशन थेट चुकीत जाते, रीडायनिंग करत नाही; संपूर्ण output director काढून टाकणे हेच स्पष्ट renumbering आहे.

## input parameters ambal

व्यवसाय input parameters एकत्रितपणे एका जागी decode होतात:

- व्यवसाय input parameters नाहीत: request payload रिकामा.
- एकमेव व्यवसाय input parameter एक struct आहे: त्या struct ला थेट decode केले जाते.
- एकमेव व्यवसाय input parameter एक scalar, container, tuple किंवा enum आहे, किंवा अनेक input parameters आहेत: लपलेले `#[derive(icode::Decode)] struct __<Route><Fn>Args` तयार केले जाते.
- `&str` loan राखतो, त्यामुळे ambal struct ला lifetime असतो; `&[u8]` ला `Vec<u8>` मध्ये साठवले जाते, call करता loan करून वापरले जाते.
- शेवटी सलग `Option<T>` ला आपोआप `#[icode(default)]` जोडले जाते; जुन्या clients ने ते skip करू शकतात.

प्रत्येक route साठी `RpcHandler` implement करणारा `Service` व `Router::put` साठी वापरण्याचा `service()` constructor तयार केले जाते.

## प्रकार उपलब्धता

स्कॅनर input parameters, return values, streaming items व व्यवसाय त्रुटींमधून `mod`, `use` आणि `pub use` follow करते; संबंधित workspace मधील path dependencies कव्हर करून फक्त खरोखर reachable types तयार करते.

- generic structs व enums concrete type arguments नुसार monomorphize होतात.
- `type` aliases आपोआप expand होतात; `--bigint-type` ने नमोदवलेली alias फाईल तयार करत नाहीत, थेट BigInt codec वापरली जाते.
- फील्डवरील `#[icode(skip)]`, `#[icode(default)]` व literal `#[icode(default = ...)]` schema मध्ये sync होतात; naked `#[icode(default)]` फक्त static-द्वारे reproduce होणारे `Default::default()` नुसार derive होते.
- container-स्तर व field-स्तरावरील `#[icode(...)]` दोन्ही कडून parse होतात; unknown attributes व `default = ...` नेहमी error दाखवतात.
- हस्तलेखित `Default`, enum मध्ये `#[default]` कम किंवा जास्त असणे, `Result` field, default मूल्याला literal नसणे, default field नंतर default नमोदवलेले नसलेले field असणे, किंवा reachable type मध्ये `Encode`, `Decode` derive नसणे — यापैकी कोणतेही असेल तर जनरेशन अपयशी ठरते व source फाईल व line number देते.

## फ्रंटएंड उत्पादने

फ्रंटएंड उत्पादने `icode.js` कडे संदर्भित:

- दुहेरी complex expressions `_e.js` व `_d.js` मध्ये extract केले जातात, `/*#__PURE__*/` ने चिन्हांकित; समान namespace मध्ये वायर-फॉर्मॅट जुळणाऱ्या types थेट पहिला codec re-export केले जाते.
- प्रत्येक named type साठी `<Name>E.js` व `<Name>D.js` तयार होतात.
- struct field indexes `export const Name = { field: 0 }` म्हणून export होतात; enum variant क्रमांक देखील export होतात.
- प्रत्येक route साठी `<route>.js` तयार होते, `--runtime` मधून `req` व `stream` import करून, फंक्शन क्रमांक, input encoder, result decoder व error decoder bind होतात.
- `ty.d.ts` structs साठी named tuples, read-only index constants, enum unions व payload-सह variants घोषित करते.
- `///` comments JS व `.d.ts` मध्ये पास होतात, JSDoc मध्ये रूपांतरित होतात.

## मर्यादा

- `HashMap` आणि `HashSet` यांसाठी icode कोडिंग-डिकोडिंग उपलब्ध नाही; त्याऐवजी `BTreeMap` आणि `BTreeSet` वापरा.
- पुनरावर्ती प्रकार नाकारले जातील, कारण तयार केलेल्या JS कोडिंग-डिकोडिंगमध्ये चक्रीय संदर्भ व्यक्त करता येत नाही.
- पॅकेज्ड स्ट्रक्चरमध्ये `&[u8]` इनपुट पॅरामीटर `Vec<u8>` म्हणून डिकोड केला जातो आणि कॉल करताना त्याचे उधार घेतले जाते, कारण icode मध्ये उधार बाइट स्लाइस डिकोडर नाही.
- `Cow` केवळ `str` साठी समर्थित आहे; स्पष्ट लائفटाइममध्ये केवळ `'_` परवानगी आहे, तर `'static` आणि नामित लائفटाइम नाकारले जातील; बदलण्यायोग्य उधार इनपुट पॅरामीटर समर्थित नाही.
- `cfg` आणि `cfg_attr` ने API घटक, स्ट्रक्चर फील्ड किंवा एन्युम व्हेरिएंट गेट करता येत नाहीत; जनरेटर कमांड-लाइनवर लक्ष्य feature चे मूल्यांकन करू शकत नाही आणि सोर्स-कोड स्थानासह त्रुटी देतो.
