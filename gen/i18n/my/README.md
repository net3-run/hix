[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![အင်္ဂလိပ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![ရိုးရှင်းတရုတ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API စတက်အတွက် မက်ခရိုမပါဝင်သော စစ်ဆေးခြင်းနှင့် ကုဒ်ထုတ်လုပ်ကိရိယာတစ်ခု။

၎င်းသည် သတ်မှတ်ထားသော ဒိုင်ရက်တိုရီမှ Rust မူလကုဒ်ကို ဖတ်ရှုပြီး ပြည်သူ့အသုံးပြုနိုင်သော async function များမှ ရောက်ရှိနိုင်သည့် ဝါယာဖော်မတ်အမျိုးအစားအားလုံးကို ဖြေရှင်းကာ Rust icode နှင့် ဘိုက်အလိုက် ကိုက်ညီသော browser encode/decode မော်ဂျူးများနှင့်တကွ stable Rust dispatcher ကို ထုတ်ပေးသည်။

## တပ်ဆင်ခြင်း

```sh
cargo install --path gen
```

## အသုံးပြုပုံ

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

ပါရာမီတာများ:

- `<api_dir>`: `mod.rs` သို့မဟုတ် `lib.rs` ပါဝင်သော ဒိုင်ရက်တိုရီ။ ၎င်းအောက်ရှိ ပြည်သူ့အောက်မော်ဂျူးတစ်ခုစီသည် route group တစ်ခုနှင့် ကိုက်ညီသည်။
- `--rs`: `func.rs`၊ `mod.rs` နှင့် route တစ်ခုတစ်လျှင်း dispatcher ဖိုင်များ ထုတ်လွှတ်မည့် ဒိုင်ရက်တိုရီ။
- `--js`: encode/decode မော်ဂျူးများ၊ ကိန်းသေများနှင့် `.d.ts` ကြေညာချက်များ ထုတ်လွှတ်မည့် ဒိုင်ရက်တိုရီ။
- `--runtime`: ဖရန့်အန်းဒ် runtime အတွက် import လမ်းကြောင်း၊ default `./_.js`။
- `--icode-pkg`: ဖရန့်အန်းဒ် icode runtime အတွက် package အမည် သို့မဟုတ် source လမ်းကြောင်း၊ default `@i18n.site/icode`။
- `--bigint-type`: `u64n` သို့မဟုတ် `i64n` BigInt encode/decode သို့ ချိတ်ဆက်မည့် type alias များ။ ကြိမ်နှိမ်ဖြည့်သွင်းနိုင် သို့မဟုတ် ကော်မာဖြင့် ခွဲ၍ ဖြည့်သွင်းနိုင်သည်။

## စစ်ဆေးမှုဆိုင်ရာ သတ်မှတ်ချက်များ

Routes များသည် `api_dir` အောက်ရှိ ပြည်သူ့အောက်မော်ဂျူးများဖြစ်ပြီး မော်ဂျူးတစ်ခုအတွင်းရှိ ပြည်သူ့ `async fn` တစ်ခုစီသည် interface တစ်ခုဖြစ်ကာ parameter အစဉ်လိုက်က wire-format အစဉ်လိုက်ကို သတ်မှတ်သည်။ Route တစ်ခုအောက်ရှိ nested public မော်ဂျူးများသည် ထို route group အတွင်းပင် ဆက်ရှိနေသည်။

Framework parameters များကို frontend signature များထဲမှ ဖယ်ထုတ်ထားသည်:

- `&Ctx`။
- `SetCookie` နှင့် `SetHeader`—၎င်းတို့ထဲမှ တစ်ခုမျှ ပါဝင်ပါက ထို interface ကို response headers ရေးသားသည်ဟု သတ်မှတ်သည်။
- `Ext<T>`—request context မှ ဆွဲယူပြီး `Ext(Rc<T>)` အဖြစ် ပို့ဆောင်သည်။
- `StreamTx<T>`—ထို interface ကို server-side streaming call ဖြစ်ကြောင်း သတ်မှတ်သည်။ entry အမျိုးအစားမှာ `T` ဖြစ်သည်။

အခြား parameters အားလုံးသည် business input parameters များဖြစ်သည်။ Function သည် `hio_api_core::Result<T>` သို့မဟုတ် `hio_api_core::Result<T, E>` ကို ပြန်ပေးပြီး streaming functions များသည် `hio_api_core::Result<()>` သို့မဟုတ် `hio_api_core::Result<(), E>` ကို ပြန်ပေးသည်။ Wire-level `Result<T, E>` input parameters သို့မဟုတ် stream elements များသည် type parameters နှစ်ခုလုံးကို ရှင်းလင်းစွာ ဖော်ပြရမည်ဖြစ်ပြီး `core::result::Result` အဖြစ် ပုံဖော်သည်။

ထုတ်လုပ်ထားသော artifact များ၏ လမ်းကြောင်းများသည် ASCII ဖြစ်ရမည်။ ASCII case folding ပြီးနောက် လမ်းကြောင်းများကို built-in ဖိုင်များနှင့် အချင်းချင်း ထပ်တူမရှိ စစ်ဆေးမည်။ ASCII မဟုတ်သော လမ်းကြောင်းများ သို့မဟုတ် ဆန့်ကျင်မှုများရှိပါက ဖိုင်များကို မရေးသွင်းမီပင် ရပ်တန့်သွားမည်။

## တည်ငြိမ်သော ဖန်ရှင်နံပါတ်ပေးမှု

ထုတ်လုပ်မှုမစမီ ယခင် `Func` enum ကို ဖတ်ယူမည်။ ရှိနေသော variant များသည် ၎င်းတို့၏ နံပါတ်များကို ထိန်းသိမ်းမည်။ ဖျက်ပစ်ထားသော variant များကို `// Variant = Id,` မှတ်ချက်အဖြစ် ထိန်းသိမ်းထားမည်။ variant အသစ်များသည် ယခင်အမြင့်ဆုံးနံပါတ်အလိုက် ဆက်လက်တည်ဆောက်မည်။ နံပါတ်များကို အခြားဖန်ရှင်များအတွက် ပြန်လည်မပေးဘဲ ထားရှိသဖြင့် canary upgrade များအတွင်း ယခင် client များသည် လိုက်ဖက်ညီနေဆဲဖြစ်မည်။ နံပါတ်များကို output directory ရှိ `func.rs` မှသာ ရယူမည်။ အခြားထုတ်လုပ်ထားသော ဖိုင်များ ရှိနေသေးပြီး ၎င်းမရှိသောအခါ၊ ဖတ်မရသောအခါ၊ သို့မဟုတ် parse မရသောအခါ နံပါတ်ပြန်ပေးမည့်အစား ထုတ်လုပ်မှုကို ချက်ချင်းပျက်သွားမည်။ နံပါတ်များကို ပြန်လည်ပေးရန် သတ်မှတ်ထားသော လမ်းကြောင်းမှာ output directory တစ်ခုလုံးကို ဖျက်ပစ်ခြင်းဖြစ်သည်။

## Input parameter များကို wrapper struct တွင် ပြောင်းလဲမှု

Business input parameter များကို တစ်နေရာတည်းတွင် တစ်သမတ်တည်း decode လုပ်မည်-

- Business input parameter များမရှိပါက request payload သည် ဟာသဖြစ်မည်။
- တစ်ခုတည်းသော business input သည် struct ဖြစ်ပါက ၎င်းကို တိုက်ရိုက် decode လုပ်မည်။
- တစ်ခုတည်းသော business input သည် scalar၊ container၊ tuple သို့မဟုတ် enum ဖြစ်သည်၊ သို့မဟုတ် input များ အများအပြားရှိပါက ဖုံးကွယ်ထားသော `#[derive(icode::Decode)] struct __<Route><Fn>Args` ကို ထုတ်လုပ်မည်။
- `&str` borrow များကို ထိန်းသိမ်းထားသဖြင့် wrapper struct တွင် lifetime တစ်ခု ပါရှိမည်။ `&[u8]` ကို `Vec<u8>` အဖြစ် သိမ်းဆည်းပြီး call time တွင် ပြန်လည် borrow လုပ်မည်။
- နောက်ဆုံးတွင် ဆက်တိုက်ရှိသော `Option<T>` field များသည် အလိုအလျောက် `#[icode(default)]` ကို ရရှိမည်ဖြစ်သဖြင့် ယခင် client များက ၎င်းတို့ကို ချန်လှပ်နိုင်မည်။

route တစ်ခုစီတွင် `RpcHandler` ကို အကောင်အထည်ဖော်ထားသော `Service` တစ်ခုနှင့် `Router::put` နှင့် အသုံးပြုရန် `service()` constructor တစ်ခုလည်း ထုတ်လုပ်မည်။

## Type reachability

Scanner သည် input parameter များ၊ return value များ၊ streaming entry များနှင့် business error များအတိုင်း `mod`၊ `use` နှင့် `pub use` များကို လိုက်လံစစ်ဆေးပြီး workspace အတွင်း path dependency များကို အပြည့်အဝဖုံးလွှမ်းကာ တကယ်ရောက်ရှိနိုင်သော type များကိုသာ ထုတ်လုပ်မည်။

- Generic struct များနှင့် enum များကို ၎င်းတို့၏ concrete type argument များအပေါ် အခြေခံ၍ monomorphize လုပ်မည်။
- `type` alias များကို အလိုအလျောက် expand လုပ်မည်။ `--bigint-type` ဖြင့် သတ်မှတ်ထားသော alias များသည် ဖိုင်မထုတ်လုပ်ဘဲ BigInt codec ကို တိုက်ရိုက်အသုံးပြုမည်။
- Field-level `#[icode(skip)]`၊ `#[icode(default)]` နှင့် literal `#[icode(default = ...)]` များကို schema ထဲသို့ sync လုပ်မည်။ `#[icode(default)]` သာရှိသော instance တွင် statically ပြန်လည်ထုတ်လုပ်နိုင်သော `Default::default()` မှသာ ၎င်းကို derive လုပ်မည်။
- Container-level နှင့် field-level `#[icode(...)]` နှစ်မျိုးစလုံးကို တင်းကျပ်စွာ parse လုပ်မည်။ မသိသော attribute များနှင့် `default = ...` များသည် အမြဲတမ်း error ဖြစ်စေမည်။
- `Default` impl ကို လက်ဖြင့်ရေးသားထားခြင်း၊ enum တစ်ခုတွင် `#[default]` မပါရှိခြင်း သို့မဟုတ် အများအပြားပါရှိခြင်း၊ `Result` field တစ်ခု ပါရှိခြင်း၊ default value သည် literal မဟုတ်ခြင်း၊ explicit default မရှိသော field တစ်ခုသည် default field တစ်ခု၏ နောက်တွင် ရှိနေခြင်း၊ သို့မဟုတ် ရောက်ရှိနိုင်သော type တစ်ခုတွင် `Encode`/`Decode` derive များ မပါရှိခြင်းတို့ဖြစ်ပါက source file နှင့် line number ပါဝင်သော မအောင်မြင်မှုကို အစီရင်ခံပါမည်။

## Frontend ထုတ်ရသော files များ

Frontend ထုတ်ရသော files များသည် `icode.js` ကို ကျိန်းစောက်ထားသည်-

- ထပ်တလဲလဲပေါ်လာသော compound expression များကို `_e.js` နှင့် `_d.js` တို့ထဲသို့ ထုတ်ယူထားပြီး `/*#__PURE__*/` ဖြင့် အမှတ်အသားပြုထားသည်။ တူညီသော wire format ရှိပြီး တူညီသော namespace အတွင်းရှိ type များသည် ပထမ codec ကို တိုက်ရိုက် re-export လုပ်သည်။
- နာမည်ရှိ type တစ်ခုစီသည် `<Name>E.js` နှင့် `<Name>D.js` တို့ကို ဖန်တီးသည်။
- Struct field index များကို `export const Name = { field: 0 }` ဟု export လုပ်သည်။ enum variant နံပါတ်များကိုလည်း အလားတူပင် export လုပ်သည်။
- Route တစ်ခုစီသည် `<route>.js` ကို ဖန်တီးပြီး `--runtime` မှ `req` နှင့် `stream` တို့ကို import လုပ်ကာ function number၊ input encoder၊ result decoder နှင့် error decoder တို့ကို binding လုပ်သည်။
- `ty.d.ts` သည် struct named tuple များ၊ read-only index constant များ၊ enum union များနှင့် payload သယ်ဆောင်သော variant များကို ကြေညာသည်။
- `///` doc comment များကို JS နှင့် `.d.ts` တို့ထဲသို့ ဆက်လက်ထည့်သွင်းပြီး JSDoc အဖြစ် ပြောင်းလဲထားသည်။

## ကန့်သတ်ချက်များ

- `HashMap` နှင့် `HashSet` တို့တွင် icode codec မရှိပါ။ အစားထိုးအားဖြင့် `BTreeMap` နှင့် `BTreeSet` တို့ကို အသုံးပြုပါ။
- ဖန်တီးထားသော JS codec သည် cycle များကို ဖော်ပြနိုင်မည်မဟုတ်သောကြောင့် recursive type များကို ငြင်းပယ်သည်။
- `&[u8]` input များကို wrapper struct အတွင်း `Vec<u8>` အဖြစ် decode လုပ်ပြီး call time တွင် ပြန်လည် borrow လုပ်သည်။ အကြောင်းမှာ icode တွင် borrowed byte slice များအတွက် decoder မရှိသောကြောင့် ဖြစ်သည်။
- `Cow` သည် `str` ကိုသာ ထောက်ပံ့သည်။ explicit lifetime တွင် `'_` သာ အသုံးပြုနိုင်ပြီး `'static` နှင့် နာမည်ရှိ lifetime များကို ငြင်းပယ်သည်။ mutable borrow input များကိုလည်း ထောက်ပံ့မည်မဟုတ်ပါ။
- `cfg` နှင့် `cfg_attr` တို့ကို API item များ၊ struct field များ သို့မဟုတ် enum variant များကို ခွဲခြားဖွင့်/ပိတ်ရန် အသုံးပြု၍မရပါ။ generator သည် command line ပေါ်တွင် target feature ကို evaluate မလုပ်နိုင်သောကြောင့် source code ရှိ နေရာနှင့်အတူ error ကို အစီရင်ခံပါမည်။
