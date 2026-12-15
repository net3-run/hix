[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API स्टैक के लिए एक ज़ीरो-मैक्रो स्कैनिंग और कोड जनरेशन टूल।

यह एक पारंपरिक डायरेक्टरी से Rust सोर्स कोड पढ़ता है, सार्वजनिक async फ़ंक्शन से पहुँचने योग्य सभी वायर-फ़ॉर्मेट प्रकारों का समाधान करता है, और एक स्थिर Rust डिस्पैचर के साथ-साथ ब्राउज़र एन्कोड/डिकोड मॉड्यूल आउटपुट करता है जो Rust icode के साथ बाइट-संगत हैं।

## इंस्टॉलेशन

```sh
cargo install --path gen
```

## उपयोग

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

पैरामीटर:

- `<api_dir>`: वह डायरेक्टरी जिसमें `mod.rs` या `lib.rs` हो; इसके तहत प्रत्येक सार्वजनिक सब-मॉड्यूल एक रूट समूह के लिए मैप होता है।
- `--rs`: `func.rs`, `mod.rs`, और प्रति-रूट डिस्पैचर फ़ाइलों के लिए आउटपुट डायरेक्टरी।
- `--js`: एन्कोड/डिकोड मॉड्यूल, स्थिरांक, और `.d.ts` घोषणाओं के लिए आउटपुट डायरेक्टरी।
- `--runtime`: फ्रंटएंड रनटाइम के लिए इम्पोर्ट पाथ, डिफ़ॉल्ट `./_.js`।
- `--icode-pkg`: फ्रंटएंड icode रनटाइम के लिए पैकेज नाम या सोर्स पाथ, डिफ़ॉल्ट `@i18n.site/icode`।
- `--bigint-type`: `u64n` या `i64n` BigInt एन्कोड/डिकोड से मैप करने के लिए टाइप एलियास; इसे बार-बार या अल्पविराम-पृथक्कृत रूप में पास किया जा सकता है।

## स्कैनिंग परंपराएँ

रूट `api_dir` के तहत सार्वजनिक सब-मॉड्यूल होते हैं; एक मॉड्यूल के भीतर प्रत्येक सार्वजनिक `async fn` एक इंटरफ़ेस है, और पैरामीटर का क्रम वायर-फ़ॉर्मेट क्रम को परिभाषित करता है। किसी रूट के तहत नेस्टेड सार्वजनिक मॉड्यूल उसी रूट समूह में रहते हैं।

फ्रेमवर्क पैरामीटर को फ्रंटएंड सिग्नेचर से बाहर रखा जाता है:

- `&Ctx`।
- `SetCookie` और `SetHeader`—यदि इनमें से कोई भी दिखाई देता है, तो इंटरफ़ेस को रिस्पॉन्स हेडर लिखने वाला माना जाता है।
- `Ext<T>`—रिक्वेस्ट कॉन्टेक्स्ट से निकाला जाता है और `Ext(Rc<T>)` के रूप में पास किया जाता है।
- `StreamTx<T>`—इंटरफ़ेस को सर्वर-साइड स्ट्रीमिंग कॉल के रूप में चिह्नित करता है; एंट्री टाइप `T` है।

अन्य सभी पैरामीटर व्यावसायिक इनपुट पैरामीटर हैं। फ़ंक्शन `hio_api_core::Result<T>` या `hio_api_core::Result<T, E>` लौटाता है; स्ट्रीमिंग फ़ंक्शन `hio_api_core::Result<()>` या `hio_api_core::Result<(), E>` लौटाते हैं। वायर-स्तरीय `Result<T, E>` इनपुट पैरामीटर या स्ट्रीम तत्वों को स्पष्ट रूप से दोनों टाइप पैरामीटर निर्दिष्ट करने होंगे और उन्हें `core::result::Result` के रूप में रेंडर किया जाता है।

निर्मित आर्टिफैक्ट्स के पथ ASCII होने चाहिए। ASCII केस फोल्डिंग के बाद, पथों की डुप्लीकेट जाँच built-in फाइलों और एक-दूसरे के विरुद्ध की जाती है; non-ASCII पथ या टकराव किसी भी फाइल के लिखे जाने से पहले प्रक्रिया को रोक देते हैं।

## स्थिर फ़ंक्शन नंबरिंग

जनरेशन से पहले, पिछली `Func` enum को पढ़ा जाता है। मौजूदा variants अपने नंबर बनाए रखते हैं; हटाए गए variants `// Variant = Id,` कमेंट्स के रूप में संरक्षित रहते हैं; नए variants सर्वाधिक ऐतिहासिक नंबर के बाद जारी होते हैं। नंबरों को कभी भी अन्य फ़ंक्शन को पुनर्निर्दिष्ट नहीं किया जाता, इसलिए canary अपग्रेड के दौरान पुराने clients संगत रहते हैं। नंबर केवल output डायरेक्टरी में `func.rs` से प्राप्त होते हैं: यदि यह अनुपस्थित हो而其他 generated files अभी भी मौजूद हैं, unreadable हैं, या unparsable हैं, तो जनरेशन तुरंत विफल हो जाता है, renumbering नहीं; पूरे output डायरेक्टरी को हटाना ही renumber करने का स्पष्ट तरीका है।

## इनपुट पैरामीटर रैपिंग

बिज़नेस इनपुट पैरामीटर एक ही बिंदु पर एकसमान रूप से decode किए जाते हैं:

- कोई बिज़नेस इनपुट पैरामीटर नहीं: request payload खाली है।
- एकमात्र बिज़नेस इनपुट एक struct है: struct को सीधे decode किया जाता है।
- एकमात्र बिज़नेस इनपुट एक scalar, container, tuple या enum है, या multiple inputs हैं: एक hidden `#[derive(icode::Decode)] struct __<Route><Fn>Args` generated किया जाता है।
- `&str` borrows संरक्षित रहते हैं, इसलिए wrapper struct में एक lifetime होता है; `&[u8]` को `Vec<u8>` के रूप में store किया जाता है और call के समय re-borrow किया जाता है।
- Trailing consecutive `Option<T>` fields को स्वतः `#[icode(default)]` प्राप्त होता है, ताकि पुराने clients उन्हें omit कर सकें।

प्रत्येक route `RpcHandler` implement करने वाला एक `Service` और `Router::put` के उपयोग के लिए एक `service()` constructor भी generate करता है।

## Type reachability

स्कैनर input parameters, return values, streaming entries, और business errors के साथ `mod`, `use`, और `pub use` को trace करता है, workspace के भीतर path dependencies को कवर करता है, और केवल वास्तव में reachable types generate करता है।

- Generic structs और enums को उनके concrete type arguments के आधार पर monomorphized किया जाता है।
- `type` aliases स्वतः expand किए जाते हैं; `--bigint-type` द्वारा निर्दिष्ट aliases फाइलें generate नहीं करते और सीधे BigInt codec उपयोग करते हैं।
- Field-level `#[icode(skip)]`, `#[icode(default)]`, और literal `#[icode(default = ...)]` को schema में sync किया जाता है; एक बंदा `#[icode(default)]` केवल उस `Default::default()` से derive होता है जिसे statically reproduce किया जा सकता है।
- Container-level और field-level `#[icode(...)]` दोनों ही strictly parse किए जाते हैं; अज्ञात attributes और `default = ...` हमेशा errors उत्पन्न करते हैं।
- जब कोई `Default` impl हाथ से लिखा जाता है, किसी enum में `#[default]` नहीं होता या उसमें एक से अधिक होते हैं, कोई `Result` फ़ील्ड मौजूद होता है, डिफ़ॉल्ट मान कोई literal नहीं होता, किसी default field के बाद बिना स्पष्ट default वाला field आता है, या किसी reachable type में `Encode`/`Decode` derives नहीं होते, तो source file और line number के साथ generation fails हो जाती है।

## Frontend आर्टिफैक्ट्स

Frontend आर्टिफैक्ट्स `icode.js` की नकल करते हैं:

- दोहराए गए compound expressions को `_e.js` और `_d.js` में extract किया जाता है और उन्हें `/*#__PURE__*/` से mark किया जाता है; एक ही namespace में समान wire format वाले types पहले codec को सीधे re-export करते हैं।
- प्रत्येक named type `<Name>E.js` और `<Name>D.js` generate करता है।
- Struct field indices को `export const Name = { field: 0 }` के रूप में export किया जाता है; enum variant numbers को भी इसी तरह export किया जाता है।
- प्रत्येक route `<route>.js` generate करता है, जो `--runtime` से `req` और `stream` को import करता है और function number, input encoder, result decoder तथा error decoder को bind करता है।
- `ty.d.ts` में struct named tuples, read-only index constants, enum unions तथा payload-carrying variants की घोषणा की जाती है।
- `///` doc comments को JS और `.d.ts` तक carry किया जाता है और उन्हें JSDoc में convert कर दिया जाता है।

## सीमाएँ

- `HashMap` और `HashSet` के लिए कोई icode codec नहीं है; इसके बजाय `BTreeMap` और `BTreeSet` का उपयोग करें।
- Recursive types को reject कर दिया जाता है क्योंकि generated JS codec cycles को express नहीं कर सकता।
- `&[u8]` inputs को wrapper struct में `Vec<u8>` के रूप में decode किया जाता है और call time पर फिर से borrow किया जाता है, क्योंकि icode में borrowed byte slices के लिए कोई decoder नहीं है।
- `Cow` केवल `str` को support करता है; explicit lifetimes में केवल `'_` की अनुमति है, जबकि `'static` और named lifetimes को reject कर दिया जाता है; mutable borrow inputs support नहीं किए जाते।
- `cfg` और `cfg_attr` का उपयोग API items, struct fields या enum variants को gate करने के लिए नहीं किया जा सकता; generator command line पर target feature का evaluate नहीं कर सकता और source code location के साथ error report करेगा।
