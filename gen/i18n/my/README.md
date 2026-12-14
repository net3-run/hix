[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![အင်္ဂလိပ်](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![တရုတ်ဘာသာသေး](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API နည်းပညာစတက်အတွက် မက်ခရိုမသုံး စက်ရွှေ့စစ်ဆေးခြင်းနှင့် ကုဒ်ထုတ်လုပ်ခြင်း ကိရိယာ။

၎င်းသည် သတ်မှတ်ထားသော ဒိုင်ရက်တိုရီများအောက်ရှိ Rust မူရင်းကုဒ်ကို ဖတ်ရှုပြီး၊ အများသုံး အဆက်မပြတ်ဖန်ရှင်များမှ ရောက်ရှိနိုင်သော လိုင်းပုံစံအမျိုးအစားအားလုံးကို ခွဲခြမ်းစိတ်ဖြာကာ တည်ငြိမ်သော Rust ဖြန့်ဝေသူမော်ဂျူးနှင့် Rust icode နှင့် ဘိုက်အဆင့်အတိအကျ ကိုက်ညီသော ဘရောက်ဇာ ကုဒ်ဖွင့်/ကုဒ်ပိတ်မော်ဂျူးများကို ထုတ်လုပ်ပေးသည်။

## တပ်ဆင်ခြင်း

```sh
cargo install --path gen
```

## အသုံးပြုခြင်း

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

ပါရာမီတာများ-

- `<api_dir>`- `mod.rs` သို့မဟုတ် `lib.rs` ပါဝင်သော ဒိုင်ရက်တိုရီ၊ ၎င်းအောက်ရှိ အများသုံး နောက်ခံမော်ဂျူးတစ်ခုစီသည် လမ်းကြောင်းအုပ်စုတစ်ခုနှင့် ကိုက်ညီသည်။
- `--rs`- ထုတ်လုပ်မည့် `func.rs`၊ `mod.rs` နှင့် လမ်းကြောင်းဖြန့်ဝေသူဒိုင်ရက်တိုရီများ။
- `--js`- ထုတ်လုပ်မည့် ကုဒ်ဖွင့်/ကုဒ်ပိတ်မော်ဂျူးများ၊ ကိန်းသေများနှင့် `.d.ts` ကြေညာချက်ဒိုင်ရက်တိုရီ။
- `--runtime`：ရှေ့ဘက် runtime import လမ်းကြောင်း၊ default `./_.js`။
- `--icode-pkg`- ရှေ့ဘက် icode လည်ပတ်ချိန် ပက်ကေ့ချ်အမည် သို့မဟုတ်
- `--bigint-type`：`u64n` သို့မဟုတ် `i64n` BigInt encode/decode သို့ map လုပ်ရမည့် type alias၊ အကြိမ်ကြိမ် pass လုပ်နိုင်သို့မဟုတ် comma ဖြင့် ခွဲနိုင်သည်။

## scan လုပ်နည်း စည်းမျဉ်းများ

route သည် `api_dir` အောက်ရှိ public sub-module ဖြစ်ပြီး၊ module အတွင်းရှိ public `async fn` တစ်ခုစီသည် API endpoint တစ်ခုစီ ဖြစ်ကာ parameter အစဉ်သည် wire format အစဉ်နှင့် တူညီသည်။ route အောက်တွင် nested လုပ်ထားသော public module များသည်လည်း ထို route ခွဲအုပ်တွင်း ပါဝင်သည်။

framework parameter များသည် frontend signature ထဲသို့ မဝင်ပါ：

- `&Ctx`။
- `SetCookie` သို့မဟုတ် `SetHeader` တစ်ခုမျှ ပေါ်လာလျှင် API endpoint ကို response header ငရင်းသည့်အဖြစ် မှတ်သားသည်။
- `Ext<T>`၊ request context မှ ထုတ်ယူပြီး `Ext(Rc<T>)` အဖြစ် pass လုပ်သည်။
- `StreamTx<T>`၊ API endpoint ကို server-side streaming call အဖြစ် မှတ်သားကာ entry type သည် `T` ဖြစ်သည်။

ကျန် parameter များအားလုံးသည် business input parameter များ ဖြစ်သည်။ function သည် `hio_api_core::Result<T>` သို့မဟုတ် `hio_api_core::Result<T, E>` ကို return လုပ်ပြီး၊ streaming function သည် `hio_api_core::Result<()>` သို့မဟုတ် `hio_api_core::Result<(), E>` ကို return လုပ်သည်။ wire-level `Result<T, E>` input parameter သို့မဟုတ် stream element တွင် type parameter နှစ်ခုကို မှတ်ချစွာ ဖော်ပြရမည်ဖြစ်ပြီး၊ `core::result::Result` အဖြစ် render လုပ်ရမည်။

generate လုပ်ရslt output file များ၏ path သည် ASCII ဖြစ်ရမည်။ path များကို ASCII case fold လုပ်ပြီးနောက် built-in files နှင့် အချင်းချင်း duplicate check လုပ်မည်။ ASCII မဟုတ်သော path သို့မဟုတ် conflict များ ရှိပါက file မည်သည့်မှ ငရင်းမီ process ကို ရပ်တန့်မည်။

## function number တည်ငြိမ်မှု

generate လုပ်မီ ယခင် `Func` enum ကို ဖတ်မည်။ ရှိပြီးသား variant များ၏ number ကို ထိန်းသိမ်းထားပြီး၊ ဖျက်ပစ်ထားသော variant များကို `// Variant = Id,` comment ဖြင့် ထိန်းသိမ်းထားမည်။ variant အသစ်များကို သမိုင်းအရ အမြင့်ဆုံး number ၏ နောက်မှ စတင်မည်။ number ကို အခြား function များအတွက် ပြန်မဝေဝေ၊ gray-scale upgrade လုပ်ဆောင်နေစဉ် အဟောင်း client များနှင့်လည်း compat ဖြစ်နေမည်။ number သည် output directory ရှိ `func.rs` မှသာ ရရှိသည်။ ယင်းဖိုင် မရှိသော်လည်း အခြား generated files များ ရှိနေ၊ ဖတ်မရ သို့မဟုတ် parse မရပါက generate လုပ်မှုသည် number ပြန်ဝေမည့်အစား တိုက်ရိုက် fail ဖြစ်မည်။ output directory တစ်ခုလုံးကို ဖျက်ပစ်ခြင်းသာ number ကို ရှင်းလင်းစွာ ပြန်စဖြစ်စေသည်။

## input parameter ပေါင်းထုပ်

business input parameter များကို တစ်နေရာတည်းတွင် decode လုပ်သည်：

- business input parameter မရှိပါက request payload သည် ဖုဇွန်ဖြစ်သည်။
- တစ်ခုတည်းသော business input parameter သည် struct ဖြစ်ပါက ထို struct ကို တိုက်ရိုက် decode လုပ်သည်။
- တစ်ခုတည်းသော business input parameter သည် scalar၊ container၊ tuple သို့မဟုတ် enum ဖြစ်ပါက၊ သို့မဟုတ် input parameter အများအပြား ရှိပါက hidden `#[derive(icode::Decode)] struct __<Route><Fn>Args` ကို generate လုပ်သည်။
- `&str` ကို borrow အဖြစ် ထိန်းသိမ်းထားသဖြင့် wrapper struct တွင် lifetime ပါဝင်လာသည်။ `&[u8]` ကိုမူ `Vec<u8>` ဖြင့် သိမ်းဆည်းပြီး၊ call လုပ်သည့်အခါတွင် ပြန် borrow လုပ်သည်။
- နောက်ဆုံးတွင် ဆက်တိုက်ဖြစ်နေသော `Option<T>` များအား `#[icode(default)]` ကို အလိုအလျောက် ထည့်သွင်းပေးသဖြင့် အဟောင်း client များက ချန်းနိုင်သည်။

route တစ်ခုစီအတွက် `RpcHandler` ကို implement လုပ်ထားသော `Service` နှင့် `Router::put` အတွက် အသုံးပြုရန် `service()` constructor တို့ကိုလည်း generate လုပ်သည်။

## အမျိုးအစား ရောက်နိုင်ခြင်း

scanner သည် input parameter၊ return value၊ streaming entry နှင့် business error များတစ်လျှောက် `mod`၊ `use` နှင့် `pub use` များကို follow လုပ်ပြီး၊ workspace တွင် path dependency များကို အပြည့်အဝ cover လုပ်ကာ တကယ် reach လုပ်နိုင်သော type များကိုသာ generate လုပ်သည်။

- generic struct နှင့် enum များကို concrete type arguments အရ monomorphize လုပ်သည်။
- `type` alias များကို အလိုအလျောက် expand လုပ်သည်။ `--bigint-type` ဖြင့် သတ်မှတ်ထားသော alias များအတွက် file မ generate လုပ်ဘဲ BigInt encode/decode ကို တိုက်ရိုက် အသုံးပြုသည်။
- field ပေါ်ရှိ `#[icode(skip)]`၊ `#[icode(default)]` နှင့် literal `#[icode(default = ...)]` များသည် schema ထဲသို့ တစ်ပြိုင်နက် sync လုပ်သည်။ bare `#[icode(default)]` သည်မူ static အားဖြင့် reproduce လုပ်နိုင်သော `Default::default()` အပေါ်မှသာ ခန့်မှန်းသည်။
- container-level နှင့် field-level `#[icode(...)]` များကို တင်းကျပ်စွာ parse လုပ်ပြီး၊ unknown attribute များနှင့် `default = ...` များအားလုံးတွင် error ပေးသည်။
- hand-written `Default`၊ enum တွင် `#[default]` မရှိခြင်း သို့မဟုတ် အများအပြား ရှိခြင်း၊ `Result` field ရှိခြင်း၊ default value သည် literal မဟုတ်ခြင်း၊ default မသတ်မှတ်ထားသော field တစ်ခုနောက်တွင် default မသတ်မှတ်ထားသော field ဆက်ရှိခြင်း၊ သို့မဟုတ် reachable type တစ်ခုတွင် `Encode`၊ `Decode` derive မရှိခြင်းတို့ ဖြစ်ပေါ်ပါက generate လုပ်မှု fail ဖြစ်ပြီး source file နှင့် line number ကို ဖော်ပြမည်။

## frontend output

frontend output များသည် `icode.js` နှင့် မြှိမ်းနှိုင်းပြီး design လုပ်ထားသည်：

- ထပ်ခါထပ်ခါဖြစ်နေသော compound expression များကို `_e.js` နှင့် `_d.js` ထဲသို့ extract လုပ်ထားပြီး `/*#__PURE__*/` ဖြင့် mark လုပ်သည်။ တစ်ခုတည်းသော namespace အတွင်း wire format တူညီသော type များအတွက် ပထမဆုံး codec ကို တိုက်ရိုက် re-export လုပ်သည်။
- named type တစ်ခုစီအတွက် `<Name>E.js` နှင့် `<Name>D.js` တို့ကို generate လုပ်သည်။
- struct field index ကို `export const Name = { field: 0 }` အဖြစ် export လုပ်သည်။ enum variant number များကိုလည်း အလားတူ export လုပ်သည်။
- route တစ်ခုစီအတွက် `<route>.js` ကို generate လုပ်ပြီး၊ `--runtime` မှ `req` နှင့် `stream` တို့ကို import လုပ်ကာ function number၊ input parameter encoder၊ result decoder နှင့် error decoder တို့ကို bind လုပ်သည်။
- `ty.d.ts` သည် struct named tuple၊ read-only index constant၊ enum union နှင့် payload ပါသော variant များကို declare လုပ်သည်။
- `///` comment များကို JS နှင့် `.d.ts` တို့ထဲသို့ တိုက်ရိုက် pass လုပ်ပြီး JSDoc အဖြစ် convert လုပ်သည်။

## ကန့်သတ်ချက်များ

- `HashMap` နှင့် `HashSet` တို့တွင် icode encode/decode မရှိသဖြင့် `BTreeMap` နှင့် `BTreeSet` သို့ ပြောင်းအသုံးပြုပါ။
- Recursive type များကို ငြင်းပယ်မည်ဖြစ်သည်၊ အကြောင်းမှာ ထုတ်လုပ်ထားသော JS encode/decode သည် cycle များကို ကိုယ်စားပြုနိုင်ခြင်း မရှိသောကြောင့်ဖြစ်သည်။
- `&[u8]` input parameter များသည် wrapper struct တွင် `Vec<u8>` အဖြစ် decode ပြီးနောက် ခေါ်ဆိုသည့်အခါတွင် မှာ borrow ချပါ၊ icode တွင် borrowed byte slice decoder မရှိသောကြောင့်ဖြစ်သည်။
- `Cow` သည် `str` ကိုသာ ထောက်ပံ့သည်။ Explicit lifetime တွင် `'_` ကိုသာ ခွင့်ပြုပြီး `'static` နှင့် named lifetime များကို ငြင်းပယ်မည်ဖြစ်သည်။ Mutable borrow input parameter များကို ထောက်ပံ့မည်မဟုတ်ပါ။
- `cfg` နှင့် `cfg_attr` တို့ဖြင့် API items၊ struct fields နှင့် enum variants များကို gate ထားနိုင်မည်မဟုတ်ပါ။ Generator သည် command line တွင် target feature ကို evaluate လုပ်နိုင်ခြင်း မရှိသဖြင့် source code position ဖြင့် error ပြမည်ဖြစ်သည်။
