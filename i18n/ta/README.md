# hio_api

hio thread-local async runtime மற்றும் [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) column-based binary codec-ஐ அடிப்படையாகக் கொண்ட ஒருங்கிணைந்த HTTP (HTTP/1.1, HTTP/2, HTTP/3), இயக்கநேர certificate cache மற்றும் streaming batch processing framework.

RPC requests ஒரே PUT method-ஐ பயன்படுத்துகின்றன; input, output மற்றும் business errors அனைத்தும் icode encoding மூலம் கையாளப்படுகின்றன. ஒரு request-ல் multi-path concurrent calls மற்றும் server-side streaming push ஆகியவற்றை ஆதரிக்கிறது; pure convention zero-macro scanning மூலம் incremental enum மற்றும் browser-side call module ஆகியவை தானாக உருவாக்கப்படுகின்றன.

## வடிவமைப்பு நோக்கங்கள்

- Multi-protocol server ஒரே interface: இயல்பாக HTTP/1.1-ஐ வழங்குகிறது; feature flags மூலம் TLS, HTTP/2, முழுமையான in-house QUIC மற்றும் HTTP/3-ஐ தேவைக்கு ஏன் இயக்கலாம்; வெளிப்புறமாக ஒரே routing மற்றும் streaming response abstraction-ஐ வெளியிடுகிறது.
- Thread-local zero-lock architecture: hio-ன் per-core exclusive event loop model-ஐ தொடர்வது, hot path-ல் cross-core lock, atomic operations, dynamic dispatch boxing ஆகியவற்றை இணையாது; middleware chain compile-time monomorphization.
- Group batch processing மற்றும் multi-path streaming: routing-ல் independent middleware-ஐ இணைக்கலாம்; ஒரே routing-ன் concurrent calls ஒரே PUT-ஆக pack செய்து send, server-side concurrent execution மற்றும் completion order-ல் explicit framing streaming write-back, மேலும் single-call server-side continuous push-ஐ ஆதரிக்கிறது.
- Write-head barrier mechanism: code generator compile-time-ல் interface signature-ல் SetCookie அல்லது SetHeader உள்ளதா என scan செய்து RpcHandler::writes_head-ஐ உருவாக்குகிறது; server-side அனைத்து write-head calls முடிவடையும் வரை response header-ஐ flush செய்யாமல் காவல் வைக்கிறது, அனைத்தும் ready ஆன பின் merge செய்து header send செய்து streaming output-ஐ மீட்டெடுக்கிறது.
- Single-core lock-free dynamic certificate cache: SNI-க்கு ஏன் on-demand load செய்து concurrent requests merge, wildcard sharing மற்றும் expiry callback ஆகியவற்றை ஆதரிக்கிறது; ஒரே cache instance ALPN அடிப்படையில் TCP மற்றும் QUIC server configurations-ஐ தனித்து output செய்கிறது.
- தூய convention zero-macro code generation: Rust syntax parsing மூலம் convention directory மற்றும் public async functions-ஐ scan செய்து, incrementally stable Func enum மற்றும் dispatcher-ஐ maintain செய்கிறது; [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js)-ஐ benchmark-ஆகக் கொண்டு on-demand tree-shaking JS module மற்றும் முழுமையான type declarations-ஐ உருவாக்குகிறது.
- Transparent auto-batch மற்றும் captcha retry: browser runtime routing-க்கு ஏன் microtask auto-batch; server-side streaming calls independently send மற்றும் cancel support; captcha status code trigger ஆனால் popup merge செய்யாமல், ஒவ்வொரு call-ளும் independently retry செய்து request header மூலம் credentials send செய்கிறது.
- Zero-downtime restart மற்றும் graceful shutdown: ShutdownFlag signal-based drain; Linux-க்கு systemd-உடன் zero-packet-loss hot restart flow; TCP migration மற்றும் DCID-based QUIC kernel routing ஆகியவற்றை include செய்கிறது.

## மட்டுப் பிரிவுகள்

api directory-ல் மேலைய RPC suite மட்டுமே:

- core (hio_api_core): icode-அடிப்படை streaming batch processing core, explicit response framing, State status codes, Ctx request context மற்றும் attribute reading, same-batch extractor cache, RpcHandler::writes_head write-head barrier மற்றும் StreamTx-ஐ define செய்கிறது.
- cookie (hio_api_cookie): Device Cookie middleware மற்றும் DeviceId extractor; ஒரு i cookie-ல் fixed-length identifier மற்றும் issue date carry செய்யப்படுகிறது.
- captcha (hio_api_captcha): captcha retry credential extractor; c header-ல் paddingless base64url decode செய்கிறது.
- gen (hio_api_gen / hio-api-gen): Rust syntax scanning மற்றும் code generation CLI tool, clap_args அடிப்படையில் arguments parse, incrementally stable Func enum, server dispatcher, frontend codec module மற்றும் type declarations ஆகியவற்றை உருவாக்குகிறது.
- js: browser-side runtime _.js, microtask auto-batch queue, streaming frame parsing, captcha independent retry மற்றும் status code hooks-ஐ provide செய்கிறது.

## பின்னணி இயக்க வசதி

### தூர்த்து convention macro இல்லாத interface definition

[hpc](https://github.com/i18n-site/hpc) directory convention-ஐ reference செய்து, root directory-யிலுள்ள public submodules-ஐ routing groups-க்கு map செய்கிறது; submodule-லுள்ள public async functions-ஐ interfaces ஆக directly expose செய்கிறது; business function-களில் procedural macro annotation செய்யத் தேவையில்லை.

எடுத்துக்காட்டு directory mapping:

- api/mod.rs-ல் pub mod pub_api → routing module gen::pub_api ஆக expose
- api/auth.rs-ல் pub async fn signin → அந்த group-ன் கீழ் interface ஆக expose

Parameters type அடிப்படையில் syntax parsing stage-ல் auto-differentiate:

- Framework primitives மற்றும் handles, &Ctx, SetCookie, SetHeader, StreamTx ஆகியவை frontend parameter list-க்கு செல்லாது.
- Extractors unified Ext declaration மூலம், எ.கா., Ext(user): Ext<AuthUser>; business types full path மூலம், எ.கா., Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, server context auto-extract.
- மீதமான அனைத்து parameters declaration order அடிப்படையில் frontend call arguments-க்கு map, overall icode encoding-ல் transmit.

Business function எழுதும் முறைக்கான எடுத்துக்காட்டு:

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

// Unary call: custom error type தேவையில்லை எனில் second generic parameter-ஐ omit
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Custom extractor மற்றும் strong-typed business error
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

// Write response header interface: signature-ல் SetCookie அல்லது SetHeader இருந்தால் generated code-ன் writes_head-ல் true என mark
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // captcha status code return மற்றும் optional challenge payload include
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Business error ? மூலம் auto strong-typed error frame ஆக convert
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server-side streaming push: StreamTx மூலம் continuous entries send
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Client disconnect-ல் send error return, immediately exit மற்றும் upstream task release
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractors மற்றும் same-batch cache

Same batch concurrent calls request context Ctx-ஐ share; custom extractor Extract implement செய்தால், same batch-ல் TypeId அடிப்படையில் thread-local context-ல் cache, multiple concurrent sub-calls login state அல்லது database re-query-ஐ avoid செய்கிறது.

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
      // Framework status code மூலம் current sub-call immediately abort
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Write-head barrier மற்றும் concurrent execution

HTTP response header first response body chunk-க்கு முன் send செய்யப்பட வேண்டும், இல்லையேல் server Set-Cookie-ஐ send செய்ய முடியாது.

Code generator business function signature அடிப்படையில் RpcHandler::writes_head(&self, func_id: u32) -> bool உருவாக்குகிறது; server batch-ல் write-head call உள்ளதா என அடிப்படையில் output mode switch:

- Normal batch-ல் write-head interface இல்லையெனில், outer middleware header write முடிந்தவுடன் HTTP response header immediately flush, sub-calls concurrent execution மற்றும் completion order-ல் frame write-back.
- பேட்சில் எழுதுதல் தலை இடைமுகங்கள் இருந்தால், அனைத்து உட்கூறு அழைப்புகளும் இன்னும் ஒரே நேரத்தில் இணைந்து தொடங்கப்படும்; ஆனால் அனைத்து எழுதுதல் தலை இடைமுகங்களும் முடிவடையும் வரை HTTP பதில் தலைப்புகளை வெளியிடுவது தாமதிக்கப்படும். முன்கூட்டியே முடிவடையும் சாதாரண அழைப்பு சட்டகங்கள் நினைவகத் தற்காலிகப் பகுதியில் சேமிக்கப்படும். கடைசி எழுதுதல் தலை இடைமுகம் முடிவடையும்போது அல்லது முன்கூட்டியே நிறுத்தப்படும்போது, பதில் தலைப்புகள் ஒருங்கிணைக்கப்பட்டு உடனடியாக அனுப்பப்படும்; அதன்பின் தற்காலிகப் பகுதி காலிசெய்யப்பட்டு, நேரடி ஓடை வெளியீடு மீண்டும் தொடங்கும்.

### வழிசெலுத்தல், இடைநிலை மென்பொருள் மற்றும் தொடக்கம்

வழிசெலுத்தல் சங்கிலிப் பாணி பொதுத் தரம் அமைப்பைப் பயன்படுத்துகிறது; சாதாரண HTTP வழிசெலுத்தல் மற்றும் குழுப் பேட்ச் வழிசெலுத்தல் ஆகிய இரண்டும் ஒரே நேரத்தில் இணைந்து செயல்படும்; அனைத்து வழிசெலுத்தல்களும் இடைநிலை மென்பொருட்களும் தொகுப்பு நேரத்தில் ஒரே நிலையில் இணைக்கப்படுவதால், இயங்குநிலை விநியோகச் செலவு இல்லை. அடுக்குகள் பதிவு செய்யப்பட்ட வரிசையில் உள்ளிருந்து வெளியே சுற்றப்படும்; பின்னர் பதிவு செய்யப்பட்ட அடுக்கு வெளிப்புறத்தில் இடம்பெற்று, முதன்முதலில் கோரிக்கையைப் பெறும்.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // வெளிப்படுத்தப்பட்ட குழு: சாதன அடையாள Cookie இடைநிலை மென்பொருளை மவுண்ட் செய்தல்
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // உரிமைப்புச் சரிபார்ப்புக் குழு: தேவைக்கேற்ப தனி இடைநிலை மென்பொருளை இணைத்த பின்னர் முதன்மை வழிசெலுத்தலில் சேர்க்கலாம்
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // சாதாரண HTTP வழிசெலுத்தல்
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // பொது வெளிப்புற இடைநிலை மென்பொருள்
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // சாதன Cookie குறுக்குத் தள அனுமதிக்கு தெளிவாக அடையாளத் தகவல்களை இயக்க வேண்டும்
        .with_credential(true)
        // சரிபார்ப்பு எழுத்து மறுமுயற்சி தலைப்பு தெளிவாக அனுமதிக்கப்பட வேண்டும்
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

அடிப்படை hio_srv::Server, இயக்கி தெளிவான நுழைவாயில்களான Server::on(core, addr) மற்றும் Server::with_listener(listener) ஆகியவற்றை வழங்குகிறது; h3 அம்சம் இயக்கப்படும்போது, with_alt_svc மற்றும் serve_h3(app, h3_cfg) மூலம் ஒரே துறைப்பகுதியில் HTTP/1.1, HTTP/2 மற்றும் HTTP/3 ஆகியவற்றுக்கு ஒரே நேரத்தில் சேவை வழங்கலாம்; இதே வழிசெலுத்தல், இடைநிலை மென்பொருள் மற்றும் நிறுத்தக் குறியீடு பகிரப்படும்.

### இடைநிலை மென்பொருள் மற்றும் கோரிக்கைக் கருவிகள்

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) மற்றும் [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) ஆகியவற்றை மேற்கோளாகக் கொண்டு, இழை-உள்ளூர் இடைநிலை மென்பொருள்களாகவும் பிரித்தெடுப்பிகளாகவும் உருவாக்கப்பட்டுள்ளன. சாதன Cookie-ஐ `hio_api_cookie` வழங்குகிறது; பொது HTTP இடைநிலை மென்பொருளை `hio_srv_mw` வழங்குகிறது; சரிபார்ப்பு எழுத்து அடையாளத் தகவல்களை `hio_api_captcha` வழங்குகிறது:

- CookieI: ஒரே ஒரு i Cookie மட்டுமே பயன்படுத்தப்படும்; அதன் மதிப்பு பதினாறு பைட்டு சாதன அடையாளம் மற்றும் நான்கு எழுத்துகள் நீளமுள்ள வெளியீட்டுத் தேதி ஆகியவற்றைக் கொண்டுள்ளது. காணாமல் போனால் அல்லது செல்லுபடியாகாவிட்டால், சீரற்ற பைட்டுகள் உருவாக்கப்பட்டு base64url மூலம் குறியாக்கப்பட்டு அனுப்பப்படும். பண்புகள் HttpOnly, Secure, Path=/, Partitioned; செல்லுபடி காலம் அதிகபட்சமாக நானூறு நாட்களாக அமைக்கப்படும்.
- தானியங்கி நீட்டிப்பு: வெளியீட்டுத் தேதி இயல்புநிலை சுமார் பன்னிரண்டு நாட்கள் நீளமுள்ள நீட்டிப்பு இடைவெளியைத் தாண்டினால் அல்லது எதிர்காலத்தில் இருந்தால், அதே i மீண்டும் அனுப்பப்பட்டு வெளியீட்டுத் தேதி புதுப்பிக்கப்படும்; இடைவெளிக்குள் வரும் கோரிக்கைகள் பதில் தலைப்பை எழுதாது. விளிம்புப் பிராக்சி முதல் 22 எழுத்துகளை நிலையான வழிசெலுத்தல் சாவியாகப் பயன்படுத்தும்.
- டொமைன் கொள்கை: இயல்புநிலையில் CookieDomain::AUTO_TLD பயன்படுத்தப்பட்டு, கோரிக்கை Host-இலிருந்து இறுதி முதன்மை டொமைன் லேபல் பிரித்தெடுக்கப்படும் (லேபல்களின் எண்ணிக்கையை with_tld_level மூலம் மாற்றலாம்). CookieDomain::fixed மூலம் நிலையான டொமைனைக் குறிப்பிடுவது அல்லது CookieDomain::HOST_ONLY மூலம் தற்போதைய Host-க்கு மட்டும் செயல்படுத்துவதும் ஆதரிக்கப்படுகிறது.
- RealIp: இயல்புநிலையில் பிராக்சி கோரிக்கைத் தலைப்புகளை நம்பாது. .trusted() அழைக்கப்பட்ட பின்னர், CF-Connecting-IP, X-Real-IP, X-Forwarded-For ஆகியவற்றின் முன்னுரிமை வரிசையில் வாடிக்கையாளரின் உண்மையான முகவரி பகுப்பாய்வு செய்யப்படும். முடிவு கிடைக்காவிட்டால் அல்லது நம்பிக்கை இயக்கப்படாவிட்டால், இணைப்பின் எதிர்முக முகவரிக்கு மாற்றப்படும்.
- CaptchaToken: மறுமுயற்சி கோரிக்கைத் தலைப்பு c-இல் உள்ள base64url சரிபார்ப்பு எழுத்து அடையாளத் தகவலைப் படித்து சூழலுக்குள் புகுத்துகிறது; இதை இடைமுகம் சரிபார்க்கும்.
- Cors: CorsOrigin::Any, CorsOrigin::Echo மற்றும் CorsOrigin::Fixed ஆகியவற்றை ஆதரிக்கிறது; OPTIONS முன்னோட்டச் சரிபார்ப்புகளைத் தானாகத் தடுத்து 204 என்ற பதிலை அனுப்பும். இயல்புநிலையில் content-type மட்டுமே அனுமதிக்கப்படும்; சரிபார்ப்பு எழுத்து தலைப்பு allow_header(hio_api_captcha::CAPTCHA_HEADER) மூலம் சேர்க்கப்படும்.
- BodyLimit: இடைநிலை மென்பொருள் கட்டத்தில் கோரிக்கை உடலின் பைட்டு நீள வரம்பைச் சரிபார்த்து, அதைத் தாண்டினால் 413 Payload Too Large என்ற பதிலை அனுப்பும்.
- TraceLog: தொடர்புடைய Info பதிவு இலக்கு இயக்கப்பட்டிருக்கும்போது, ஒவ்வொரு கோரிக்கையின் முறை, பாதை, நிலைக்குறி, எதிர்முக முகவரி மற்றும் மைக்ரோவினாடி நேரச் செலவு ஆகியவற்றைப் பதிவு செய்கிறது.

## வரிசை நெறிமுறை மற்றும் நிலைக்குறிகள்

### கோரிக்கை மற்றும் பதில் சட்டகப்படுத்தல்

கோரிக்கை முறை PUT என்று நிரந்தரமாக அமைக்கப்பட்டுள்ளது; கோரிக்கை உடல் ஒரே icode குறியாக்கப்பட்ட CallLi-ஐக் கொண்டுள்ளது:

- id_li: அழைப்பு வரிசை எண்களின் பட்டியல்; ஒரே பேட்சுக்குள் எண்கள் மீண்டும் வராது
- func_li: சார்பு கணித எண்களின் பட்டியல்
- arg_li: தொடர்புடைய உள்ளீட்டு அளவுருக்களின் icode குறியாக்கப்பட்ட பைட்டுப் பட்டியல்

பதில் HTTP 200 என்ற நிலைக்குறியைத் திருப்பி வழங்கும்; HTTP/1.1 Transfer-Encoding: chunked அல்லது HTTP/2, HTTP/3-இன் DATA ஓடைக்குள் தெளிவான நீளச் சட்டகப்படுத்தல் பயன்படுத்தப்படும். பகுப்பாய்வு கடத்தல் அடுக்கின் பகுதிப்படுத்தல் எல்லைகளிலிருந்து சுதந்திரமாக இருக்கும்:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

ஒரே பேட்சுக்குள் வெவ்வேறு call_id-கள் உண்மையான முடிவு நேர வரிசையில் திருப்பி எழுதப்படும்; சர்வரின் ஓடை இடைமுகம் ஒரே call_id-க்கு தொடர்ச்சியாக பல StreamItem சட்டகங்களை அனுப்பி, இறுதியில் StreamEnd அல்லது பிழைச் சட்டகத்தை அனுப்பும். call_id 0 என்றால், முழுப் பேட்சு பகுப்பாய்வு தோல்வி, எண்ணிக்கை அல்லது பருமன் வரம்பு மீறல் போன்ற பேட்சு நிலை கட்டமைப்புப் பிழைகளைக் குறிக்கும்.

### நிலைக்குறி வரையறைகள்

அடிப்படை அடுக்கு ஒரு அழைப்பின் நிலையைக் குறிக்க u8-ஐப் பயன்படுத்துகிறது; கட்டமைப்பு பின்வரும் பொருள்களை ஒதுக்கியுள்ளது:

- Ok: ஒற்றை அழைப்பு வெற்றி; சுமை திருப்பி வழங்கப்பட்ட மதிப்பின் icode பைட்டுகள்
- StreamItem: ஓடை மூலம் ஒரு தரவுப் பத்திரம் அனுப்பப்படுகிறது; சுமை அந்தப் பத்திர வகையின் icode பைட்டுகள்
- StreamEnd: ஓடை அனுப்பல் இயல்பாக முடிவடைகிறது; சுமை காலி
- Err: வணிக அடுக்கு பிழையைத் திருப்பி வழங்குகிறது; சுமை இடைமுகப் பிழை வகையின் icode பைட்டுகள்
- Captcha: மனித-யந்திர சரிபார்ப்பு தேவை; சுமை தேர்வுச் சரிபார்ப்பு எழுத்து சவால் தரவு
- NeedSignin: உள்நுழைக்கப்படவில்லை அல்லது உள்நுழைந்த நிலை செல்லுபடியாகவில்லை
- NoPermission: அனுமதி போதாது
- RateLimit: வேக வரம்பு செயல்பட்டது
- MissFunc: சார்பு எண் இல்லை அல்லது இயக்கநீக்கப்பட்டுள்ளது
- ArgsInvalid: கோரிக்கை உடல், உள்ளீட்டு அளவுருக்கள் அல்லது சரிபார்ப்பு எழுத்து கோரிக்கைத் தலைப்பு பகுப்பாய்வு செய்யப்படவில்லை
- BatchLimit: ஒரு பேட்சின் அழைப்பு எண்ணிக்கை அல்லது சுமைப் பருமன் வரம்பைத் தாண்டியது
- Internal: சர்வரில் எதிர்பாராத உள் பிழை
- MiddlewareErr: இடைநிலை மென்பொருள் நிராகரித்தது அல்லது செயல்பாடு தோல்வியடைந்தது

### சரிபார்ப்பு எழுத்து மறுமுயற்சி வழிமுறை

பல இணைய உட்கூறு அழைப்புகள் ஒரே நேரத்தில் Captcha-வைத் தூண்டினால், முன்புறம் சரிபார்ப்பு எழுத்து விண்ணலைகளை ஒருங்கிணைக்காது; மாறாக, ஒவ்வொரு call_id-க்கும் பயனர் பதிவு செய்த தனித்தனி இயங்குநிலை சரிபார்ப்பு எழுத்துச் சார்பைத் தூண்டி, அடையாளத் தகவலைப் பெற்ற பிறகு தனித்தனியாக ஒரு PUT கோரிக்கையை மீண்டும் அனுப்பி, base64url அடையாளத் தகவலை HTTP கோரிக்கைத் தலைப்பு c மூலம் நேரடியாக சர்வருக்கு அனுப்புகிறது.

## குறியீட்டு உருவாக்கம் மற்றும் படிப்படியான மேம்பாடு

### சுழற்சி மற்றும் கட்டளைக் குறிப்புகள்

கட்டளை வரி கருவி clap_args அடிப்படையில் குறிப்புகளைப் பகுப்பாய்வு செய்து, குறிப்பிட்ட மூலக் குறியீட்டுப் பொதியில் உள்ள வெளிப்படுத்தப்பட்ட மாட்யூல்கள் மற்றும் சார்புகளைச் சுழற்சி செய்கிறது:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- இடக் குறிப்பு: Rust API மூலக் குறியீட்டுப் பொதி வழி (mod.rs அல்லது lib.rs உள்ள பொதி)
- --rs: உருவாக்கப்படும் Rust கணித எண்கள், வழிசெலுத்தல் இணைப்புகள் மற்றும் விநியோகி ஆகியவற்றின் வெளியீட்டுப் பொதி
- --js: உருவாக்கப்பட்ட முன்னெல் பதப்படுத்தும்/பகுப்படுத்தும் அணுகுமுறைகள், இணைப்பு அணுப்பிரிவுகள் மற்றும் வகை விளக்கங்களுக்கான வெளியீட்டு தரகோப்புறை
- --runtime: உருவாக்கப்பட்ட குறியீட்டில் முன்னெல் இயக்கநேரத்தை இரப்பதற்கான பாதை; இயல்பாக ./_.js
- --icode-pkg: உருவாக்கப்பட்ட குறியீட்டில் icode அடிப்படை இயக்கநேரத் தொகுப்பின் பெயர்; இயல்பாக @i18n.site/icode
- --bigint-type: குறிப்பிட்ட வகை புனைச்சொல்லை BigInt பதப்படுத்தல்/பகுப்படுத்தலுக்கு (u64n அல்லது i64n) மப்பிங் செய்கிறது; காமா பிரித்தல் அல்லது மீண்டும் வழங்குதல் ஆதரவு

### முன்னேற்றமான நிலையான எஞமேஷன் மற்றும் உள்ளீட்டு அளவுரு கட்டமைப்பு உருவாக்கம்

ஒவ்வொரு ஸ்கேனும் முதலில் ஏற்கனவே உள்ள உருவாக்கப்பட்ட கோப்புகளைப் படித்து, அணுப்பிரிவின் முழுப்பெயரை அடிப்படையாகக் கொண்டு அசல் எண்வரிசையை ஒப்பிடுகிறது; புதிய அணுப்பிரிவுகளுக்கு தொடர் எண்வரிசை ஒதுக்கப்படுகிறது, நீக்கப்பட்ட அணுப்பிரிவுகள் குறிப்பீடாக எண்வரிசை அடையாளத்தை நிரந்தரமாக வைத்திருக்க மீண்டும் பயன்படுத்தப் போவதில்லை, எதிர்காலத்தில் ஒத்தப் பெயர் அணுப்பிரிவு மீண்டும் எழுவதாக இருந்தால் அசல் எண்வரிசையைத் தொடர்ந்து பயன்படுத்துகிறது, தீயல் வெளியீடு மற்றும் சூட மீதொடக்கம் காலத்தில் முன்-பதிப்பு/பின்-பதிப்பு சமநிலை இணைவை உறுதிசெய்ய:

```rust
// DON'T EDIT , GEN BY hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

வணிக அணுப்பிரிவுகளுக்கு, கட்டமைப்பு அளவுருக்களைத் தவிர உள்ளீட்டு அளவுருக்கள், கீழ்க்கண்ட விதிகளின்படி தானாகச் செயலாக்கப்படும்:

- வணிக அளவுருக்கள் பூஜ்ஜியமெனில் நேரடியாக காலி கொடுப்பனை அனுப்பு; கூடுதலாக கட்டமைப்பு உருவாக்கப்படாது.
- ஒரே வணிக அளவுரு தானே உருவாக்கப்பட்ட கட்டமைப்பாக இருந்தால் அந்தக் கட்டமைப்பையே நேரடியாக மீண்டும் பயன்படுத்து.
- தனித்த அளவு, கொள்முதல் அல்லது எஞமேஷன் உள்ளீட்டு அளவுருக்களும், பல-அளவுரு அணுப்பிரிவுகளும், உருவாக்கப்பட்ட கோப்பில் மறைவான உள்ளீட்டு அளவுரு கட்டமைப்பைத் தானாக இணைக்கின்றன; இதனால் icode மூலதரவு கீழ்க்குறிப்பு சேர்க்கப்பட்டு, எதிர்காலத்தில் முடிவில் தேர்வு-அளவுருக்களைச் சேர்ப்பது பழைய கிளையண்ட் இணக்கத்தன்மையைப் பாதிக்காது.
- வணிக அணுப்பிரிவு &str அல்லது &[u8] மூலம் அளவுருக்களைப் பெறும்போது, உருவாக்கப்பட்ட உள்ளீட்டு கட்டமைப்பு வாழ்நாள் அளவுருக்களைத் தானாகக் கொண்டு, கோரிக்கை காப்பகத்திலிருந்து பூஜ்ஜிய-நகல் கடன்-பெற்று பகுப்பாய்வு செய்கிறது; முடிவில் தொடர்ச்சியாக வரும் Option அளவுருக்களுக்கு icode இயல்பு-மதிப்பு குறியீடு தானாக இணைக்கப்படுகிறது.

### வகை அணுகல்தன்மை கண்காணிப்பு மற்றும் சரிபார்ப்பு

ஸ்கேனர் ஒவ்வொரு ரூட்டிலும் வெளிப்படுத்தப்படும் இணைப்பின் மூல வகைகளிலிருந்து தொடங்கி, உள்ளீட்டு அளவுருக்கள், திருப்பித் தரும் மதிப்புகள், StreamTx உருப்படிகள் மற்றும் வணிகத் தவறுகள் வழியாக, தொகுப்புகளுக்கும் பணிப்புயல்களுக்கும் இடையே குறிப்பிடப்பட்ட உருவாக்கப்பட்ட கட்டமைப்புகள், எஞமேஷன்கள் மற்றும் வகை-புனைப்பெயர்களைக் கீழ்நோக்கி கண்காணிக்கிறது:

- இணைப்பு மூலம் உண்மையில் அணுகக்கூடிய வகைகளை மட்டுமே உருவாக்குகிறது; உள்ளக தனிப்பட்ட தரவுக் கட்டமைப்புகள் முன்னெல்லுக்கு வெளிப்படுத்தப்படாது.
- பொதுமைப்படுத்தப்பட்ட கட்டமைப்புகள் இணைப்பின் உண்மையான அளவுருக்களின்படி ஒற்றை-நிலை விரிவாக்கம் செய்யப்படுகின்றன; type புனைப்பெயர்கள் தானாக ஊடு-பதிப்பு செய்யப்படுகின்றன.
- ஒத்திசை-முறையிலுள்ள skip மற்றும் மாறிலி default பண்புகள்; இயல்பு-மதிப்பு நிலையான புலத்தில் மதிப்பிட முடியாத சிக்கலான கோவைகளைக் கொண்டிருந்தால், ஸ்கேன் காலத்தில் பிழை தெரிவிக்கப்படும்.
- முழு 64-பிட் துல்லியம் தேவையான முழு எண் வகைகளுக்கு, --bigint-type மூலம் குறிப்பிட்ட புனைப்பெயர்களை BigInt பதிவு-பகுப்பாய்வுக்குப் பொருத்துவதற்கு ஆதரவு வழங்கப்படுகிறது; இது உலாவிகளில் இரு-துல்லியப் பாவீத எண் துல்லிய இழப்பைத் தவிர்க்கிறது.
- அணுகக்கூடிய உருவாக்கப்பட்ட வகைகளில் icode-இன் Encode அல்லது Decode துயர்ப்பு இல்லையெனில், ஸ்கேன் நிலையில் கோப்புப் பாதையை நேரடியாகக் கண்டறிந்து பிழை தெரிவிக்கப்படும்.

### JS வெளியீட்டுக் கட்டமைப்பு மற்றும் குறிப்புகளின் ஊடு-பதிப்பு

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) இன் நிலையான-தொகுப்பு பாணியை அடிப்படையாகக் கொண்டு, தூய Rust மூலம் முன்னெல் குறியீட்டு உருவாக்கம் செயல்படுத்தப்படுகிறது; தாய் Node அல்லது Bun இயக்கநேர தொடர்புகள் தேவையில்லை:

- கட்டமைப்புகளும் துணை-வரிசைகளும் நெருக்கமான இட-வரிசை வெளிப்பாட்டைத் தொடர்ந்து பயன்படுத்துகின்றன; தொகுப்பு-காலத்தில் மீண்டும் பயன்படுத்தப்படும் அசல் கூட்டு-சார்புகள் பகிரப்பட்ட _e.js மற்றும் _d.js-இலிருந்து எடுத்துச் செல்லப்படுகின்றன; ஒரே கையொப்ப வகைகள் தானாக மீள்-ஏற்றுமதி செய்யப்பட்டு மீண்டும் பயன்படுத்தப்படுகின்றன, இது பொதி-அமைப்பாளரின் தேவைக்கேற்ப துளச்சல்-வழக்கு அகற்றலுடன் இணைகிறது.
- கட்டமைப்புகளுக்குப் புல-இன்டெக்ஸ் மாறிலி உருப்படிகளை ஒத்திசைவாக உருவாக்குகிறது; இது வரிசை-பிரித்தலையும், இன்டெக்ஸ் மாறிலிகள் மூலம் பெயரின்படி புலங்களை அணுகுவதையும் ஆதரிக்கிறது, மேலும் பூஜ்ஜிய-உருப்பு சுற்று-செலவைப் பேணுகிறது.
- கொடுப்பனமற்ற எஞமேஷன்கள் பெயரிடப்பட்ட முழு-எண் மாறிலி உருப்படிகளை உருவாக்குகின்றன; கொடுப்பனமுள்ள எஞமேஷன்கள் அடையாளம் காணக்கூடிய துணை-வரிசை சேர்க்கைகளை உருவாக்குகின்றன; வணிகத் தவறு எஞமேஷன்களும் கட்டமைப்புகளும் தொடர்புடைய அழைப்புகளின் தவறு-பகுப்பாய்விகளுடன் தானாக இணைக்கப்படுகின்றன.
- ஒவ்வொரு இணைப்புக் கோப்பும் ./_.js-இலிருந்து அடிப்படை அழைப்பு அலகுகளை இரப்பது; அணுப்பிரிவு எண், உள்ளீட்டு-அளவுரு பதப்படுத்தி, வெளியீட்டு-அளவுரு பகுப்படுத்தி மற்றும் தவறு-பகுப்படுத்தி ஆகியவற்றைத் தானாக இணைக்கிறது.
- முழுமையான .d.ts அறிவிப்புக் கோப்புகளையும் ஒத்திசைவாக உருவாக்குகிறது; TypeScript-இன் பெயரிடப்பட்ட துணை-வரிசைகளைப் பயன்படுத்தி அனைத்துப் புலப் பெயர்களையும், புல-இன்டெக்ஸ் மாறிலி வகைகளையும், எஞமேஷன் மாறுபாட்டு வரையறைகளையும் பாதுகாக்கிறது.
- Rust மூலக் குறியீட்டில் உள்ள ஆவணக் குறிப்புகளைப் பிரித்தெடுத்து, உருவாக்கப்பட்ட .js மற்றும் .d.ts கோப்புகளில் உள்ள அணுப்பிரிவுகள், அளவுருக்கள், கட்டமைப்புகள், புலங்கள் மற்றும் எஞமேஷன் மாறுபாடுகளுக்குத் தானாக ஊடு-பதிப்பு செய்கிறது.

## முன்னெல் மனித-பயன்பாட்டு-வசதி

### இயக்கநேர அமைப்புகள்

முன்னணி இயக்கநேர ./_.js State, StatusError மற்றும் பின்வரும் சூழல் அமைப்பு இழை-அமைப்புகளை வெளியிடுகிறது:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// API அடிப்படை முகவரியை அல்லது ரூட் முன்னொட்டை அமை
setBase('/api')

// தேர்வு: இணை-பதிப்பின் மேல்வரம்பை மாற்று (இயல்பு: ஒரு பதிப்பில் அதிகபட்சம் 64 உருப்படிகள், 256 KiB)
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// அசைவற்ற சரிபார்ப்பு குறியீட்டு உண்டியல் தர்க்கத்தைப் பதிவு செய்; ஒவ்வொரு தூண்டலும் தனி அழைப்பு, இணைக்கப்படாது
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// பரந்த நிலை-கோடி இழை-அமைப்பைப் பதிவு செய்; திருப்பித் தரும் மதிப்பு பதிவு-நீக்கத்திற்குப் பயன்படுத்தலாம்
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### வணிக அழைப்புகள் மற்றும் தானியங்கி இணை-பதிப்பு

உருவாக்கப்பட்ட முன்னணி அணுப்பிரிவுகள் சாதாரண அசைவற்ற அணுப்பிரிவுகளுடன் ஒத்திருக்கின்றன; இயக்கநேரில் ரூட் அடிப்படையில் அனுப்பப்பட வேண்டிய குறுக்குப்பட்டியல் பராமரிக்கப்படுகிறது, மேலும் கடைசித் தேர்வு-அளவுரு மூலம் signal மற்றும் headers-ஐ அனுப்பவும் ஆதரிக்கிறது:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// ஒரே நிகழ்வு-சுழற்சியில் ஒரே ரூட்டிற்கு அனுப்பப்படும் அழைப்புகள் மைக்ரோ-பணி மூலம் தானாக ஒரே PUT-ஆக இணைக்கப்படுகின்றன
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// விளக்கப்படுத்தல் அல்லது கட்டமைப்பு இன்டெக்ஸ் மாறிலிகள் மூலம் புலங்களை அணுகலாம்; கூடுதல் சுற்று-உருப்படி இல்லை
const [uid, name] = user
console.log(uid, name, user[User.name])

// வலுவான வகை வணிகத் தவறுகள் தானாகப் பகுப்பாய்வு செய்யப்பட்ட பிறகு வீசப்படுகின்றன
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('கடவுச்சொல் பிழை')
  }
}

// சேவையக ஸ்ட்ரீமிங் திருப்பம் AsyncIterable-ஐத் திருப்புகிறது; AbortSignal மூலம் முன்மொழிந்த நிறுத்தத்தை ஆதரிக்கிறது
const ac = new AbortController()
for await (const chunk of complete('வணக்கம்', { signal: ac.signal })) {
  processChunk(chunk)
}
```

இணை-பதிப்பு மற்றும் நேரடி-அனுப்பு விதிகள்:

- ஒரே ரூட்டின் ஒரு-அழைப்புகள் குறுக்குப்பட்டியலில் சேர்க்கப்பட்டு, முதல் உருப்படி சேர்க்கப்படும்போது மைக்ரோ-பணி அமைப்பதன் மூலம் ஒரே நேரத்தில் இழுக்கப்படுகின்றன; குறுக்குப்பட்டியல் உருப்படிகளின் எண்ணிக்கை அல்லது பதிவு-பைட் எண்ணிக்கை மேல்வரம்பை அடையும்போது உடனடியாக முன்கூட்டியே அனுப்பப்படுகின்றன.
- சரிபார்ப்பு குறியீட்டு கோரிக்கைத் தலை c-ஐக் கொண்ட மீள்-அழைப்புகள், ஒரு பதிப்பின் பைட் வரம்பை மீறும் மிகப்பெரிய கொடுப்பனவுகள் மற்றும் சேவையக ஸ்ட்ரீமிங் அழைப்புகள் தானாக இணை-பதிப்பு குறுக்குப்பட்டியலைத் தவிர்த்து, தனி PUT கோரிக்கைகளைத் தொடங்குகின்றன; இதனால் முன்னணி ஸ்ட்ரீமிங் கோரிக்கையை ரத்து செய்யும்போது ஒரே பதிப்பிலுள்ள சுருக்கமான அழைப்புகள் தவறாகத் துண்டிக்கப்படாமல் தவிர்க்கப்படுகிறது.

## இயக்க சாட்சியப் புதைகுழி

பல-வலைப்பதம் TLS மற்றும் QUIC சூழல்களுக்காக, சாட்சியப் பதிவேற்ற ஒப்பந்தம் மற்றும் ஒரு-கோர் பூஜ்ஜிய-பூட்டு புதைகுழி வழங்கப்படுகிறது:

- தனிப்படுத்தப்பட்ட சேமிப்பக அணுகல்: hio_cert_trait::CertLoader Send கட்டுப்பாட்டைக் கோருவதில்லை; அடிப்படை அடுக்கு நேரடியாக ஸ்ரெட்-உள்ளூர் இணைப்பு-குளங்களை வைத்திருக்கலாம்; load தேர்வுச் செய்யக்கூடிய SNI-ஐ ஏற்கிறது (SNI இல்லையெனில் CertScope::Default-ஐ திருப்பலாம்), மேலும் Exact மற்றும் Wildcard வரம்புகளை ஆதரிக்கிறது.
- இணை-இணைப்பு மற்றும் நீக்கம்: hio_cert::CertStore ஒரு-கோர் Rc மூலம் பகிரப்படுகிறது; இணை-வர்த்தமான ஒரே-வலைப்பதம் குளிர்-பதிவுகள் ஒரே மூல-மறு-அணுகலாக இணைக்கப்பட்டு நேர-எல்லைக்குட்படுகின்றன; S3-FIFO மற்றும் LRU நீக்குதல் கொள்கைகள், காலி-முடிவுகள் மற்றும் தவறு-எதிர்-புதைகுழி, மற்றும் பின்னணி நேர-அடிப்படையிலான சுத்திகரிப்பு ஆகியவற்றை ஆதரிக்கிறது.
- காலாவதியானதைப் பாதுகாப்பாக நீக்குதல்: சாட்சியப்பத்திரம் காலாவதியானதாகக் கண்டறியப்பட்டால், இலை சாட்சியப்பத்திரத்தின் SHA-256 விரல்-குறியீட்டைக் கொண்ட ExpiredCert-ஐ CertLoader::remove-க்கு அனுப்புகிறது; இதனால் இணை-மறு-சொந்தப்படுத்தல் சூழல்களில் புதிய சாட்சியப்பத்திரங்கள் தவறாக நீக்கப்படுவது தவிர்க்கப்படுகிறது.
- மத்திய-தள மறுபயன்பாடு: ஒரே CertStore resolve_tcp மற்றும் resolve_quic மூலம் முன்கூட்டியே அமைக்கப்பட்ட ALPN பட்டியலின்படி TCP மற்றும் QUIC சேவையக அமைப்புகளை உருவாக்கி புதைகுழியில் வைக்கிறது, மேலும் SniResolve இணைப்பை நேரடியாக TLS கைபிடிப்புடன் இணைக்கிறது.

## அமைதியான மூடுதல் மற்றும் பூஜ்ஜிய-இடைவெளி மறுதொடக்கம்

### நிறுத்த சமிக்ஞை மற்றும் இணைப்பு வெற்றி

சர்வர் hio_signal::ShutdownFlag (Server::with_shutdown_flag அல்லது மேன் Server::with_ctrl_c) மூலம் இடைநிறுத்தல் மற்றும் முடிவு சிக்னல்களைக் கண்காணிக்கிறது:

- சிக்னல் பெற்றவுடன் புதிய இணைப்புகளை உடனடியாக நிறுத்தி, வெற்று நீண்ட நேர இணைப்புகளை விழிப்பூட்டி மூடுகிறது; அதே நேரத்தில் செயலில் உள்ள HTTP/2 மற்றும் HTTP/3 இணைப்புகளுக்கு GOAWAY ஃபிரேம்களை அனுப்பி, கிளையன்ட்களை மாற்றுமாறு அறிவிக்கிறது.
- நடைமுறையில் உள்ள கோரிக்கைகளும் செயலில் உள்ள ஸ்ட்ரீம்களும் drain_timeout காலவரையில் இயல்பாக முடிவடையக் காத்திருந்து, காலம் முடிந்த பிறகு மீதமுள்ள இணைப்புகளை ஒழுங்காக மீட்டு, புரோசஸை முடிக்கிறது.

### Linux ஹாட் ரீஸ்டார்ட் மற்றும் systemd ஒத்துழைப்பு

Linux-இல் ஒவ்வொரு கர்னுக்கும் தனி நிகழ்வு சுழற்சி கட்டமைப்பை நோக்கமாகக் கொண்டு, hio_restart மற்றும் hio_quic_dcid ஆகியவற்றின் ஒருங்கிணைந்த செயல்பாட்டின் மூலம் பேக்கெட் இழப்பின்றி ஹாட் ரீஸ்டார்ட்டை அடைகிறது:

- கர்னல் பிரிப்பு மற்றும் TCP மாற்றம்: ஒவ்வொரு வேலை கோரும் SO_REUSEPORT மூலம் போர்ட்டைக் கண்காணிக்கிறது; Linux-இல் KernelRouter பகிரப்பட்ட மேப்பிங் அட்டவணையை உருவாக்கி BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) ஐ மவுண்ட் செய்கிறது; புதிய இன்ஸ்டன்ஸ் தயாரான பிறகு active_gen தலைமுறையை மாற்றி புதிய இணைப்புகளைப் புதிய புரோசஸுக்குள் நுழைகிறது, net.ipv4.tcp_migrate_req உடன் இணைந்து இன்னும் accept செய்யப்படாத ஹேண்ட்ஷேக் இணைப்புகளை மாற்றுகிறது.
- DCID அடிப்படையிலான QUIC வழித்தடம்: QUIC சர்வர் மேஜிக் நம்பர் பதிப்பு, தலைமுறை எண் மற்றும் வேலை கோரு எண் ஆகியவற்றை இலக்கு இணைப்பு அடையாளமான DcidRoute இல் குறியாக்குகிறது; மேம்பாட்டு காலத்தில், eBPF நிரல் நீண்ட தலை ஹேண்ட்ஷேக் பேக்கெட்டைப் புதிய தலைமுறைக்கு வழங்கி, பழைய தலைமுறையைக் கொண்ட குறுங்கோல் பேக்கெட்டைப் பழைய புரோசஸின் தொடர்புடைய கோருக்குத் திருப்பி அனுப்புகிறது; பழைய புரோசஸ் HTTP/3 GOAWAY ஐ வழங்கி கிளையன்ட்களை மாற்றுமாறு வழிநடத்துகிறது.
- systemd ஒத்துழைப்பு செயல்முறை: சர்விஸ் யூனிட் Type=notify முறையைப் பயன்படுத்தி, SdNotify மூலம் systemd க்கு Ready, Reloading மற்றும் Stopping நிலைகளை அறிவிக்கிறது; பின்னர் Unix டொமைன் சாக்கெட் வழியாக BPF மேப்பிங் அட்டவணையின் ஃபைல் விவரக்குறிப்புகளை ஒப்படைத்த பிறகு, பழைய இன்ஸ்டன்ஸை வெற்றுச் செய்ய அறிவிக்கிறது.
- உருவாக்கு இயந்திரங்கள் மற்றும் கட்டுப்படுத்தப்பட்ட சூழல்களுக்கான பின்னோக்கி மாற்றம்: macOS அல்லது CAP_BPF / CAP_NET_ADMIN அனுமதிகள் இல்லாத சூழல்களில், Unix டொமைன் சாக்கெட் வழியாக SCM_RIGHTS (handoff_listener) மூலம் கண்காணிப்பு ஃபைல் விவரக்குறிப்புகளை ஒப்படைக்கும் முறைக்குத் தானாக மாறி, GOAWAY உடன் இணைந்து இணைப்புகளை வெற்றுச் செய்கிறது.
