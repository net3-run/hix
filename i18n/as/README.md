# hio_api

hio-ৰ থ্ৰেড-ল’কেল এছিঞ্ৰনাছ ৰানটাইম আৰু [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) কলামাৰ বাইনাৰী ক’ডেকৰ ওপৰত নিৰ্মিত একীকৃত HTTP (HTTP/1.1, HTTP/2, HTTP/3), গতিশীল সাৰ্টিফিকেট কেচিং আৰু ষ্ট্ৰীমিং বেচ-প্ৰচেছিং ফ্ৰেমৱৰ্ক।

সকলো RPC অনুৰোধে সমানভাৱে PUT ব্যৱহাৰ কৰে; ইনপুট, আউটপুট আৰু ব্যৱসায়িক ত্ৰুটি সকলো icode-ৰে এনক’ড কৰা হয়। এটা অনুৰোধেই মাল্টিপ্লেক্সড সমকালীন কল আৰু ছাৰ্ভাৰ-ছাইড ষ্ট্ৰীমিং পুশ সমৰ্থন কৰে; কেৱল কনভেচন-ভিত্তিক, জিৰো-মেক্ৰ’ স্কেনিংৰ জৰিয়তে ইনক্ৰিমেণ্টেল এনাম আৰু ব্ৰাউজাৰ-ছাইড কলিং মডিউল স্বয়ংক্ৰিয়ভাৱে জেনেৰেট কৰা হয়।

## নক্সাৰ লক্ষ্যসমূহ

- একীকৃত মাল্টি-প্ৰ’ট’কল ছাৰ্ভাৰ: HTTP/1.1 ডিফ’ল্টভাৱে উপলব্ধ; আনহাতে TLS, HTTP/2 (সম্পূৰ্ণৰূপে নিজস্ব QUIC) আৰু HTTP/3 ফিচাৰৰ জৰিয়তে প্ৰয়োজন অনুসৰি সক্ৰিয় কৰিব পাৰি, যিয়ে সুসংগত ৰুটিং আৰু ষ্ট্ৰীমিং ৰেছপন্স এবষ্ট্ৰেকচন প্ৰদান কৰে।
- থ্ৰেড-ল’কেল লক-ফ্ৰী স্থাপত্য: hio-ৰ প্ৰতি-ক’ৰ একচেৰি ইভেণ্ট-লুপ মডেল উত্তৰাধিকাৰসূত্ৰে লাভ কৰে; হট পাথসমূহত ক্ৰছ-ক’ৰ লক, এটমিক অপাৰেচন বা ডাইনামিক-ডিছপেচ বক্সিং নাই, আৰু মিডলৱেৰ চেইনটো কম্পাইল সময়তে মন’মৰ্ফাইজ কৰা হয়।
- গ্ৰুপ কৰা বেচ প্ৰচেছিং আৰু মাল্টিপ্লেক্সড ষ্ট্ৰীমিং: ৰুটসমূহত স্বতন্ত্ৰ মিডলৱেৰ মাউণ্ট কৰাৰ সুবিধা দিয়ে। একে ৰুটলৈ একে সময়তে কৰা কলসমূহ এটা PUT-ত সংকুচিত কৰা হয়; ছাৰ্ভাৰে সেইবোৰ সমকালীনভাৱে নিৰ্বাহ কৰি সম্পূৰ্ণ হোৱাৰ ক্ৰম অনুসৰি ফ্ৰেম-সীমাবদ্ধ ষ্ট্ৰীমিংৰ জৰিয়তে পুনৰ লিখে, লগতে এটা কলৰ বাবে নিৰন্তৰ ছাৰ্ভাৰ-ছাইড পুশো সমৰ্থন কৰে।
- ৰাইট-হেড বেৰিয়াৰ প্ৰণালী: ক’ড জেনেৰেটৰে কম্পাইল সময়তে ইণ্টাৰফেচৰ ছিগনেচাৰসমূহ স্কেন কৰি SetCookie বা SetHeader বিচাৰে আৰু RpcHandler::writes_head জেনেৰেট কৰে। ছাৰ্ভাৰে সকলো ৰাইট-হেড কল সম্পূৰ্ণ নোহোৱালৈকে ৰেছপন্স হেডাৰ ফ্লাছ কৰাটো স্থগিত ৰাখে; তাৰ পিছত হেডাৰসমূহ একত্ৰিত কৰি ষ্ট্ৰীমিং আউটপুট পুনৰ আৰম্ভ কৰে।
- এক-ক’ৰ লক-ফ্ৰী গতিশীল সাৰ্টিফিকেট কেচ: SNI অনুসৰি প্ৰয়োজন অনুসৰি লোড হয় আৰু সমকালীন অনুৰোধসমূহ একত্ৰিত কৰে; ৱাইল্ডকাৰ্ড শ্বেয়াৰিং আৰু এক্সপায়াৰী কলবেক সমৰ্থন কৰে। একে কেচ ইনষ্টেন্সে ALPN অনুসৰি ক্ৰমে TCP আৰু QUIC ছাৰ্ভাৰ কনফিগাৰেচন জাৰি কৰে।
- কেৱল কনভেচন-ভিত্তিক, জিৰো-মেক্ৰ’ ক’ড জেনাৰেচন: Rust ছিন্টেক্স পাৰ্ছিং ব্যৱহাৰ কৰি কনভেচন ডাইৰেক্টৰী আৰু পাব্লিক এছিঞ্ৰনাছ ফাংচনসমূহ স্কেন কৰে; কেতিয়াও পুনৰ ব্যৱহাৰ নকৰা ID-সহ ফাংচন এনামেচন আৰু ডিছপেচাৰ এটা ইনক্ৰিমেণ্টেলভাৱে বজাই ৰাখে, আৰু [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js)-ৰ সৈতে সামঞ্জস্যপূৰ্ণ ট্ৰী-শেকেবল JS মডিউল আৰু সম্পূৰ্ণ টাইপ ঘোষণা প্ৰয়োজন অনুসৰি জেনেৰেট কৰে।
- নিৰ্বিঘ্ন স্বয়ংক্ৰিয় বেচিং আৰু CAPTCHA পুনৰ প্ৰয়াস: ব্ৰাউজাৰ ৰানটাইমে প্ৰতি ৰুটৰ বাবে সূক্ষ্ম-কাৰ্যসমূহ স্বয়ংক্ৰিয়ভাৱে বেচত সংযোজন কৰে; ছাৰ্ভাৰ-পক্ষৰ ষ্ট্ৰীমিং কলসমূহ স্বতন্ত্ৰভাৱে প্ৰেৰণ কৰা হয় আৰু বাতিলকৰণ সমৰ্থিত। CAPTCHA ষ্টেটাছ ক'ড ট্ৰিগাৰ হ'লে পপআপসমূহ একত্ৰিত কৰা নহয়—প্ৰতিটো কলক অনুৰোধ হেডাৰৰ জৰিয়তে ঘূৰাই পোৱা সন্দেহপত্ৰসহ পৃথকে পৃথকে পুনৰ প্ৰয়াস কৰা হয়।
- শূন্য-ব্যাঘাত পুনৰাৰম্ভ আৰু সুশৃংখল বন্ধ: ড্ৰেইনিংৰ বাবে ShutdownFlag সংকেত একত্ৰিত কৰা হৈছে, আৰু systemd-ৰ সৈতে সমন্বয় কৰি Linux-ত শূন্য-পেকেট-ক্ষতিযুক্ত হট-ৰিষ্টাৰ্ট প্ৰবাহ প্ৰদান কৰা হয়, যাৰ ভিতৰত TCP স্থানান্তৰণ আৰু DCID এনক'ডিংৰ ভিত্তিত কাৰ্নেল-স্তৰৰ QUIC ৰুটিং অন্তৰ্ভুক্ত।

## মডিউলৰ বিন্যাস

এই ৱৰ্কস্পেচত কেৱল উচ্চ-স্তৰীয় RPC সুটটোহে থাকে:

- core (hio_api_core): icode-ভিত্তিক ষ্ট্ৰীমিং বেচ-প্ৰচেছিং কাৰ্নেল, যিয়ে স্পষ্ট প্ৰতিক্ৰিয়া ফ্ৰেমিং, State ষ্টেটাছ ক'ড, Ctx অনুৰোধ পৰিৱেশ আৰু ধৰ্ম অ্যাক্সেছ, প্ৰতি-বেচ এক্সট্ৰেক্টৰ কেছিং, RpcHandler::writes_head ৰাইট-হেড বেৰিয়াৰ আৰু StreamTx সংজ্ঞায়িত কৰে।
- cookie (hio_api_cookie): ডিভাইছ Cookie মিডলৱেৰ আৰু DeviceId এক্সট্ৰেক্টৰ; এটা i Cookie-ত স্থিৰ-দৈৰ্ঘ্যৰ পৰিচয়কাৰী আৰু জাৰি কৰাৰ তাৰিখ থাকে।
- captcha (hio_api_captcha): Captcha পুনৰ প্ৰয়াসৰ সন্দেহপত্ৰ এক্সট্ৰেক্টৰ, যিয়ে c হেডাৰত থকা আনপেডেড base64url ডিক'ড কৰে।
- gen (hio_api_gen / hio-api-gen): Rust ছিন্টেক্স স্কেনিং আৰু ক'ড-জেনাৰেচনৰ এটা CLI সঁজুলি, যিয়ে clap_args-ৰ জৰিয়তে আৰ্গুমেণ্টসমূহ পাৰ্স কৰে আৰু ক্ৰমবৰ্ধমানভাৱে স্থিৰ Func enum, এটা ছাৰ্ভাৰ-পক্ষ ডিছপেচাৰ, ফ্ৰণ্টএণ্ড ক'ডেক মডিউল আৰু টাইপ ঘোষণা উৎপন্ন কৰে।
- js: ব্ৰাউজাৰ-পক্ষৰ ৰানটাইম _.js, যিয়ে সূক্ষ্ম-কাৰ্যভিত্তিক স্বয়ংক্ৰিয়-সংযোজিত বেচ কিউ, ষ্ট্ৰীমিং ফ্ৰেম পাৰ্সিং, স্বতন্ত্ৰ captcha পুনৰ প্ৰয়াস আৰু ষ্টেটাছ-ক'ড হুক প্ৰদান কৰে।

## বেকএণ্ডৰ ব্যৱহাৰযোগ্যতা

### সম্পূৰ্ণ-পৰম্পৰাভিত্তিক, শূন্য-মেক্ৰ' ইণ্টাৰফেচ সংজ্ঞা

[hpc](https://github.com/i18n-site/hpc)-ৰ ডাইৰেক্টৰী পৰম্পৰা অনুসৰি, ৰুটৰ অধীনস্থ প্ৰকাশিত উপমডিউলসমূহ স্কেন কৰা হয় আৰু সেইবোৰ ৰুট গ্ৰুপৰ সৈতে সংগতিপূৰ্ণ হয়; কোনো উপমডিউলৰ ভিতৰৰ প্ৰকাশিত async ফাংচনসমূহ ব্যৱসায়িক ফাংচনত প্ৰক্ৰিয়াগত-মেক্ৰ' এনটেচনৰ প্ৰয়োজন নোহোৱাকৈ পোনপটীয়াকৈ ইণ্টাৰফেচ হিচাপে প্ৰকাশ কৰা হয়।

উদাহৰণস্বৰূপে, ডাইৰেক্টৰী মেপিংটো তলত দিয়া ধৰণৰ:

- api/mod.rs-ত থকা pub mod pub_api-ক gen::pub_api ৰুটিং মডিউল হিচাপে প্ৰকাশ কৰা হয়
- api/auth.rs-ত থকা pub async fn signin-ক সেই গ্ৰুপৰ অধীনস্থ এটা ইণ্টাৰফেচ হিচাপে প্ৰকাশ কৰা হয়।

ছিন্টেক্স পাৰ্সিংৰ সময়ত পেৰামিটৰসমূহ স্বয়ংক্ৰিয়ভাৱে টাইপ অনুসৰি শ্ৰেণীবদ্ধ কৰা হয়:

- Framework প্ৰিমিটিভ আৰু হেণ্ডলসমূহ, যাৰ ভিতৰত &Ctx, SetCookie, SetHeader আৰু StreamTx অন্তৰ্ভুক্ত, ফ্ৰণ্টএণ্ড পেৰামিটৰ তালিকাত অন্তৰ্ভুক্ত কৰা নহয়।
- এক্সট্ৰেক্টৰসমূহ Ext-ৰ জৰিয়তে সমানভাৱে ঘোষণা কৰা হয়, যেনে Ext(user): Ext<AuthUser>; ব্যৱসায়িক টাইপসমূহে সম্পূৰ্ণ পথ ব্যৱহাৰ কৰে, যেনে Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, যিবোৰ ছাৰ্ভাৰ-ছাইড কন্টেক্স্টে স্বয়ংক্ৰিয়ভাৱে এক্সট্ৰেক্ট কৰে।
- বাকী সকলো পেৰামিটাৰ ঘোষণাৰ ক্ৰম অনুসৰি ফ্ৰণ্ট-এণ্ড কলৰ আৰ্গুমেণ্টসমূহলৈ মেপ কৰা হয়, আৰু সম্পূৰ্ণ পেলডটো icode হিচাপে প্ৰেৰণ কৰা হয়।

উদাহৰণস্বৰূপ ব্যৱসায়িক ফাংচন:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// ইউনেৰি কল: কাষ্টম এৰৰ টাইপৰ প্ৰয়োজন নাথাকিলে দ্বিতীয় জেনেৰিক পেৰামিটাৰটো বাদ দিয়ক।
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// কাষ্টম এক্সট্ৰেক্টৰ আৰু শক্তিশালীভাৱে টাইপ কৰা ব্যৱসায়িক এৰৰ।
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// ৰাইট-হেড ইণ্টাৰফেচ: ছিগনেচাৰত SetCookie বা SetHeader থাকিলে জেনেৰেট কৰা writes_head-ত ইয়াক true হিচাপে চিহ্নিত কৰা হয়
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // অপচিয়নেল চেলেঞ্জ পেলডসহ এটা CAPTCHA ষ্টেটাছ ক'ড ঘূৰাই দিয়ে।
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // ব্যৱসায়িক এৰৰসমূহ ?.-ৰ জৰিয়তে স্বয়ংক্ৰিয়ভাৱে শক্তিশালীভাৱে টাইপ কৰা এৰৰ ফ্ৰেমলৈ ৰূপান্তৰিত হয়।
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// ছাৰ্ভাৰ-ছাইড ষ্ট্ৰীমিং পুশ: StreamTx-ৰ জৰিয়তে নিৰন্তৰভাৱে এণ্ট্ৰীসমূহ নিৰ্গত কৰা হয়।
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // ক্লায়েণ্টে ডিছকনেক্ট কৰিলে send-এ এৰৰ ঘূৰাই দিয়ে; তৎক্ষণাৎ বাহিৰ হৈ আপষ্ট্ৰীম টাস্কটো মুক্ত কৰক।
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### এক্সট্ৰেক্টৰ আৰু ইণ্ট্ৰা-বেচ কেচিং

একেbatchৰ সমকালীন কলসমূহে অনুৰোধ কন্টেক্স্ট Ctx ভাগ কৰে। কাষ্টম এক্সট্ৰেক্টৰে Extract ইমপ্লিমেণ্ট কৰাৰ পাছত সেইটো সেই বেচৰ ভিতৰত থ্ৰেড-ল'কেল কন্টেক্স্টত TypeId-ৰ দ্বাৰা কেচ কৰা হয়, যাৰ ফলত একাধিক সমকালীন ছাব-কলে লগইন ষ্টেট বা ডেটাবেছক বাৰে বাৰে কুৱেৰী কৰাৰ পৰা বিৰত থাকে।

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // বৰ্তমানৰ উপ-কলটো ফ্ৰেমৱৰ্কৰ ষ্টেটাছ ক'ডেৰে পোনপটীয়াকৈ বাতিল কৰক।
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### ৰাইট-হেডাৰ বেৰিয়াৰ আৰু সমকালীন নিৰ্বাহ

HTTP ৰেছপন্সৰ হেডাৰসমূহ প্ৰথম বডি চাংকটো পঠিওৱাৰ আগতে পঠিয়াব লাগিব; অন্যথা ছাৰ্ভাৰে Set-Cookie জাৰি কৰিব নোৱাৰে।

ক'ড জেনেৰেটৰে বিজনেছ ফাংচনৰ ছিগনেচাৰৰ ভিত্তিত RpcHandler::writes_head(&self, func_id: u32) -> bool তৈয়াৰ কৰে; বেচত ৰাইট-হেড কল আছে নে নাই, তাৰ ওপৰত নিৰ্ভৰ কৰি ছাৰ্ভাৰে আউটপুট মোড সলনি কৰে:

- ৰাইট-হেড ইণ্টাৰফেছবিহীন সাধাৰণ বেচৰ ক্ষেত্ৰত, আটাইতকৈ বাহিৰৰ মিডলৱেয়াৰে HTTP ৰেছপন্সৰ হেডাৰ লিখাৰ লগে লগেই সেইবোৰ ফ্লাছ কৰে; উপ-কলসমূহ সমকালীনভাৱে নিৰ্বাহ হয় আৰু সম্পূৰ্ণ হোৱাৰ ক্ৰম অনুসৰি ফ্ৰেমসমূহ পুনৰ লিখে।
- বেচত ৰাইট-হেড ইণ্টাৰফেছ থাকিলে, সকলো উপ-কলে সমকালীনভাৱে আৰম্ভ হয়, কিন্তু HTTP ৰেছপন্সৰ হেডাৰ ফ্লাছ কৰাটো প্ৰতিটো ৰাইট-হেড কল সম্পূৰ্ণ হোৱালৈকে স্থগিত ৰখা হয়; আগতেই সম্পূৰ্ণ হোৱা সাধাৰণ কলৰ ফ্ৰেমসমূহ এটা মেম'ৰি বাফাৰত সংৰক্ষিত থাকে। শেষ ৰাইট-হেড কলটো সম্পূৰ্ণ হ'লে বা আগতেই বন্ধ হ'লে, ৰেছপন্সৰ হেডাৰসমূহ একত্ৰিত কৰি তৎক্ষণাৎ পঠিওৱা হয়, বাফাৰটো খালী কৰা হয় আৰু প্ৰত্যক্ষ ষ্ট্ৰীমিং আউটপুট পুনৰ আৰম্ভ হয়।

### ৰুটিং, মিডলৱেয়াৰ আৰু ষ্টাৰ্টআপ

ৰুটিং চেইন-ভিত্তিক জেনেৰিক অছেম্বলি ব্যৱহাৰ কৰে, সাধাৰণ HTTP ৰুট আৰু গোটোৱা বেচ-প্ৰচেছিং ৰুটৰ সমাবস্থানক সমৰ্থন কৰে; সকলো ৰুট আৰু মিডলৱেয়াৰ কম্পাইল সময়তে ম'ন'মৰ্ফাইজ কৰা হয়, কোনো ডাইনামিক ডিছপেচৰ অতিৰিক্ত খৰচ নাই। লেয়াৰসমূহ নিবন্ধনৰ ক্ৰম অনুসৰি ভিতৰৰ পৰা বাহিৰলৈ আৱৰ্ণ কৰা হয়; পিছত নিবন্ধন কৰা লেয়াৰসমূহ বাহিৰৰ ফালে থাকে আৰু প্ৰথমে অনুৰোধ গ্ৰহণ কৰে।

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // ৰাজহুৱা গোট: ডিভাইছ-আইডেন্টিফায়াৰ Cookie মিডলৱেয়াৰ মাউণ্ট কৰক
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // অনুমোদন গোট: মূল ৰুটত একত্ৰিত কৰাৰ আগতে স্বতন্ত্ৰ মিডলৱেয়াৰ বৈকল্পিকভাৱে সংযুক্ত কৰক
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // নিয়মীয়া HTTP ৰুট।
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // উমৈহতীয়া বাহিৰৰ মিডলৱেয়াৰ।
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // ক্ৰছ-অৰিজন ডিভাইচ কুকীসমূহৰ বাবে ক্ৰেডেন্চিয়েল স্পষ্টভাৱে সচল কৰাটো আবশ্যক
        .with_credential(true)
        // কাপ্চা পুনৰ্থ-শিৰেটৰ বাবে স্পষ্ট অনুমতি-তালিকাভুক্তি প্ৰয়োজন
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0
    টিএলএছ কনফিগাৰেচনৰ সৈতে
    কন্ট্ৰোল-সি সংকেত সামৰিক ক্ষমতাৰ সৈতে
    অপ্লিকেচনটো সেৱা কৰা
    অপেক্ষা কৰা
}
```

অধঃস্থিত hio_srv::Server-এ ড্ৰাইভাৰ-স্পষ্ট প্ৰৱেশ-বিন্দু Server::on(core, addr) আৰু Server::with_listener(listener) প্ৰদান কৰে; h3 সুবিধা সক্ৰিয় হ’লে, with_alt_svc আৰু serve_h3(app, h3_cfg)-এ একে প’ৰ্টত একে সময়ে HTTP/1.1, HTTP/2 আৰু HTTP/3 সেৱা কৰিবলৈ অনুমতি দিয়ে, য’ত একে ৰুটিং, মিডলৱেৰ আৰু শাটডাউন ফ্লেগ ভাগ কৰা হয়।

### মিডলৱেৰ আৰু অনুৰোধ সঁজুলি

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) আৰু [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip)-ৰ পৰা সংক্ষিপ্ত কৰি থ্ৰেড-ল’কেল মিডলৱেৰ আৰু এক্সট্ৰেক্টৰ হিচাপে প্ৰদান কৰা হৈছে। ডিভাইছ কুকি `hio_api_cookie`-এ, সাধাৰণ উদ্দেশ্যৰ HTTP মিডলৱেৰ `hio_srv_mw`-এ, আৰু কেপচা সন্দৰ্ভ `hio_api_captcha`-এ প্ৰদান কৰে:

- CookieI: এটা একক i কুকি ব্যৱহাৰ কৰে, যাৰ মান হৈছে ষোল্ল-বাইটৰ ডিভাইছ পৰিচয়কাৰীৰ লগতে নিৰ্দিষ্ট চাৰি-অক্ষৰৰ জাৰিৰ তাৰিখ; অনুপস্থিত বা বিকৃত হ’লে, যাদৃচ্ছিক বাইট উৎপন্ন কৰি base64url-এনকোডেড ৰূপত প্ৰেৰণ কৰা হয়, য’ত HttpOnly, Secure, Path=/, Partitioned বৈশিষ্ট্য আৰু সৰ্বাধিক চাৰিশ দিনৰ মেয়াদ থাকে।
- স্বয়ংক্ৰিয় নৱীকৰণ: জাৰিৰ তাৰিখে ডিফল্ট ~12-দিনৰ নৱীকৰণ অন্তৰাল অতিক্ৰম কৰিলে বা ভৱিষ্যৎ সময়ত পৰিলে, একে i-ক আপডেট কৰা জাৰিৰ তাৰিখৰ সৈতে পুনৰ জাৰি কৰা হয়; অন্তৰালৰ ভিতৰত অহা অনুৰোধৰ বাবে কোনো প্ৰতিক্ৰিয়া হেডাৰ লিখা নহয়। এজ প্ৰক্সিয়ে প্ৰথম 22টা অক্ষৰক স্থিৰ ৰুটিং কী হিচাপে ব্যৱহাৰ কৰে।
- ড’মেইন নীতি: ডিফল্টত CookieDomain::AUTO_TLD ব্যৱহাৰ কৰে, যিয়ে অনুৰোধৰ Host-ৰ পৰা অন্তিম পাব্লিক-ছাফিক্স লেবেলটো নিষ্কাশন কৰে (with_tld_level-ৰ জৰিয়তে সমন্বয় কৰিব পাৰি); নিৰ্দিষ্ট ড’মেইনৰ বাবে CookieDomain::fixed আৰু বৰ্তমান Host-লৈ সীমাবদ্ধ কৰিবলৈ CookieDomain::HOST_ONLY-ও সমৰ্থিত।
- RealIp: ডিফল্টত প্ৰক্সি হেডাৰক বিশ্বাসযোগ্য বুলি গণ্য নকৰে; .trusted() কৰাৰ পিছত, ক্লায়েণ্টৰ প্ৰকৃত ঠিকানা CF-Connecting-IP, X-Real-IP, X-Forwarded-For-ৰ অগ্ৰাধিকাৰ ক্ৰমত নিৰ্ণয় কৰা হয়; কোনো হেডাৰ মিল নোখোজা বা বিশ্বাসযোগ্যতা সক্ৰিয় নহ’লে পিয়াৰ সংযোগৰ ঠিকানালৈ ফলবেক কৰা হয়।
- CaptchaToken: retry হেডাৰ c-ৰ পৰা base64url-এনকোডেড কেপচা সন্দৰ্ভ পঢ়ি API পৰীক্ষাৰ বাবে কন্টেক্স্টত সন্নিৱিষ্ট কৰে।
- Cors: CorsOrigin::Any, CorsOrigin::Echo, আৰু CorsOrigin::Fixed সমৰ্থন কৰা হয়; স্বয়ংক্ৰিয়ভাৱে OPTIONS প্ৰিফ্লাইট অনুৰোধ আটকাই 204 উত্তৰ দিয়া হয়; ডিফল্টৰ্থামাত কেৱল content-type অনুমোদিত, আৰু captcha header allow_header(hio_api_captcha::CAPTCHA_HEADER)-ৰ জৰিয়তে সংযোজিত কৰা হয়।
- BodyLimit: মিডলৱেৰ পৰ্যায়ত অনুৰোধ বডিৰ বাইট-দৈৰ্ঘ্য সীমা যাচাই কৰা হয় আৰু সীমা অতিক্ৰম হ'লে 413 Payload Too Large উত্তৰ দিয়া হয়।
- TraceLog: সংশ্লিষ্ট Info log লক্ষ্য সক্ৰিয় হ'লে প্ৰতিটো অনুৰোধৰ method, path, status code, peer address আৰু মাইক্ৰ'ছেকেণ্ডত সময়সীমা ৰেকৰ্ড কৰা হয়।

## Wire Protocol আৰু Status Codes

### Request আৰু Response Framing

অনুৰোধৰ method PUT-ত স্থিৰ; বডিটো এটা icode-এনকোড কৰা CallLi:

- id_li: call sequence number-সমূহৰ তালিকা; একে batch-ৰ ভিতৰত sequence number-সমূহ অনন্য।
- func_li: function enum ordinal-সমূহৰ তালিকা
- arg_li: সংশ্লিষ্ট argument-সমূহৰ বাবে icode-এনকোড কৰা byte payload-সমূহৰ তালিকা

উত্তৰত HTTP 200 ঘোষণা কৰা হয়; HTTP/1.1-ৰ Transfer-Encoding: chunked বা HTTP/2 আৰু HTTP/3-ৰ DATA stream-ৰ ভিতৰত স্পষ্ট length-based framing ব্যৱহাৰ কৰা হয়; parsing-টো transport-layer segmentation boundary-ৰ পৰা স্বতন্ত্ৰ:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

একে batch-ৰ ভিতৰত বিভিন্ন call_id-সমূহ প্ৰকৃত সম্পূৰ্ণ হোৱাৰ ক্ৰমতে পুনঃলিখিত কৰা হয়; server-side streaming endpoint-এ একে call_id-ৰ বাবে একাধিক ক্ৰমাগত StreamItem frame প্ৰকাশ কৰে, তাৰ পিছত এটা StreamEnd বা error frame আহে। call_id 0 হ'লে ই batch-level framing error-ৰ সূচনা কৰে, যেনে decode failure, count overflow, বা size limit অতিক্ৰম।

### Status Code সংজ্ঞাসমূহ

অধঃস্থত প্ৰতিনিধিত্বত প্ৰতিটো call status-ৰ বাবে u8 ব্যৱহাৰ কৰা হয়; framework-এ তলৰ অৰ্থ-সমূহ সংৰক্ষণ কৰি ৰাখে:

- Ok: Unary call সফল হৈছে; payload-টো return value-ৰ icode bytes
- StreamItem: একক streaming data item; payload-টো item type-ৰ icode bytes
- StreamEnd: Streaming স্বাভাৱিকভাৱে সম্পূৰ্ণ হৈছে; payload খালী
- Err: Business-layer error ঘূৰাই দিয়া হৈছে; payload-টো endpoint error type-ৰ icode bytes
- Captcha: মানৱ পৰীক্ষা প্ৰয়োজন; payload-টো বৈকল্পিক captcha challenge data
- NeedSignin: সাইন ইন কৰা নাই অথবা session সমাপ্ত হৈছে
- NoPermission: পৰ্যাপ্ত অনুমতি নাই
- RateLimit: Rate limit সক্ৰিয় হৈছে
- MissFunc: Function ordinal বিচাৰি পোৱা নগ'ল অথবা ইয়াক ব্যৱহাৰৰ পৰা আঁতৰাই দিয়া হৈছে
- ArgsInvalid: অনুৰোধ বডি, input argument, বা captcha request header decode কৰাত বিফলতা।
- BatchLimit: প্ৰতি batch-ত call count বা payload size সীমা অতিক্ৰম কৰিছে
- Internal: অপ্ৰত্যাশিত internal server error
- MiddlewareErr: Middleware-এ প্ৰত্যাখ্যান কৰিছে অথবা নিৰ্বাহ কৰাত বিফল হৈছে

### কেপচা পুনৰ প্ৰয়াস পদ্ধতি

একে সময়তে একাধিক সমান্তৰাল উপ-কলে কেপচা সক্ৰিয় কৰিলে, ফ্ৰণ্টএণ্ডে কেপচা প্ৰম্প্টসমূহ একত্ৰিত নকৰে; তাৰ পৰিৱৰ্তে প্ৰতিটো call_id-ৰ বাবে ব্যৱহাৰকাৰীয়ে পঞ্জীয়ন কৰা অসংলগ্ন কেপচা ফাংচন স্বতন্ত্ৰভাৱে আহ্বান কৰে, তাৰ পিছত HTTP অনুৰোধ হেডাৰ `c`-ত base64url প্ৰমাণপত্ৰ সংবলিত এটা একক PUT অনুৰোধ পোনপটীয়াকৈ ছাৰ্ভাৰলৈ পুনৰ পঠিয়ায়।

## কোড উৎপাদন আৰু ক্ৰমবৰ্ধমান বিৱৰ্তন

### স্কেনিং আৰু CLI আৰ্গুমেণ্ট

CLI টুলটোৱে clap_args-ৰ জৰিয়তে আৰ্গুমেণ্টসমূহ বিশ্লেষণ কৰে আৰু নিৰ্দিষ্ট উৎস ডাইৰেক্টৰীৰ অধীনস্থ সাৰ্বজনীন মডিউল আৰু ফাংচনসমূহ স্কেন কৰে:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- স্থানীয় আৰ্গুমেণ্ট: Rust API উৎস ডাইৰেক্টৰীৰ পথ (য’ত mod.rs বা lib.rs থাকে)।
- --rs: উৎপন্ন কৰা Rust enum, ৰুট বাইণ্ডিং আৰু ডিছপেচাৰৰ বাবে আউটপুট ডাইৰেক্টৰী
- --js: উৎপন্ন কৰা ফ্ৰণ্টএণ্ড ক’ডেক, এণ্ডপইণ্ট ফাংচন আৰু টাইপ ঘোষণাৰ বাবে আউটপুট ডাইৰেক্টৰী
- --runtime: উৎপন্ন কোডত ফ্ৰণ্টএণ্ড ৰানটাইমৰ ইম্প’ৰ্ট পথ; ডিফল্টভাৱে ./_.js
- --icode-pkg: উৎপন্ন কোডত icode বেছ ৰানটাইমৰ ইম্প’ৰ্ট পেকেজৰ নাম; ডিফল্টভাৱে @i18n.site/icode।
- --bigint-type: এটা নিৰ্দিষ্ট টাইপ এলিয়াছক BigInt ক’ডেক (u64n বা i64n)-ৰ সৈতে মেলায়; অলপ-বিভাজিত মান বা পুনৰাবৃত্ত ফ্লেগ সমৰ্থন কৰে।

### ক্ৰমবৰ্ধমানভাৱে সুস্থিৰ Enum আৰু আৰ্গুমেণ্ট ষ্ট্ৰাকচাৰ উৎপাদন

প্ৰতিটো স্কেনত প্ৰথমে বিদ্যমান উৎপন্ন ফাইলসমূহ পঢ়ি ফাংচনৰ সম্পূৰ্ণ নাম অনুসৰি নম্বৰ সংৰেখ কৰা হয়; নতুন ফাংচনে পৰৱৰ্তী ক্ৰমিক নম্বৰ লাভ কৰে, মচি পেলোৱা ফাংচনে মন্তব্যৰ প্লেছহোল্ডাৰ হিচাপে নিজৰ নম্বৰ বজাই ৰাখে আৰু সেই নম্বৰ কতিপক্ষেই পুনৰ ব্যৱহাৰ নহয়, আৰু একে নামৰ পুনৰুদ্ধাৰ কৰা ফাংচনে মূল নম্বৰটোৱেই ব্যৱহাৰ কৰি থাকে, যাৰ ফলত গ্ৰে ৰিলিজ আৰু হট ৰিষ্টাৰ্টৰ সময়ত সংস্কৰণসমূহৰ মাজত প্ৰ’ট’কল-সামঞ্জস্য বজাই থাকে:

```rust
// সম্পাদনা নকৰিব, hio_api_gen-এ উৎপন্ন কৰা

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

ব্যৱসায়িক ফাংচনৰ আৰ্গুমেণ্টসমূহৰ ক্ষেত্ৰত (ফ্ৰেমৱৰ্ক পেৰামিটাৰ বাদ দি) স্বয়ংক্ৰিয়ভাৱে তলৰ নিয়মসমূহ প্ৰযোজ্য হয়:

- শূন্যটা ব্যৱসায়িক আৰ্গুমেণ্ট: পোনপটীয়াকৈ এটা খালী পেলোড পঠিয়াব; কোনো ষ্ট্ৰাকচাৰ উৎপন্ন নহয়।
- এটা মাত্ৰ ব্যৱসায়িক আৰ্গুমেণ্ট যি ইতিমধ্যেই এটা কাষ্টম ষ্ট্ৰাকচাৰ: সেই ষ্ট্ৰাকচাৰটো পোনপটীয়াকৈ পুনৰ ব্যৱহাৰ কৰিব।
- একক স্কেলাৰ, কণ্টেইনাৰ বা enum ইনপুট পেৰামিটাৰৰ লগতে বহু-পেৰামিটাৰযুক্ত ফাংচনসমূহে স্বয়ংক্ৰিয়ভাৱে উৎপন্ন ফাইলত এটা গোপন ইনপুট ষ্ট্ৰাকচাৰ সংশ্লেষণ কৰে, যাৰ জৰিয়তে icode মেটাডেটা ট্ৰেইলিং এন’টেচনসমূহ বহন কৰা হয়; ইয়াৰ ফলত পুৰণি-ক্লায়েণ্টৰ সামঞ্জস্য নষ্ট নকৰাকৈ পিছত শেষত ঐচ্ছিক পেৰামিটাৰ যোগ কৰা সহজ হয়।
- যদি কোনো ব্যৱসায়িক ফাংচনে আৰ্গুমেণ্ট &str বা &[u8] হিচাপে গ্ৰহণ কৰে, তেন্তে জেনেৰেট কৰা argument struct-এ স্বয়ংক্ৰিয়ভাৱে lifetime parameter-বোৰ বহন কৰে আৰু zero-copy decoding-ৰ জৰিয়তে request buffer-ৰ পৰা borrow কৰে; অন্তত ক্ৰমাগত Option parameter-বোৰত স্বয়ংক্ৰিয়ভাৱে icode default-value marker যোগ কৰা হয়।

### টাইপ পৌঁছাব পৰা অংশৰ ট্ৰেকিং আৰু বৈধতা পৰীক্ষা

স্কেনাৰে প্ৰতিটো ৰুটেই এক্সপ’জ কৰা root interface type-বোৰৰ পৰা আৰম্ভ কৰি argument, return value, StreamTx item আৰু business error-ৰ মাজেৰে তললৈ অনুসৰণ কৰি module আৰু workspace-জুৰি উল্লেখ কৰা custom struct, enum আৰু type alias-বোৰ ট্ৰেক কৰে:

- interface-ৰ পৰা প্ৰকৃততে পৌঁছাব পৰা টাইপবোৰহে জেনেৰেট কৰা হয়; অন্তৰ্নিহিত private data structure-বোৰ frontend-ৰ দৰ্শন নহয়।
- Generic struct-বোৰ interface type argument অনুসৰি monomorphize কৰা হয়; type alias-বোৰ স্বচ্ছভাৱে resolve কৰা হয়।
- Field-level skip আৰু const default attribute-বোৰ সমন্বয় কৰা হয়; যদি কোনো default value-ত static পক্ষত evaluate কৰিব নোৱাৰা জটিল expression থাকে, তেন্তে scan-time-ত error report কৰা হয়।
- পূৰ্ণ ষাঠি-বিট নিৰ্ভুলতাৰ প্ৰয়োজন হোৱা integer type-বোৰৰ বাবে, --bigint-type-এ নিৰ্দিষ্ট alias-ক BigInt codec-লৈ map কৰি ব্ৰাউজাৰৰ double-precision float-ৰ পৰা precision loss-ৰ পৰা ৰক্ষা কৰে।
- যদি কোনো reachable custom type-ত icode Encode বা Decode derive নাথাকে, তেন্তে scan phase-ত সঠিক file path-সহ error report কৰা হয়।

### JS artifact-ৰ গঠন আৰু comment pass-through

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js)-ৰ static compilation style অনুসৰি, frontend code generation pure Rust-ত কাৰ্যান্বিত কৰা হৈছে, host Node বা Bun runtime-ৰ ওপৰত কোনো dependency নাই:

- Struct আৰু tuple-বোৰে সিহঁতৰ compact positional-array representation বজাই ৰাখে; compile-time-ত বাৰে বাৰে ব্যৱহৃত native combinator-বোৰক shared _e.js আৰু _d.js-লৈ extract কৰা হয়; same-wire-signature type-বোৰ পুনৰ ব্যৱহাৰৰ বাবে স্বয়ংক্ৰিয়ভাৱে re-export কৰা হয়, যাৰ ফলত bundler-এ প্ৰয়োজন অনুসৰি tree-shaking কৰিব পাৰে।
- প্ৰতিটো struct-ৰ সৈতে সমন্বয় কৰি এটা field-index constant object জেনেৰেট কৰা হয়, যিয়ে array destructuring আৰু index constant-ৰ জৰিয়তে name-based field access—দুয়োটাকি সমৰ্থন কৰে, zero object-wrapping overhead ৰে।
- Payload-বিহীন enum-বোৰে named integer constant object জেনেৰেট কৰে; payload-carrying enum-বোৰে discriminated tuple union জেনেৰেট কৰে; business error enum আৰু struct-বোৰ সংশ্লিষ্ট call-ৰ error decoder-ৰ সৈতে স্বয়ংক্ৰিয়ভাৱে bind কৰা হয়।
- প্ৰতিটো interface file-এ ./_.js-ৰ পৰা মৌলিক invocation primitive-বোৰ import কৰে আৰু স্বয়ংক্ৰিয়ভাৱে function ID, input encoder, output decoder আৰু error decoder bind কৰে।
- ইয়ে সমান সময়ে সম্পূৰ্ণ .d.ts ঘোষণা ফাইলো সৃষ্টি কৰে, য'ত TypeScript-ৰ নামযুক্ত টাপল ব্যৱহাৰ কৰি সকলো ফিল্ডৰ নাম, ফিল্ড-ইনডেক্সৰ ধ্ৰুৱক প্ৰকাৰ আৰু enum-ৰ ভেৰিয়েণ্ট সংজ্ঞাসমূহ সংৰক্ষণ কৰা হয়।
- Rust উৎসৰ পৰা doc comment-সমূহ নিষ্কাশন কৰি সেইবোৰ স্বয়ংক্ৰিয়ভাৱে সৃষ্টি কৰা .js আৰু .d.ts ফাইলৰ ফাংচন, পেৰামিটাৰ, struct, ফিল্ড আৰু enum-ৰ ভেৰিয়েণ্টসমূহলৈ পাঠাই দিয়া হয়।

## ফ্ৰণ্টএণ্ড ব্যৱহাৰ-সুবিধা

### ৰানটাইম কনফিগাৰেচন

ফ্ৰণ্টএণ্ড ৰানটাইম ./_.js-এ State, StatusError আৰু তলৰ পৰিৱেশ কনফিগাৰেচন হুকসমূহ এক্সপ'ৰ্ট কৰে:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// API-ৰ মূল ঠিকনা বা ৰুট প্ৰিফিক্স নিৰ্ধাৰণ কৰক
setBase('/api')

// বাচকীয়: বেচৰ সীমা পালন কৰক (ডিফল্ট: প্ৰতি বেচত সৰ্বাধিক 64 টা আইটেম আৰু 256 KiB)।
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// অসমকালীন CAPTCHA পপ-আপ লজিক পঞ্জীয়ন কৰক; প্ৰতিটো ট্ৰিগাৰে ইয়াক পৃথকভাৱে আহ্বান কৰে, একত্ৰিত নকৰে
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// বিশ্বব্যাপী ষ্টেটাছ-কোড হুক পঞ্জীয়ন কৰক; ৰিটাৰ্ন মানটো বাতিল কৰিবলৈ ব্যৱহাৰ কৰিব পাৰি।
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### ব্যৱসায়িক আহ্বান আৰু স্বয়ংক্ৰিয় বেচিং

জেনেৰেট কৰা ফ্ৰণ্টএণ্ড ফাংচনসমূহ সাধাৰণ অসমকালীন ফাংচনৰ দৰেই কাম কৰে; ৰাণটাইমে প্ৰতিটো ৰুটৰ বাবে এটা অপেক্ষমান কিউ ৰাখে আৰু বৈকল্পিক অন্তিম পেৰামিটাৰৰ জৰিয়তে সংকেত আৰু হেডাৰ পাৰ কৰাটো সমৰ্থন কৰে:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// একে ইভেণ্ট লুপৰ ভিতৰত একে ৰুটলৈ কৰা আহ্বানসমূহ মাইক্ৰোটাস্কৰ জৰিয়তে স্বয়ংক্ৰিয়ভাৱে এটা একক PUT-ত একত্ৰিত হয়
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// ফিল্ডসমূহ ডিষ্ট্ৰাকচিং বা ষ্ট্ৰাক্ট-ইণ্ডেক্স কনষ্টেণ্টৰ জৰিয়তে অ্যাক্সেছ কৰিব পাৰি; কোনো অতিৰিক্ত ৱ্ৰাপাৰ অবজেক্ট নাথাকে
const [uid, name] = user
console.log(uid, name, user[User.name])

// শক্তিশালীভাৱে টাইপ কৰা ব্যৱসায়িক ত্ৰুটিসমূহ স্বয়ংক্ৰিয়ভাৱে ডিকোড কৰা হয় আৰু তাৰ পিছত থ্ৰ' কৰা হয়
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('অসঠিক পাসৱৰ্ড')
  }
}

// ছাৰ্ভাৰ-ছাইড ষ্ট্ৰীমিং পুশে AsyncIterable ৰিটাৰ্ন কৰে আৰু AbortSignal-ৰ জৰিয়তে সক্ৰিয় বাতিলকৰণ সমৰ্থন কৰে
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

বেচিং আৰু প্ৰত্যক্ষ প্ৰেৰণ নিয়মসমূহ:

- একে ৰুটৰ ইউনেৰী আহ্বানসমূহ কিউত সংৰক্ষণ কৰা হয়, আৰু প্ৰথম আইটেমত কিউটো গোটেইকৈ ফ্লাছ কৰিবলৈ এটা মাইক্ৰোটাস্ক সূচীবদ্ধ কৰা হয়; কিউত থকা আইটেমৰ সংখ্যা বা এনক'ড
- কেপচা হেডাৰ c বহনকাৰী পুনৰ প্ৰয়াসৰ কল, একক-বেচৰ বাইট সীমা অতিক্ৰম কৰা অতি-বৃহৎ পেল'ড, আৰু ছাৰ্ভাৰ-ছাইড ষ্ট্ৰীমিং কলসমূহে স্বয়ংক্ৰিয়ভাৱে বেচ কিউ অতিক্ৰম কৰি স্বতন্ত্ৰ PUT অনুৰোধ প্ৰেৰণ কৰে; ইয়াৰ ফলত ষ্ট্ৰীমিং অনুৰোধ এটা ফ্ৰণ্টএণ্ডৰ পৰা বাতিল কৰিলে একে বেচৰ চুটি কলসমূহ অনিচ্ছাকৃতভাৱে সংক্ষিপ্ত হোৱাৰ পৰা ৰক্ষা পায়।

## গতিশীল সনদ কেছ

একাধিক ড'মেইনৰ TLS আৰু QUIC পৰিৱেশৰ বাবে, ই সনদ-লোড কৰাৰ এটা চুক্তি আৰু এক-কোৰ লক-মুক্ত কেছ প্ৰদান কৰে:

- বিচ্ছিন্ন সঞ্চয় অভিযোজন: hio_cert_trait::CertLoader-ক Send বাউণ্ডৰ প্ৰয়োজন নহয়, গতিকে অন্তৰ্নিহিত স্তৰে পোনপটীয়াকৈ থ্ৰেড-ল'কেল কানেকচন পুল ৰাখিব পাৰে; load-এ বৈকল্পিক SNI গ্ৰহণ কৰে (SNI অনুপস্থিত থাকিলে CertScope::Default ঘূৰাই দিয়ে) আৰু Exact তথা Wildcard স্ক'প সমৰ্থন কৰে।
- সমকালীন একত্ৰীকৰণ আৰু অপসাৰণ: hio_cert::CertStore-ক প্ৰতি-কোৰ Rc-ৰ জৰিয়তে শ্বেয়াৰ কৰা হয়; একে ড'মেইনৰ বাবে সমকালীন ক'ল্ড ল'ডক টাইমআউট নিয়ন্ত্ৰণসহ এটা একক আপষ্ট্ৰীম ফেচলৈ একত্ৰিত কৰা হয়; S3-FIFO আৰু LRU অপসাৰণ নীতি, শূন্য ফলাফল আৰু ত্ৰুটিৰ বাবে নেগেটিভ কেছিং, আৰু পটভূমিৰ নিয়মিত পৰিষ্কাৰকৰণ সমৰ্থন কৰে।
- ম্যাদোত্তীৰ্ণতা-সুৰক্ষিত অপসাৰণ: ম্যাদোত্তীৰ্ণ সনদ এটা চিনাক্ত কৰা হ'লে, লিফ সনদটোৰ SHA-256 ফিঙ্গাৰপ্ৰিণ্টযুক্ত ExpiredCert এটা CertLoader::remove-লৈ প্ৰেৰণ কৰা হয়; ই সমকালীন নৱীকৰণৰ সময়ত নতুনকৈ জাৰি কৰা সনদ এটা আকস্মিকভাৱে মচি যোৱাৰ পৰা ৰক্ষা কৰে।
- ক্ৰছ-প্ৰ'ট'কল পুনঃব্যৱহাৰ: একে CertStore-এ কনফিগাৰ কৰা ALPN তালিকা অনুসৰি resolve_tcp আৰু resolve_quic-ৰ জৰিয়তে TCP আৰু QUIC ছাৰ্ভাৰ কনফিগাৰেচন তৈয়াৰ কৰি কেছ কৰে, আৰু TLS হেণ্ডশেকৰ সৈতে পোনপটীয়াকৈ একীকৰণৰ বাবে SniResolve ইণ্টাৰফেছ কাৰ্যান্বয়ন কৰে।

## নমনীয় বন্ধকৰণ আৰু শূন্য-ব্যাঘাত পুনৰাৰম্ভ

### বন্ধকৰণ সংকেত আৰু কানেকচন ড্ৰেইনিং

ছাৰ্ভাৰে hio_signal::ShutdownFlag-ৰ জৰিয়তে ইণ্টাৰপ্ট আৰু টাৰ্মিনেচন সংকেতসমূহ নিৰীক্ষণ কৰে (Server::with_shutdown_flag অথবা ফাছেড Server::with_ctrl_c-ৰ জৰিয়তে):

- সংকেত পোৱাৰ লগে লগেই নতুন কানেকচন গ্ৰহণ বন্ধ কৰা হয়, নিষ্ক্ৰিয় দীৰ্ঘস্থায়ী কানেকচনসমূহ জগাই বন্ধ কৰা হয়; একে সময়তে সক্ৰিয় HTTP/2 আৰু HTTP/3 কানেকচনলৈ GOAWAY ফ্ৰেম প্ৰেৰণ কৰি ক্লায়েণ্টসমূহক স্থানান্তৰিত হ'বলৈ অৱগত কৰা হয়।
- drain_timeout উইণ্ড'ত চলি থকা অনুৰোধ আৰু সক্ৰিয় ষ্ট্ৰীমসমূহ স্বাভাৱিকভাৱে সম্পূৰ্ণ হোৱালৈ অপেক্ষা কৰক, তাৰপিছত বাকী সংযোগসমূহ মসৃণভাৱে পুনৰুদ্ধাৰ কৰি টাইমআউট হ'লে প্ৰক্ৰিয়াটো সমাপ্ত কৰক।

### লিনাক্স হট ৰিষ্টাৰ্ট আৰু systemd একীকৰণ

লিনাক্সৰ প্ৰতি-ক'া স্বতন্ত্ৰ ইভেণ্ট-লুপ স্থাপত্যক লক্ষ্য কৰি, hio_restart আৰু hio_quic_dcid একেলগে কাম কৰি শূন্য-পেকেট-ক্ষতিৰ হট ৰিষ্টাৰ্ট অৰ্জন কৰে:

- কিনেল-স্তৰৰ traffic splitting আৰু TCP migration: প্ৰতিটো worker core-এ SO_REUSEPORT-ৰ জৰিয়তে port-ত listen কৰে; Linux-ত KernelRouter-এ এটা shared map সৃষ্টি কৰি এটা BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) সংযুক্ত কৰে। নতুন instance-টো সাজু হোৱাৰ পিছত, active_gen generation-টো সলনি কৰি নতুন connections-ক নতুন process-লৈ route কৰা হয়, আনহাতে net.ipv4.tcp_migrate_req-এ accept-ৰ দ্বাৰা এতিয়াও retrieve নকৰা handshake connections-সমূহ migrate কৰে।
- DCID-based QUIC routing: QUIC server-এ magic version, generation number আৰু worker core ID-ক destination connection identifier DcidRoute-ত encode কৰে। upgrade window-ৰ সময়ত eBPF program-এ long-header handshake packets-ক নতুন generation-লৈ আৰু পুৰণি generation-বহনকাৰী short-header data packets-ক পুৰণি process-ৰ সংশ্লিষ্ট core-লৈ route কৰে; সেই core-এ HTTP/3 GOAWAY জাৰি কৰি client migration-ক নিৰ্দেশ দি সহযোগ কৰে।
- systemd coordination flow: service unit-এ Type=notify mode ব্যৱহাৰ কৰে; SdNotify-এ Ready, Reloading আৰু Stopping state-সমূহ systemd-ক জনায়, আৰু পুৰণি instance-ক drain কৰিবলৈ নিৰ্দেশ দিয়াৰ আগতে Unix domain socket-ৰ জৰিয়তে BPF map file descriptor হস্তান্তৰ কৰে।
- Development machine আৰু restricted environment-ৰ fallback: macOS-ত অথবা CAP_BPF / CAP_NET_ADMIN privilege নথকা environment-ত, system-এ স্বয়ংক্ৰিয়ভাৱে Unix domain socket SCM_RIGHTS (handoff_listener)-ৰ জৰিয়তে listening file descriptor হস্তান্তৰ কৰা পদ্ধতিলৈ degrade কৰে আৰু GOAWAY-ৰ সৈতে সমন্বয় কৰি connection draining সম্পূৰ্ণ কৰে।

## এই Workspace-টো Build কৰা

crates-সমূহে registry-ৰ `version`-ৰ কাষত `path` requirement-ৰ জৰিয়তে runtime-ৰ ওপৰত নিৰ্ভৰ কৰে, সেয়ে [hio](https://atomgit.com/net3/hio)-ৰ এটা checkout এই repository-ৰ কাষত থাকিব লাগিব। `cargo publish`-এ path-টো আঁতৰাই version requirement-টো ৰাখে, ফলত local layout-এ release-টো সলনি নকৰে।
