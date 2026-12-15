# hio_api

hio ၏ thread-local async runtime နှင့် [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) columnar binary codec ပေါ်တွင် တည်ဆောက်ထားသော စုစည်းထားသည့် HTTP (HTTP/1.1, HTTP/2, HTTP/3)၊ dynamic certificate caching နှင့် streaming batch-processing framework ဖြစ်သည်။

RPC request အားလုံးသည် PUT ကို တစ်သမတ်တည်း အသုံးပြုသည်။ input၊ output နှင့် business error အားလုံးကို icode ဖြင့် encode လုပ်ထားသည်။ request တစ်ခုတည်းသည် multiplexed concurrent invocation နှင့် server-side streaming push ကို ထောက်ပံ့ပေးပြီး incremental enum နှင့် browser-side calling module ကို pure convention-based၊ zero-macro scanning ဖြင့် အလိုအလျောက် generate လုပ်ပေးသည်။

## ဒီဇိုင်းရည်မှန်းချက်များ

- စုစည်းထားသည့် multi-protocol server: HTTP/1.1 ကို default အနေဖြင့် ပံ့ပိုးပေးပြီး TLS၊ HTTP/2 (အပြည့်အဝ ကိုယ်တိုင်တည်ဆောက်ထားသော QUIC) နှင့် HTTP/3 တို့ကို feature များမှတစ်ဆင့် လိုအပ်သည့်အခါ အသုံးပြုနိုင်စေကာ တစ်သမတ်တည်းဖြစ်သော routing နှင့် streaming response abstraction ကို ဖော်ထုတ်ပေးသည်။
- Thread-local lock-free ဗိသုကာ: hio ၏ per-core exclusive event-loop model ကို အမွေဆက်ခံထားသည်။ hot path များတွင် cross-core lock၊ atomic operation သို့မဟုတ် dynamic-dispatch boxing များ မထည့်သွင်းဘဲ middleware chain ကို compile time တွင် monomorphize လုပ်ထားသည်။
- အုပ်စုဖွဲ့ batch processing နှင့် multiplexed streaming: route များပေါ်တွင် သီးခြား middleware များ mount လုပ်နိုင်သည်။ တူညီသော route သို့ တစ်ပြိုင်နက်ခေါ်ဆိုမှုများကို PUT တစ်ခုတည်းအဖြစ် စုစည်းပြီး server သည် ၎င်းတို့ကို တစ်ပြိုင်နက် execute လုပ်ကာ ပြီးဆုံးသည့်အစီအစဉ်အတိုင်း explicit frame-delimited streaming ဖြင့် ပြန်ရေးသားပေးသည်။ ထို့အပြင် တစ်ခေါက်ခေါ်ဆိုမှုတစ်ခုအတွက် ဆက်တိုက် server-side push များကိုလည်း ထောက်ပံ့ပေးသည်။
- Write-head barrier mechanism: code generator သည် compile time တွင် interface signature များကို SetCookie သို့မဟုတ် SetHeader ရှိမရှိ scan လုပ်ပြီး RpcHandler::writes_head ကို generate လုပ်သည်။ server သည် write-head call အားလုံး ပြီးဆုံးသည်အထိ response header များ flush လုပ်ခြင်းကို ရွှေ့ဆိုင်းထားပြီးနောက် header များကို ပေါင်းစပ်ကာ streaming output ကို ပြန်လည်ဆက်လက်ပေးသည်။
- Single-core lock-free dynamic certificate cache: SNI အရ လိုအပ်သည့်အခါ load လုပ်ပြီး concurrent request များကို coalesce လုပ်ပေးကာ wildcard sharing နှင့် expiry callback များကို ထောက်ပံ့ပေးသည်။ cache instance တစ်ခုတည်းသည် ALPN အပေါ်အခြေခံ၍ TCP နှင့် QUIC server configuration များကို သီးခြားစီ ထုတ်ပေးသည်။
- Pure-convention၊ zero-macro code generation: Rust syntax parsing ကို အသုံးပြု၍ convention directory နှင့် public async function များကို scan လုပ်ပြီး မည်သည့်အခါမျှ ပြန်မသုံးသော ID များပါရှိသည့် function enumeration နှင့် dispatcher ကို incremental အနေဖြင့် ထိန်းသိမ်းကာ [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) နှင့် ကိုက်ညီသော on-demand tree-shakable JS module များနှင့် full type declaration များကို generate လုပ်ပေးသည်။
- အတားအဆီးမဲ့ အလိုအလျောက် batch လုပ်ဆောင်မှုနှင့် CAPTCHA ပြန်လည်စမ်းသပ်မှု: browser runtime သည် route တစ်ခုစီအလိုက် microtask များကို အလိုအလျောက် batch လုပ်သည်။ server-side streaming call များကို သီးခြားပို့ဆောင်ပြီး cancellation ကို ထောက်ပံ့သည်။ CAPTCHA status code ပေါ်လာသောအခါ popup များကို ပေါင်းစပ်မထားဘဲ call တစ်ခုစီကို request header မှ ပြန်ပေးထားသော credential များဖြင့် သီးခြားပြန်လည်စမ်းသပ်သည်။
- အတားအဆီးမဲ့ ပြန်လည်စတင်မှုနှင့် ချောမွေ့စွာ ပိတ်သိမ်းမှု: draining အတွက် ShutdownFlag signal ကို ပေါင်းစပ်ထားပြီး Linux တွင် systemd နှင့် ပူးပေါင်း၍ TCP migration နှင့် DCID encoding အပေါ် အခြေခံသော kernel-level QUIC routing တို့အပါအဝင် packet loss သုညဖြစ်သည့် hot-restart flow ကို ပံ့ပိုးပေးသည်။

## Module ဖွဲ့စည်းပုံ

ဤ workspace တွင် အထက်ပိုင်း RPC suite များသာ ပါဝင်သည်:

- core (hio_api_core): icode အခြေပြု streaming batch-processing kernel ဖစ်ပြီး explicit response framing၊ State status code များ၊ Ctx request context နှင့် property access၊ batch တစ်ခုစီအလိုက် extractor caching၊ RpcHandler::writes_head write-head barrier နှင့် StreamTx တို့ကို သတ်မှတ်ထားသည်။
- cookie (hio_api_cookie): Device Cookie middleware နှင့် DeviceId extractor ဖစ်သည်။ i Cookie တစ်ခုတည်းတွင် fixed-length identifier နှင့် ထုတ်ပေးသည့်ရက်စွဲ ပါဝင်သည်။
- captcha (hio_api_captcha): Captcha retry credential extractor ဖစ်ပြီး c header ရှိ unpadded base64url ကို decode လုပ်သည်။
- gen (hio_api_gen / hio-api-gen): Rust syntax ကို scan လုပ်ကာ code generation ပြုလုပ်သည့် CLI tool တစ်ခုဖြစ်သည်။ clap_args မှတစ်ဆင့် argument များကို parse လုပ်ပြီး incrementally stable Func enum၊ server-side dispatcher၊ frontend codec module များနှင့် type declaration များကို ထုတ်ပေးသည်။
- js: browser-side runtime _.js ဖစ်ပြီး microtask အခြေပြု auto-coalescing batch queue၊ streaming frame parsing၊ သီးခြား captcha retry နှင့် status-code hook များကို ပံ့ပိုးပေးသည်။

## Backend အသုံးပြုရလွယ်ကူမှု

### Convention သက်သက်အပေါ် အခြေခံ၍ Macro သုံးစွဲမှု သုည Interface Definition

[hpc](https://github.com/i18n-site/hpc) ၏ directory convention များကို လိုက်နာ၍ root အောက်ရှိ public submodule များကို scan လုပ်ပြီး route group များနှင့် ကိုက်ညီစေသည်။ submodule တစ်ခုအတွင်းရှိ public async function များကို business function များပေါ်တွင် procedural-macro annotation များ မလိုအပ်ဘဲ interface အဖြစ် တိုက်ရိုက်ဖော်ထုတ်ပေးသည်။

ဥပမာအားဖြင့် directory mapping သည် အောက်ပါအတိုင်းဖြစ်သည်:

- api/mod.rs ရှိ pub mod pub_api ကို routing module gen::pub_api အဖြစ် ဖော်ထုတ်သည်။
- api/auth.rs ရှိ pub async fn signin ကို ထို group အောက်ရှိ interface တစ်ခုအဖြစ် ဖော်ထုတ်သည်။

Parameter များကို syntax parsing လုပ်ဆောင်စဉ်တွင် type အလိုက် အလိုအလျောက် classification ပြုလုပ်သည်:

- Framework primitive များနှင့် handle များဖြစ်သော &Ctx၊ SetCookie၊ SetHeader နှင့် StreamTx တို့ကို frontend parameter list တွင် ထည့်သွင်းမထားပါ။
- Extractor များကို Ext မှတစ်ဆင့် တစ်သမတ်တည်း ကြေညာထားပြီး ဥပမာအားဖြင့် Ext(user): Ext<AuthUser> ဖြစ်သည်။ Business Type များသည် Full Path များကို အသုံးပြုကြပြီး ဥပမာအားဖြင့် Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId> တို့ကို ဆာဗာဘက် Context က အလိုအလျောက် ဆွဲယူပေးသည်။
- ကျန်ရှိသော Parameter အားလုံးကို ကြေညာထားသည့်အစဉ်လိုက်အတိုင်း Front-end Call Argument များသို့ Mapping လုပ်ထားပြီး Payload အားလုံးကို icode အဖြစ် ပို့ဆောင်သည်။

Business Function ဥပမာ-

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

// Unary Call: ကိုယ်ပိုင် Error Type မလိုအပ်ပါက ဒုတိယ Generic Parameter ကို ချန်လှပ်နိုင်သည်။
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// ကိုယ်ပိုင် Extractor များနှင့် Strongly-typed Business Error များ။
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

// Write-head Interface: Signature တွင် SetCookie သို့မဟုတ် SetHeader ပါဝင်ပါက Generate လုပ်ထားသော writes_head တွင် true အဖြစ် သတ်မှတ်ထားသည်။
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // CAPTCHA Status Code နှင့် Optional Challenge Payload ကို ပြန်ပေးသည်။
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Business Error များကို ? မှတစ်ဆင့် Strongly-typed Error Frame များအဖြစ် အလိုအလျောက် ပြောင်းလဲပေးသည်။
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// ဆာဗာဘက် Streaming Push: StreamTx မှတစ်ဆင့် Entry များကို ဆက်တိုက် ထုတ်ပေးသည်။
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Client ချိတ်ဆက်မှုပြတ်တောက်ပါက send မှ Error ပြန်ပေးမည်ဖြစ်သဖြင့် ချက်ချင်းထွက်ပြီး Upstream Task ကို Release လုပ်ရမည်။
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractor များနှင့် Batch အတွင်း Caching

Batch တစ်ခုအတွင်းရှိ Concurrent Call များသည် Request Context Ctx ကို မျှဝေအသုံးပြုကြသည်။ ကိုယ်ပိုင် Extractor တစ်ခုက Extract ကို Implement လုပ်ပြီးနောက် ယင်း Batch အတွင်းရှိ Thread-local Context တွင် TypeId အရ Cache လုပ်ထားသဖြင့် Concurrent Sub-call အများအပြားက Login State သို့မဟုတ် Database ကို ထပ်ခါထပ်ခါ Query လုပ်ရခြင်းကို ကာကွယ်ပေးသည်။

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
      // လက်ရှိ sub-call ကို framework status code ဖြင့် တိုက်ရိုက် ရပ်တန့်ပါ။
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Write-Header Barrier နှင့် တစ်ပြိုင်နက် အလုပ်လုပ်ခြင်း

HTTP response headers များကို ပထမဆုံး body chunk ပို့မီ ပို့ဆောင်ရမည်ဖြစ်သည်။ မဟုတ်ပါက server သည် Set-Cookie ကို ထပ်မံထုတ်ပြန်၍ မရတော့ပေ။

Code generator သည် business function signatures များအပေါ် အခြေခံ၍ RpcHandler::writes_head(&self, func_id: u32) -> bool ကို ထုတ်လုပ်သည်။ batch တွင် write-head calls များ ပါဝင်ခြင်း၊ မပါဝင်ခြင်းအလိုက် server သည် output mode ကို ပြောင်းလဲသည်-

- Write-head interfaces မပါသော ပုံမှန် batch တစ်ခုအတွက် အပြင်ဘက်ဆုံး middleware သည် HTTP response headers များကို ရေးသားပြီးနောက် ချက်ချင်း flush ပြုလုပ်သည်။ sub-invocations များသည် တစ်ပြိုင်နက် အလုပ်လုပ်ကာ ပြီးဆုံးသွားသည့်အစဉ်အလိုက် frame များကို ပြန်ရေးသားသည်။
- Batch တွင် write-head interfaces များ ပါဝင်သည့်အခါ sub-invocations အားလုံးသည် တစ်ပြိုင်နက် စတင်လုပ်ဆောင်နေဆဲဖြစ်သော်လည်း HTTP response headers များကို flush ပြုလုပ်ခြင်းကို write-head call အားလုံး ပြီးဆုံးသည်အထိ နှောင့်နှေးထားသည်။ ပိုမိုစောစော ပြီးဆုံးသွားသော ပုံမှန် call များမှ frame များကို memory buffer တွင် စုဆောင်းထားသည်။ နောက်ဆုံး write-head call ပြီးဆုံးသွားခြင်း သို့မဟုတ် စောစောပိတ်သွားခြင်းတွင် response headers များကို ပေါင်းစပ်၍ ချက်ချင်းပို့ဆောင်ပြီး buffer ကို အပြီးသတ်ချကာ တိုက်ရိုက် streaming output ကို ပြန်လည်စတင်သည်။

### Routing, Middleware နှင့် Startup

Routing သည် chain-based generic assembly ကို အသုံးပြုပြီး plain HTTP routes များနှင့် အုပ်စုဖွဲ့ batch-processing routes များ တွဲဖက်တည်ရှိနိုင်စေသည်။ route များနှင့် middleware အားလုံးကို compile time တွင် monomorphize ပြုလုပ်ထားသဖြင့် dynamic dispatch overhead မရှိပေ။ Layer များသည် registration order အတိုင်း အတွင်းဘက်မှ အပြင်ဘက်သို့ ဖုံးအုပ်ထားသည်။ နောက်ပိုင်းမှ registered လုပ်ထားသော layer များသည် အပြင်ဘက်တွင် တည်ရှိပြီး request များကို ပထမဆုံး လက်ခံသည်။

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Public group: device-identifier Cookie middleware ကို mount လုပ်ပါ
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Auth group: main route ထဲ ပေါင်းစပ်မီ လိုအပ်ပါက သီးခြား middleware ကို တပ်ဆင်ပါ
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // ပုံမှန် HTTP route။
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // အတူတကွ အသုံးပြုသည့် outer middleware။
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // ကြားဝင်မှုမရှိသော စက်ပစ္စည်းကွိုက်ကီးများအတွက် အသိမ်းမှုများကို တိကျစွာ ဖွင့်ထားရန် လိုအပ်သည်
        .with_credential(true)
        // CAPTCHA ပြန်လည်စစ်ဆေးမှု ဟက်ဒါအတွက် တိကျစွာ ခွင့်ပြုထားရန် လိုအပ်သည်
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

အခြေခံ hio_srv::Server သည် ဒရိုင်ဗာ-တိကျစွာ ဝင်ရောက်မှုများဖြစ်သော Server::on(core, addr) နှင့် Server::with_listener(listener) ကို ပံ့ပိုးပေးသည်။ h3 ဖီက်ချာကို ဖွင့်ထားသောအခါ with_alt_svc နှင့် serve_h3(app, h3_cfg) တို့သည် တစ်ပေါင်တည်းသော ပေါင်တ်တွင် HTTP/1.1၊ HTTP/2 နှင့် HTTP/3 ကို တစ်ပြိုင်နက် တင်ဆက်နိုင်ပြီး တစ်ခုတည်းသော ရိုက်တင်း၊ မီဒ်ဝဲ နှင့် ပိတ်သိမ်းမှု ဖလက်ကို မျှဝေသည်။

### မီဒ်ဝဲ နှင့် တောင်းဆိုမှု အသုံးပြုပစ္စည်းများ

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) နှင့် [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) တို့မှ ချုပ်ချယ်ထားသော thread-local မီဒ်ဝဲ နှင့် extractors များဖြစ်သည်။ စက်ပစ္စည်းကွိုက်ကီးများကို `hio_api_cookie`၊ အလုံးစုံ HTTP မီဒ်ဝဲကို `hio_srv_mw` နှင့် CAPTCHA အသိမ်းမှုများကို `hio_api_captcha` တို့က ပံ့ပိုးပေးသည်။

- CookieI: တစ်ခုတည်းသော i ကွိုက်ကီးကို အသုံးပြုပြီး ၎င်း၏တန်ဖိုးသည် 16 ဘိုက်စက်ပစ္စည်း ခွဲခြားမှုအမှတ်နှင့် သတ်မှတ်ထားသော 4 ဇာတ်ကြောင်း ထုတ်ပေးသည့်ရက်စွဲတို့ဖြစ်သည်။ မရှိသောအခါ သို့မဟုတ် မှားယွင်းသောအခါ random bytes များကို ဖန်တီးပြီး base64url-encoded ဖြင့် ပို့ဆောင်သည်။ HttpOnly၊ Secure၊ Path=/၊ Partitioned နှင့် အများဆုံး 400 ရက်အထိ ကာလသတ်မှတ်ထားသော အထူးဂုဏ်သတ္တိများ ပါဝင်သည်။
- အလိုအလျောက် ပြန်လည်ထုတ်ပေးမှု: ထုတ်ပေးသည့်ရက်စွဲသည် သတ်မှတ်ထားသော ~12 ရက် ပြန်လည်ထုတ်ပေးမှုကာလကို ကျော်လွန်သောအခါ သို့မဟုတ် အနာဂတ်ရက်စွဲဖြစ်သောအခါ တူညီသော i ကို ပြန်လည်ထုတ်ပေးပြီး ထုတ်ပေးသည့်ရက်စွဲကို အသစ်ပြင်ဆင်သည်။ ကာလအတွင်း တောင်းဆိုမှုများအတွက် response header များကို မရေးသားပေ။ Edge proxies များသည် ပထမ 22 ဇာတ်ကြောင်းကို တည်ငြိမ်သော ရိုက်တင်းအမှတ်အဖြစ် အသုံးပြုသည်။
- ဒိုမိန်းမူဝါဒ: အလိုအလျောက် CookieDomain::AUTO_TLD ကို အသုံးပြုပြီး တောင်းဆိုမှု Host မှ နောက်ဆုံး public-suffix label ကို ဆွဲထုတ်သည် (with_tld_level ဖြင့် ပြင်ဆင်နိုင်သည်)။ သတ်မှတ်ထားသော fixed domain အတွက် CookieDomain::fixed နှင့် လက်ရှိ Host အတွက်သာ ကန့်သတ်ရန် CookieDomain::HOST_ONLY တို့ကိုလည်း ပံ့ပိုးသည်။
- RealIp: proxy headers များကို အလိုအလျောက် ယုံကြည်မထားပေ။ .trusted() ကို ခေါ်ဆိုပြီးနောက် client ၏ တကယ်လိပ်စာကို CF-Connecting-IP၊ X-Real-IP၊ X-Forwarded-For အစဉ်အတိုင်း ဖြေရှင်းသည်။ ဟက်ဒါတစ်ခုမျှ မကိုက်ညီသောအခါ သို့မဟုတ် ယုံကြည်မှု မဖွင့်ထားသောအခါ peer connection လိပ်စာကို အသုံးပြုသည်။
- CaptchaToken: retry header c မှ base64url CAPTCHA အသိမ်းမှုကို ဖတ်ယူပြီး API စစ်ဆေးမှုအတွက် context ထဲသို့ ထည့်သွင်းသည်။
- Cors: CorsOrigin::Any, CorsOrigin::Echo နှင့် CorsOrigin::Fixed တို့ကို ထောက်ပံ့သည်; OPTIONS preflight တောင်းဆိုမှုများကို အလိုအလျောက် တားဆီးပြီး 204 ပြန်ပေးသည်; အခြေခံအားဖြင့် content-type ကိုသာ ခွင့်ပြုပြီး captcha header ကို allow_header(hio_api_captcha::CAPTCHA_HEADER) မှတစ်ဆင့် ထပ်တိုးပေးသည်။
- BodyLimit: middleware အဆင့်တွင် request body ၏ byte-length အကန့်အသတ်ကို စစ်ဆေးပြီး ကျော်လွန်ပါက 413 Payload Too Large ပြန်ပေးသည်။
- TraceLog: သက်ဆိုင်ရာ Info log target ကို ဖွင့်ထားပါက တောင်းဆိုမှုတစ်ခုချင်းစီ၏ method, path, status code, peer address နှင့် microsecond ကာလတို့ကို မှတ်တမ်းတင်သည်။

## Wire Protocol နှင့် Status Codes

### Request နှင့် Response Framing

Request method ကို PUT ဖြင့် သတ်မှတ်ထားသည်; body သည် icode-encoded CallLi တစ်ခုတည်းဖြစ်သည်:

- id_li: call sequence number များ၏ စာရင်း; sequence number များသည် တစ်ခုတည်းသော batch အတွင်း တစ်ခုနှင့်တစ်ခု မတူညီပါ။
- func_li: function enum ordinal များ၏ စာရင်း
- arg_li: သက်ဆိုင်ရာ argument များအတွက် icode-encoded byte payload များ၏ စာရင်း

Response သည် HTTP 200 ပြန်ပေးပြီး HTTP/1.1 Transfer-Encoding: chunked သို့မဟုတ် HTTP/2 နှင့် HTTP/3 ၏ DATA stream အတွင်း explicit length-based framing ကို အသုံးပြုသည်; parsing သည် transport-layer segmentation boundaries များနှင့် သီးခြားဖြစ်သည်:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

တစ်ခုတည်းသော batch အတွင်း call_id များကို အမှန်တကယ် ပြီးစီးမှုအစဉ်အလိုက် ပြန်ရေးသားသည်; server-side streaming endpoint သည် တစ်ခုတည်းသော call_id အတွက် StreamItem frame များကို အဆက်မပြတ် ထုတ်ပေးပြီး StreamEnd သို့မဟုတ် error frame ကို ဦးတည်ပေးသည်။ call_id သည် 0 ဖြစ်ပါက batch-level framing error ဖြစ်သော decode failure, count overflow သို့မဟုတ် size limit ကျော်လွန်ခြင်းကို ညွှန်ပြသည်။

### Status Code အဓိပ္ပာယ်ဖွင့်ဆိုချက်များ

အောက်ပင်မ representation သည် call status တစ်ခုချင်းအတွက် u8 ကို အသုံးပြုသည်; framework သည် အောက်ပါ semantics များကို သတ်မှတ်ထားသည်:

- Ok: Unary call အောင်မြင်ပါသည်; payload သည် return value ၏ icode bytes ဖြစ်သည်
- StreamItem: streaming data item တစ်ခု; payload သည် item type ၏ icode bytes ဖြစ်သည်
- StreamEnd: Streaming ပုံမှန်အတိုင်း ပြီးစီးပါသည်; payload သည် empty ဖြစ်သည်
- Err: Business-layer error ပြန်ပေးခဲ့သည်; payload သည် endpoint error type ၏ icode bytes ဖြစ်သည်
- Captcha: လူသားစစ်ဆေးမှု လိုအပ်သည်; payload သည် optional captcha challenge data ဖြစ်သည်
- NeedSignin: Sign-in မပြုလုပ်ထားပါ သို့မဟုတ် session ပြီးဆုံးသွားသည်
- NoPermission: အခွင့်အရေး မလုံလောက်ပါ
- RateLimit: Rate limit ဖြစ်သွားသည်
- MissFunc: Function ordinal မတွေ့ရှိရပါ သို့မဟုတ် decommission ပြုလုပ်ထားပြီးဖြစ်သည်
- ArgsInvalid: request body, input arguments သို့မဟုတ် captcha request header ကို decode မပြုလုပ်နိုင်ခြင်း။
- BatchLimit: တစ် batch အတွင်း call count သို့မဟုတ် payload size သည် အကန့်အသတ်ကို ကျော်လွန်သွားသည်
- Internal: မမျှော်မှန်းထားသော internal server error ဖြစ်ပေါ်ခဲ့သည်
- MiddlewareErr: Middleware က reject လုပ်ခဲ့သို့မဟုတ် execute မပြုလုပ်နိုင်ခဲ့သည်

### Captcha ပြန်လည်ကြိုးစားမှု စနစ်

concurrent sub-calls များစွာ တစ်ပြိုင်နက် Captcha ကို trigger လုပ်သည့်အခါ၊ frontend မှ captcha prompt များကို merge မပြုလုပ်ဘဲ၊ call_id တစ်ခုစီအတွက် user ကိုယ်တိုင် register လုပ်ထားသော async captcha function ကို သီးသန့် invoke လုပ်ပြီး၊ base64url credential ကို HTTP request header `c` တွင်ပါဝင်အောင် PUT request တစ်ခုတည်းကို server သို့ တိုက်ရိုက် ပြန်တင်ပို့သည်။

## Code Generation နှင့် Incremental Evolution

### Scanning နှင့် CLI Arguments

CLI tool မှ clap_args သုံးပြီး arguments ကို parse လုပ်ကာ သတ်မှတ်ထားသော source directory အောက်ရှိ public modules နှင့် functions များကို scan လုပ်သည်-

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Positional argument - Rust API source directory ၏ path (mod.rs သို့မဟုတ် lib.rs ပါဝင်သော)။
- --rs - ဖန်တီးထားသော Rust enums, route bindings နှင့် dispatcher ၏ output directory
- --js - ဖန်တီးထားသော frontend codecs, endpoint functions နှင့် type declarations ၏ output directory
- --runtime - generated code အတွင်း frontend runtime ၏ import path; default မှာ ./_.js
- --icode-pkg - generated code အတွင်း icode base runtime ၏ import package name; default မှာ @i18n.site/icode။
- --bigint-type - သတ်မှတ်ထားသော type alias ကို BigInt codec (u64n သို့မဟုတ် i64n) သို့ map လုပ်သည်; comma ဖြင့်ခွဲထားသော values သို့မဟုတ် repeated flags များကို support လုပ်သည်။

### Incrementally Stable Enums နှင့် Argument Struct Generation

Scan တစ်ခုစီသည် ယခင်ကနေပင် ရှိသော generated files များကို အရင်ဖတ်ပြီး function full name အလိုက် numbering ကို align လုပ်သည်; အသစ် function များသည် ချင်းလိုက်သော number ကို ရရှိပြီး၊ ဖယ်ရှားထားသော function များ၏ number ကို comment placeholder အဖြစ် ဖြစ်မြဲ ထားရှိကာ အသုံးပြုခြင်း မပြုသကင်း၊ အမည်တူ function ကို ပြန်လည်ပြုလုပ်လျှင် မူလ number ကို ဆက်လက်အသုံးပြုသည်၊ ယင်းဖြင့် gray releases နှင့် hot restarts အတွင်း protocol compatibility ကို အာမခံသည်-

```rust
// မပြင်ရ၊ hio_api_gen ဖြင့် generate လုပ်ထားသည်

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

business function arguments (framework parameters မှ သီးခြားခွဲထားသော) အတွက် အောက်ပါ rules များကို အလိုအလျောက် အသုံးပြုသည်-

- business arguments များမပါဝင်ပါက: empty payload ကို တိုက်ရိုက် ပို့သည်; struct ဖန်တီးခြင်း မရှိ။
- custom struct အဖြစ် ယခင်ကနေပင် ရှိပြီးသား business argument တစ်ခုတည်း: ထို struct ကို တိုက်ရိုက် ပြန်အသုံးပြုသည်။
- scalar တစ်ခုတည်း၊ container သို့မဟုတ် enum input parameters များ၊ ထို့အပြင် parameters များပါသော function များသည် generated file အတွင်း hidden input struct ကို အလိုအလျောက် synthesize လုပ်ပြီး icode metadata trailing annotations များကို သယ်ဆောင်သည်၊ ယင်းဖြင့် old-client compatibility ကို ချက်လဲခံစေခြင်းမရှိဘဲ နောက်မှ optional parameters များကို tail အနေဖြင့် ထည့်သွင်းရန် လွယ်ကူစေသည်။
- စီးပွားရေးလုပ်ငန်းဆိုင်ရာ ဖန်ရှင်တစ်ခုက &str သို့မဟုတ် &[u8] အဖြစ် အာဂျူမန့်များကို လက်ခံပါက၊ ဖန်တီးထားသော အာဂျူမန့် struct သည် lifetime parameters များကို အလိုအလျောက် သယ်ဆောင်ပြီး zero-copy decoding ဖြင့် request buffer မှ borrow လုပ်သည်; နောက်ဆုံးတွင် ဆက်တိုက်ပါဝင်သော Option parameters များကို icode default-value markers ဖြင့် အလိုအလျောက် အမှတ်အသားပြုသည်။

### Type Reachability စောင့်ကြည့်ခြင်းနှင့် အတည်ပြုခြင်း

Scanner သည် route တစ်ခုစီမှ ထုတ်ဖော်ပေးထားသော root interface types များမှ စတင်ပြီး arguments, return values, StreamTx items, business errors တစ်လျှောက် အောက်ဘက်သို့ လိုက်လံစစ်ဆေးကာ modules များနှင့် workspace တစ်ခုလုံးတွင် ရည်ညွှန်းထားသော custom structs, enums, type aliases များကို စောင့်ကြည့်သည်:

- Interface မှ တကယ်ရောက်ရှိနိုင်သော types များကိုသာ ဖန်တီးမည်ဖြစ်ပြီး၊ အတွင်းပိုင်း private data structures များကို frontend သို့ မဖော်ထုတ်ပေ။
- Generic structs များကို interface type arguments တစ်ခုစီအလိုက် monomorphize လုပ်သည်; type aliases များကို transparent ဖြင့် resolve လုပ်သည်။
- Field-level skip နှင့် const default attributes များကို sync လုပ်ထားသည်; default value တစ်ခုတွင် static side တွင် evaluate မလုပ်နိုင်သော ရှုပ်ထွေးသည့် expression ပါဝင်ပါက scan-time error ကို report လုပ်သည်။
- ပြည့်စုံသော sixty-four-bit precision လိုအပ်သည့် integer types များအတွက် --bigint-type သည် သတ်မှတ်ထားသော alias တစ်ခုကို BigInt codec သို့ map လုပ်ကာ browser ၏ double-precision floats ကြောင့် precision ဆုံးရှုံးမှုကို ရှောင်ရှားသည်။
- ရောက်ရှိနိုင်သော custom type တစ်ခုတွင် icode Encode သို့မဟုတ် Decode derive မရှိပါက scan phase သည် တိကျသော file path နှင့်အတူ error ကို report လုပ်သည်။

### JS Artifact ဖွဲ့စည်းပုံနှင့် Comment Pass-through

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) ၏ static compilation ပုံစံကို လိုက်နာ၍ frontend code generation ကို host Node သို့မဟုတ် Bun runtime မှ မှီခိုမှုမရှိဘဲ pure Rust ဖြင့် အကောင်အထည်ဖော်ထားသည်:

- Structs နှင့် tuples များသည် ၎င်းတို့၏ ကျဉ်းမြောင်းသော positional-array representation ကို ဆက်လက်ထိန်းသိမ်းထားသည်; compile time တွင် ထပ်တလဲလဲ အသုံးပြုသော native combinators များကို shared _e.js နှင့် _d.js အဖြစ် ထုတ်ယူထားသည်; same-wire-signature types များကို အသုံးပြုနိုင်ရန် အလိုအလျောက် re-export လုပ်ထားသဖြင့် bundler က လိုအပ်သည့်အခါ tree-shaking လုပ်နိုင်သည်။
- Field-index constant object တစ်ခုကို struct တစ်ခုစီနှင့် sync ဖြင့် ဖန်တီးထားပြီး၊ array destructuring နှင့် index constants မှတစ်ဆင့် name-based field access နှစ်မျိုးစလုံးကို ပံ့ပိုးပေးကာ object-wrapping overhead သည် သုညဖြစ်သည်။
- Payload မပါသော enums များသည် named integer constant objects များကို ဖန်တီးသည်; payload ပါသော enums များသည် discriminated tuple unions များကို ဖန်တီးသည်; business error enums နှင့် structs များကို သက်ဆိုင်ရာ call ၏ error decoder နှင့် အလိုအလျောက် ချိတ်ဆက်ထားသည်။
- Interface file တစ်ခုစီသည် ./_.js မှ basic invocation primitives များကို import လုပ်ပြီး function ID, input encoder, output decoder, error decoder တို့ကို အလိုအလျောက် ချိတ်ဆက်သည်။
- ဒါ့အပြင် .d.ts ကြေညာချက်ဖိုင်အပြည့်အစုံတွေကိုလည်း တစ်ချိန်တည်း ထုတ်လုပ်ပေးပြီး၊ TypeScript named tuple တွေကို အသုံးပြုကာ ဖီးလ်အမည်အားလုံး၊ ဖီးလ်အညွှန်းကိန်း ကိန်းသေအမျိုးအစားတွေနဲ့ enum variant အသိအမှတ်ပြုချက်တွေကို မပျက်မကွက် ထိန်းသိမ်းပေးပါတယ်။
- Rust source code ထဲက doc comment တွေကို ခွဲထုတ်ပြီး၊ ထုတ်လုပ်ထားတဲ့ .js နဲ့ .d.ts ဖိုင်တွေထဲက function တွေ၊ parameter တွေ၊ struct တွေ၊ ဖီးလ်တွေနဲ့ enum variant တွေဆီ အလိုအလျောက် ပို့ဆောင်ပေးပါတယ်။

## ဖရန့်အင်းဒ် အသုံးပြုရလွယ်ကူမှု

### Runtime configuration

ဖရန့်အင်းဒ် runtime ./_.js က State၊ StatusError နဲ့ အောက်ပါ environment configuration hook တွေကို export ပြုလုပ်ပါတယ်။

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// API base address သို့မဟုတ် route prefix ကို သတ်မှတ်ပါ
setBase('/api')

// ရွေးချယ်နိုင်သော: batch limit ကို ချိန်ညှိပါ (default: batch တစ်ခုလျှင် အများဆုံး item 64 နဲ့ 256 KiB)။
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Asynchronous CAPTCHA popup logic ကို register ပြုလုပ်ပါ။ trigger တစ်ခုစီက အပြန်အလှန်မပေါင်းစပ်ဘဲ သီးခြားခေါ်ဆိုပါတယ်
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Global status-code hook တစ်ခုကို register ပြုလုပ်ပါ။ ပြန်ပေးတဲ့တန်ဖိုးကို unsubscribe လုပ်ဖို့ အသုံးပြုနိုင်ပါတယ်။
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Business calls နဲ့ automatic batching

ထုတ်လုပ်ထားတဲ့ ဖရန့်အင်းဒ် function တွေဟာ သာမန် async function တွေနဲ့ အတူတူပဲ လုပ်ဆောင်ပါတယ်။ runtime က route တစ်ခုစီအတွက် pending queue ကို ထိန်းသိမ်းထားပြီး signal နဲ့ headers တွေကို optional trailing parameter တစ်ခုမှတစ်ဆင့် ပို့နိုင်ပါတယ်။

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// event loop တစ်ခုတည်းအတွင်း အတူတူ route ကို ခေါ်ဆိုမှုတွေဟာ microtask မှတစ်ဆင့် PUT တစ်ခုတည်းအဖြစ် အလိုအလျောက် ပေါင်းစပ်ပါတယ်
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// ဖီးလ်တွေကို destructuring သို့မဟုတ် struct-index constant တွေမှတစ်ဆင့် ဝင်ရောက်ရယူနိုင်ပြီး ထပ်ဆောင်း wrapper object မလိုအပ်ပါ
const [uid, name] = user
console.log(uid, name, user[User.name])

// Strongly typed business error တွေကို အလိုအလျောက် decode ပြီးနောက် throw ပြုလုပ်ပါတယ်
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Server-side streaming push တွေက AsyncIterable ကို ပြန်ပေးပြီး AbortSignal မှတစ်ဆင့် active cancellation ကို ထောက်ပံ့ပါတယ်
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Batching နဲ့ direct-send စည်းမျဉ်းတွေ။

- အတူတူ route ပေါ်မှာ unary calls တွေကို queue ထဲ ထည့်သွင်းပြီး၊ ပထမ item ပေါ်မှာ queue ကို အစုလိုက် flush လုပ်ဖို့ microtask တစ်ခုကို schedule ပြုလုပ်ပါတ
- CAPTCHA header c ပါသော retry calls များ၊ single-batch byte threshold ကို ကျော်လွန်သော oversized payloads များနှင့် server-side streaming calls များသည် batch queue ကို အလိုအလျောက် bypass လုပ်ပြီး သီးသန့် PUT requests များကို ထုတ်လွှတ်ကြသဖြင့် frontend မှ streaming request ကို cancel လုပ်သည့်အခါ batch တစ်ခုလုံးအတွင်းရှိ short calls များကို မတော်တဆ ဆိုင်းငံ့သွားစေခြင်းမှ ကာကွယ်ပေးသည်။

## ဒိုင်းနမစ် Certificate Cache

multi-domain TLS နှင့် QUIC အခြေအနေများအတွက် certificate-loading contract နှင့် single-core lock-free cache ကို ပံ့ပိုးပေးသည်။

- Decoupled storage adaptation: hio_cert_trait::CertLoader သည် Send bound မလိုအပ်သဖြင့် အောက်ခံ layer သည် thread-local connection pool ကို တိုက်ရိုက်ထိန်းသိမ်းနိုင်သည်။ load သည် optional SNI ကို လက်ခံသည် (SNI မပါက CertScope::Default ကို ပြန်လည်ပေးသည်) နှင့် Exact နှင့် Wildcard scopes များကို ပံ့ပိုးသည်။
- Concurrent coalescing နှင့် eviction: hio_cert::CertStore ကို core တစ်ခုစီအတွက် Rc မှတစ်ဆင့် မျှဝေထားသည်။ ဒိုမိန်းတစ်ခုတည်းအတွက် concurrent cold loads များကို timeout control ပါသော upstream fetch တစ်ခုတည်းအဖြစ် coalesce လုပ်သည်။ S3-FIFO နှင့် LRU eviction policies များ၊ empty results နှင့် errors များအတွက် negative caching နှင့် background မှ period-based cleanup တို့ကို ပံ့ပိုးသည်။
- Expiry-safe removal: ကုန်ဆုံးသွားသော certificate တစ်ခုကို detect လုပ်သည့်အခါ leaf certificate ၏ SHA-256 fingerprint ပါဝင်သော ExpiredCert ကို CertLoader::remove သို့ ပို့ပေးသဖြင့် concurrent renewal အခြေအနေတွင် အသစ်ထုတ်လွှတ်ထားသော certificate ကို မတော်တဆ ဖျက်ဆီးမိခြင်းမှ ကာကွယ်ပေးသည်။
- Cross-protocol reuse: CertStore တစ်ခုတည်းက configured ALPN lists အရ resolve_tcp နှင့် resolve_quic မှတစ်ဆင့် TCP နှင့် QUIC server configurations များကို ဖန်တီးပြီး cache လုပ်သည်။ TLS handshake နှင့် တိုက်ရိုက်ပေါင်းစပ်နိုင်ရန် SniResolve interface ကိုလည်း implement လုပ်ထားသည်။

## အဆင့်ဆင့် Shutdown နှင့် နှောင့်ယှက်မှုမရှိသော ပြန်လည်စတင်ခြင်းများ

### Shutdown signals နှင့် connection draining

ဆာဗာသည် hio_signal::ShutdownFlag (Server::with_shutdown_flag သို့မဟုတ် façade Server::with_ctrl_c) မှတစ်ဆင့် interrupt နှင့် termination signals များကို monitor လုပ်သည်။

- signal ကို ရရှိသည်နှင့်အမျှ connection အသစ်များကို လက်ခံခြင်းကို ချက်ချင်းရပ်ဆိုင်းပြီး idle long-lived connections များကို wake up လုပ်ကာ ပိတ်သိမ်းသည်။ တစ်ချိန်တည်းမှာပင် active HTTP/2 နှင့် HTTP/3 connections များသို့ GOAWAY frames များ ပို့လွှတ်ကာ clients များအား ပြောင်းရွှေ့ရန် အသိပေးသည်။
- drain_timeout အချိန်မီအတွင်း in-flight requests များနှင့် active streams များ သဘာဝအလျောက် ပြီးဆုံးသွားသည်အထိ စောင့်ဆိုင်းပြီးနောက် ကျန် connection များကို အဆင့်ဆင့် ပြန်လည်ရယူကာ timeout ဖြစ်ပါက process ကို ပိတ်သိမ်းသည်။

### Linux Hot Restart နှင့် systemd Integration

Linux core တစ်ခုစီ၏ independent event-loop architecture ကို ပစ်မှတ်ထား၍ hio_restart နှင့် hio_quic_dcid တို့ ပူးပေါင်းဆောင်ရွက်ကာ packet loss လုံးဝမရှိသော hot restart ကို အကောင်အထည်ဖော်သည်။

- Kernel-level တွင် traffic splitting နှင့် TCP migration ဆောင်ရွက်မှု: worker core တစ်ခုစီသည် SO_REUSEPORT မှတစ်ဆင့် port တွင် listen လုပ်သည်။ Linux တွင် KernelRouter သည် shared map တစ်ခုကို ဖန်တီးပြီး BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) ကို attach လုပ်သည်။ instance အသစ် ပြင်ဆင်ပြီးသောအခါ active_gen generation ကို ပြောင်းလဲ၍ connection အသစ်များကို process အသစ်ဆီ route လုပ်ပေးသည်။ ထို့ပြင် net.ipv4.tcp_migrate_req သည် accept မှတစ်ဆင့် မရယူရသေးသော handshake connection များကို migrate လုပ်ပေးသည်။
- DCID-အခြေခံ QUIC routing: QUIC server သည် magic version, generation number နှင့် worker core ID တို့ကို destination connection identifier DcidRoute ထဲတွင် encode လုပ်သည်။ upgrade window အတွင်း eBPF program သည် long-header handshake packet များကို generation အသစ်ဆီ route လုပ်ပြီး generation အဟောင်းပါသော short-header data packet များကို process အဟောင်း၏ သက်ဆိုင်ရာ core ဆီ ပြန်လည် route လုပ်ပေးသည်။ အဆိုပါ core သည် HTTP/3 GOAWAY ကို ထုတ်ပြန်ကာ client migration ကို လမ်းညွှန်ပေးခြင်းဖြင့် ပူးပေါင်းဆောင်ရွက်သည်။
- systemd coordination flow: service unit သည် Type=notify mode ကို အသုံးပြုသည်။ SdNotify သည် Ready, Reloading နှင့် Stopping state များကို systemd ထံ အစီရင်ပြီး Unix domain socket မှတစ်ဆင့် BPF map file descriptor ကို လွှဲပြောင်းပေးကာ ထို့နောက် instance အဟောင်းကို drain လုပ်ရန် notify လုပ်သည်။
- Development machine နှင့် ကန့်သတ်ချက်ရှိ environment fallback: macOS တွင် သို့မဟုတ် CAP_BPF / CAP_NET_ADMIN privilege မရှိသော environment များတွင် system သည် Unix domain socket SCM_RIGHTS (handoff_listener) မှတစ်ဆင့် listening file descriptor ကို လွှဲပြောင်းပေးသည့်ပုံစံသို့ အလိုအလျောက် degrade လုပ်ပြီး GOAWAY နှင့်အတူ connection draining ကို ပြီးစီးစေသည်။

## ဤ Workspace ကို Build လုပ်ခြင်း

crates များသည် registry `version` နှင့်အတူ `path` requirement မှတစ်ဆင့် runtime ကို မှီခိုထားသောကြောင့် [hio](https://atomgit.com/net3/hio) ကို checkout လုပ်ထားသည့် directory သည် ဤ repository နှင့် အနီးတစ်ဝိုက်တွင် ရှိနေရမည်။ `cargo publish` သည် path ကိုဖယ်ရှားပြီး version requirement ကိုသာ ထိန်းသိမ်းထားသဖြင့် local layout သည် release ကို မပြောင်းလဲစေပေ။
