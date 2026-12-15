# hio_api

በhio thread-local async runtime እና በ[icode](https://atomgit.com/i18n-site/rs/tree/main/icode) columnar binary codec ላይ የተገነባ የተዋሃደ HTTP (HTTP/1.1, HTTP/2, HTTP/3)፣ ዳይናሚክ ሰርተፍኬት ካሽ፣ እና streaming batch-processing ፍሬምወርክ።

ሁሉም RPC ጥያቄዎች በሁሉም ጊዜ PUTን ይጠቀማሉ፤ ግብዓቶች፣ ውጤቶች፣ እና የንግድ ስህተቶች በሙሉ በicode ይኮድ ይደላሉ። አንድ ጥያቄ multiplexed concurrent invocations እና server-side streaming pushን ይደግፋል፤ እንዲሁም በንጹሕ convention-based፣ zero-macro scanning አማካይነት የተጨመረ enum እና browser-side calling module በራሱ ይፈጠራሉ።

## የንድፍ ዓላማዎች

- የተዋሃደ multi-protocol server: HTTP/1.1 በመደበኛነት ይሰጣል፤ TLS፣ HTTP/2 (በሙሉ in-house QUIC)፣ እና HTTP/3 ግን በfeatures አማካይነት በጥያቄ ይቀጠራሉ፤ ወጥ routing እና streaming response abstraction ያቀርባል።
- Thread-local lock-free architecture: የhioን per-core exclusive event-loop model ይወርሳል፤ hot paths cross-core locks፣ atomic operations፣ ወይም dynamic-dispatch boxingን አያስገቡም፤ የmiddleware chain ደግሞ በcompile time monomorphized ይደረጋል።
- Grouped batch processing እና multiplexed streaming: በroutes ላይ የራሱን independent middleware መጫን ይደግፋል። ወደ ተመሳሳይ route የሚደረጉ concurrent calls በአንድ PUT ውስጥ ይጠቃለላሉ፤ serverፎ በተመሳሳይ ጊዜ ያስፈጽማቸው እና በexplicit frame-delimited streaming በመጨረሻ ሁኔታቸው መሠረት ይመልሳቸዋል፤ እንዲሁም ለአንድ call continuous server-side pushes ይደግፋል።
- Write-head barrier mechanism: code generatorፎ በcompile time interface signaturesን ለSetCookie ወይም SetHeader በመመርመር RpcHandler::writes_headን ይፈጥራል። Serverፎ ሁሉም write-head calls እስኪጠናቀቁ ድረስ የresponse headersን ማስገለል ይደርጋል፤ ከዚያም headersን ያዋህዳል እና streaming outputን ይቀጥላል።
- Single-core lock-free dynamic certificate cache: በSNI አማካይነት በጥያቄ ይጫናል እና concurrent requestsን ያዋህዳል፤ wildcard sharing እና expiry callbacksን ይደግፋል። ተመሳሳይ cache instance በALPN መሠረት የTCP እና የQUIC server configurationsን በየበኩሉ ያመነጫል።
- Pure-convention, zero-macro code generation: የRust syntax parsingን በመጠቀም convention directory እና public async functionsን ይመርምራል፤ IDs በድጋሚ ሳይጠቀሙ function enumeration እና dispatcherን በቀስታ ይጠብቃል፤ እንዲሁም on-demand tree-shakable JS modules እና ከ[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) ጋር የሚዛመዱ ሙሉ type declarationsን ይፈጥራል።
- ለስላሳ አውቶማቲክ ባች ማድረግ እና CAPTCHA እንደገና ማስጀመር፦ የዳሳሹ ራይትይም በየመንገዱ ማይክሮታስኮችን በራሱ ወደ ባች ያዋህዳል፤ በአገልጋይ ወገን የሚሰሩት ስትሪሚንግ ጥሪዎች በተናጠል ይላካሉ እና ማሰረዝን ይደግፋሉ። የCAPTCHA ሁኔታ ኮድ ሲነሳ፣ ፖፑፖች አይዋሃዱም፤ እያንዳንዱ ጥሪ በጥሪ ሄደሮች አማካኝነት የሚመለሱትን መረጃዎች በመጠቀም በተናጠል እንደገና ይሞከራል።
- ዜሮ-ዝምታ የሆነ እንደገና መጀመር እና ለስላሳ ማጥፋት፦ ለሥራ ማጠናቀቅ የሚያስችል ShutdownFlag ምልክትን ያካትታል፤ እንዲሁም በLinux ላይ ከsystemd ጋር በመተባበር፣ TCP ሽግግርን እና በDCID ኢንኮዲንግ ላይ የተመሠረተን የከርነል ደረጃ QUIC መንገድ ማወቂያን ጨምሮ፣ ምንም ፓኬት ሳይጠፋ የሙቅ እንደገና መጀመር ፍሰትን ይሰጣል።

## የሞዱል አደራደር

ይህ የሥራ ቦታ የላይኛው ደረጃ RPC ስብስብን ብቻ ይይዛል፦

- core (hio_api_core)፦ በicode ላይ የተመሠረተ የስትሪሚንግ ባች ማቀናበሪያ ከርነል ሲሆን፣ ግልጽ የምላሽ ፍሬም መዋቅርን፣ State ሁኔታ ኮዶችን፣ Ctx የጥሪ ዐውድ እና የባህሪ መዳረሻን፣ በእያንዳንዱ ባች የኤክስትራክተር ካሽን፣ RpcHandler::writes_head የጽሑፍ-መነሻ መሰናክልን እና StreamTxን ይገልጻል።
- cookie (hio_api_cookie)፦ የመሣሪያ Cookie መካከለኛ ሎጂክ እና DeviceId ኤክስትራክተር፤ አንድ i Cookie ቋሚ ርዝመት ያለው መለያ እና የተሰጠበትን ቀን ይይዛል።
- captcha (hio_api_captcha)፦ የCaptcha እንደገና ማስጀመር መረ
- gen (hio_api_gen / hio-api-gen)፦ የRust ሲንታክስን የሚያጠናና የኮድ ምርትን የሚያከናውን CLI መሣሪያ ሲሆን፣ ኦግመንቶቹን በclap_args አማካይነት በመተንተን በቀስታ የሚያረጋገጥ Func enum፣ የሰርቨር ወገን ዲስፓችር፣ የፍሮንትኔል ኮዴክ ሞዱሎች እና የታይፕ መግለጫዎችን ያመነጫል።
- js፦ በዳሳሽ ወገን የሚሠራው _.js ራይትማል ሲሆን፣ በማይክሮታስክ ላይ የተመሠረተ በራሱ የሚያዋሃድ የባች ቅደም ተከተል፣ የስትሪሚንግ ፍሬም ትንተና፣ ከሌሎች ሁለገብ የሚነጻ የcaptcha እንደገና ሙከራ እና የስቴታስ ኮድ ሁክዎችን ይሰጣል።

## የቤክኔል ምቾት

### በሙሉ በመደበኛነት የተመሠረተ፣ ዜሮ ማክሮ የሌለው የኢንተርፌስ ግለጻ

የ[hpc](https://github.com/i18n-site/hpc)ን የዳይሬክቶሪ መደበኛነት በመከተል፣ ከሩት በታች ያሉ ህዝባዊ ስብሞዱሎች ይፈተሻሉ እና ከመንገድ ቡድኖች ጋር ይዛመዳሉ፤ በአንድ ስብሞዱል ውስጥ ያሉ ህዝባዊ async ፈንክሽኖችም በቢዝነስ ፈንክሽኖች ላይ የፕሮሲዩራል-ማክሮ አኒዬሽኖችን ሳይፈልጉ በቀጥታ እንደ ኢንተርፌሶች ይቀርባሉ።

ለምሳሌ፣ የዳይሬክቶሪ ማዛመጃ እንደሚከተለው ነው፦

- በapi/mod.rs ውስጥ ያለው pub mod pub_api እንደ የሮውቲንግ ሞዱል gen::pub_api ይቀርባል
- በapi/auth.rs ውስጥ ያለው pub async fn signin በዚያች ቡድን በታች እንደ ኢንተርፌስ ይቀርባል።

ፓራሜትሮች በሲንታክስ ትንተና ወቅት በታይፕ መሠረት በራሳቸው ይመደባሉ፦

- የፍሬምወርክ ፕሪሚቲቮችና ሃንድሎች፣ እንደ &Ctx፣ SetCookie፣ SetHeader እና StreamTx፣ በፍሮንትኔል የፓራሜትር ዝርዝር ውስጥ አይካተቱም።
- ኤክስትራክተሮች በአንድነት በExt አማካይነት ይገለጻሉ፣ ለምሳሌ Ext(user): Ext<AuthUser>፤ የንግድ ዓይነቶች ሙሉ መንገዶችን ይጠቀማሉ፣ ለምሳሌ Ext<hio_srv_mw::Ip>፣ Ext<hio_api_cookie::DeviceId>፣ በሰርቨር-ጎን ኮንቴክስት በራስ-ራሱ ይወጣሉ።
- የቀሩት ሁሉም ፓራሜትሮች በመግለጫ ቅደም-ተከተል ወደ ፊት-ጎን ጥሪ አርጉመንቶች ይመደባሉ፣ ሙሉው ፔይሎድም እንደ icode ይላካል።

የንግድ ፋንክሽን ምሳሌ፦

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

// አንድ-ጥሪ፦ የተለየ የስህተት ዓይነት ሲያስፈልግ አለመኖሩ ሁለተኛውን ጄኔሪክ ፓራሜትር ይተዉ።
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// የተለዩ ኤክስትራክተሮች እና በጠንካራ-ዓይነት የተደረጉ የንግድ ስህተቶች።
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

// የጽሕፈት-ራስ መገናኛ፦ ሲግኔቸሩ SetCookie ወይም SetHeaderን ሲያካትት በተፈጠረው writes_head ውስጥ እንደ እውነት ይመለከታል
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  ኩኪ: SetCookie,
  ኢሜይል: String,
  የስለት ቃል: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // የCAPTCHA ስቴታስ ኮድን ከተመረጠ ተግባር ጭነት ጋር ይመልሳል።
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // የንግድ ስህተቶች በራሳቸው በጠንካራ ዓይነት የተደረጉ የስህተት ፍሬሞች ይለወጣሉ።
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// የሰርቨር-ሳይድ ስትሪሚንግ ማስተላለፍ: በStreamTx አማካይነት በተከታታይ ግብዓቶችን ይለቃል።
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // የክላይንት ግንኙነት ሲቋረጥ፣ send ስህተት ይመልሳል፤ በቅጽበት ይወጣ እና የከፍተኛውን ተግባር ይለቅቅ።
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### የማውጫዎች እና በባች ውስጥ የማስቀመጥ

ተመሳሳይ ጊዜ የሚከናወኑ ጥሪዎች በተመሳሳይ ባች ውስጥ የጥያቄውን ሁኔታ Ctx ይካፈላሉ። አንድ የተለየ ማውጫ Extractን ሲተገብር፣ በTypeId በተደረገ መልኩ በቀጥታ-አካል ሁኔታ ውስጥ ይቀመጣል፤ ይህም ብዙ ተመሳሳይ ጊዜ የሚከናወኑ ንዑስ ጥሪዎች የመግቢያ ሁኔታን ወይም የዳታቤዝን በተደጋጋሚ እንዳይጠይቁ ይከላከላል።

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    አንድ user ካለ፣ load_session(device.bin()).await?ን ይዙ፤ ካልኖረ ግን፦
      // በአሁኑ ጊዜ የሚከናወነውን ንዑስ ጥሪ በፍሬምወርክ የሁኔታ ኮድ በቀጥታ አቋርጡ።
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### የራስ-ሰነድ መከላከያ እና ተመሳሳይ ማስፈጸም

የHTTP ምላሽ ራስ-ሰነዶች ከመጀመሪያው የሰውነት ክፍል በፊት መላክ አለባቸው፤ ካልሆነ ሰርቨሩ Set-Cookie መላክ አይችልም።

የኮድ ጀነሬተሩ በንግድ ፈንክሽን ምልክቶች ላይ በመመሥረት RpcHandler::writes_head(&self, func_id: u32) -> boolን ያመነጫል፤ ሰርቨሩም ባችው የራስ-ሰነድ ጥሪዎችን ይዞ ወይም አለመያዙን በመመርኮዝ የውጤት ሁነታውን ይቀይራል፦

- ለራስ-ሰነድ መገናኛዎች የሌላቸው መደበኛ ባች፣ ከፊት ለፊት ያለው ሚድልዌር HTTP ምላሽ ራስ-ሰነዶችን ከጻፈባቸው ወዲያውኑ ያፍላል፤ ንዑስ ጥሪዎችም በተመሳሳይ ጊዜ ተሰርተው ፍሬሞችን በተጠናቀቁበት ቅደም ተከተል ይመልሳሉ።
- ባችው የራስ-ሰነድ መገናኛዎችን ሲይዝ፣ ሁሉም ንዑስ ጥሪዎች አሁንም በተመሳሳይ ጊዜ ይጀምራሉ፤ የHTTP ምላሽ ራስ-ሰነዶችን ማፍላት ግን ሁሉም የራስ-ሰነድ ጥሪዎች እስኪጠናቀቁ ድረስ ይዘገያል፤ ከቀደሙ የተጠናቀቁ መደበኛ ጥሪዎች ፍሬሞች በሜሞሪ ቡፈር ውስጥ ይቀመጣሉ። የመጨረሻው የራስ-ሰነድ ጥሪ ሲጠናቀቅ ወይም በቀደመ ጊዜ ሲወጣ፣ የምላሽ ራስ-ሰነዶቹ ይዋሃዳሉና ወዲያውኑ ይላካሉ፤ ቡፈሩም ባዶ ሆኖ ቀጥተኛው የስትሪም ውጤት ይቀጥላል።

### መንገድ ማስተላለፍ፣ ሚድልዌር እና ማስጀመር

መንገድ ማስተላለፉ በሰንሰለት ላይ የተመሠረተ ጄኔሪክ ማሰባሰብን ይጠቀማል፤ ቀላል HTTP መንገዶችን እና በቡድን የሚሰሩ የባች ማስፈጸም መንገዶችን በአንድ ላይ ለመያዝ ይደግፋል፤ ሁሉም መንገዶችና ሚድልዌሮች በኮምፓይል ጊዜ ሞኖሞርፊድ ሆነው ያለ ዳይናሚክ ዲስፓች ከባድነት ይሰራሉ፤ ንብርብሮቹ በመዝገቢያ ቅደም ተከተል ከውስጥ ወደ ውጭ ይሸፍናሉ፤ በኋላ የተመዘገቡ ንብርብሮች በውጫዊው ወገን ተቀምጠው ጥሪዎችን በመጀመሪያ ይቀበላሉ።

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // የሕዝብ ቡድን፦ የመሣሪያ መለያ Cookie ሚድልዌርን ይጫኑ
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // የማረጋገጫ ቡድን፦ ወደ ዋናው መንገድ ከመዋሃዱ በፊት ራሱን ለብቻው የሚሰራ ሚድልዌርን በምርጫ ያያዙ
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // መደበኛ HTTP መንገድ።
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // የሚካፈሉ ውጫዊ ሚድልዌሮች።
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // የሌላ ምንጭ የመሣሪያ ኩኪዎች ማረጋገጫዎች በግልጽ እንዲቀረጹ ይጠይቃሉ
        .with_credential(true)
        // የካፕቻ እንደገና ማስተላለፍ ሄደር በግልጽ ለመፍቀድ ይጠይቃል
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls
    .with_ctrl_c()
    .serve(app)
    .await
}
```

የመሠረቱ hio_srv::Server ለዳራው በግልጽ የተገልጹ መግቢያ ነጥቦችን Server::on(core, addr) እና Server::with_listener(listener) ይሰጣል፤ h3 ባህሪው ሲነቃ፣ with_alt_svc እና serve_h3(app, h3_cfg) በተመሳሳይ ፖርት በአንድ ጊዜ HTTP/1.1፣ HTTP/2 እና HTTP/3ን ለማስተናገድ ያስችላሉ፣ ተመሳሳይ ሮውቲንግ፣ ሚድልዌር እና የመቁረጫ ፍላጎትን በመጋራት።

### ሚድልዌር እና የጥያቄ መሣሪያዎች

ከ[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) እና [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) ወደ ትሬድ-ሎካል ሚድልዌር እና ኤክስትራክተሮች የተጣራ። የመሣሪያ ኩኪዎችን `hio_api_cookie`፣ ለአጠቃላይ ዓላማ የሚሆን የHTTP ሚድልዌርን `hio_srv_mw`፣ የካፕቻ መረጃን ደግሞ `hio_api_captcha` ይሰጣሉ፦

- CookieI፦ እሴቱ አሥራ ስድስት ባይት የመሣሪያ መለያ እና አራት ፊደላት የሆነ ቋሚ የመስጫ ቀን የሚያካትት አንድ i ኩኪ ይጠቀማል፤ ሲጎድል ወይም ቅርጹ ሲሳሳት፣ የዘፈቀደ ባይቶች ተፈጥረው base64url-ኢንኮድ በሆነ ሁኔታ ይላካሉ፤ ባህሪያቱም HttpOnly፣ Secure፣ Path=/፣ Partitioned እና ከአራት መቶ ቀናት በላይ የማይሆን የመጨረሻ ጊዜ ናቸው።
- ራስ-ሰር ማሻሻያ፦ የመስጫው ቀን ከመደበኛው ~12 ቀናት የማሻሻያ ጊዜ ሲያልፍ ወይም ወደ ወደፊት ጊዜ ሲወድቅ፣ ተመሳሳዩ i በተሻሻለ የመስጫ ቀን እንደገና ይሰጣል፤ በዚያን ጊዜ ውስጥ ለሚመጡ ጥያቄዎች ምንም የምላሽ ሄደር አይጻፍም። የኤጅ ፕሮክሲዎች የመጀመሪያዎቹን 22 ፊደላት እንደ ቋሚ የመንገድ መለያ ይጠቀማሉ።
- የዶሜይን ፖሊሲ፦ በመደበኛነት CookieDomain::AUTO_TLDን ይጠቀማል፤ ይህም ከጥያቄው Host የሚመጣውን የመጨረሻ የህዝብ-ስፒራስ ምልክት ይወስዳል (በwith_tld_level ሊስተካከል ይችላል)፤ ለተወሰነ ቋሚ ዶሜይን CookieDomain::fixed እና ለአሁኑ Host ብቻ CookieDomain::HOST_ONLYም ይደገፋሉ።
- RealIp፦ በመደበኛነት የፕሮክሲ ሄደሮች አይታመኑም፤ .trusted() ከተጠቀሰ በኋላ፣ የደንበኛው እውነተኛ አድራሻ በCF-Connecting-IP፣ X-Real-IP፣ X-Forwarded-For ቅደም ተከተል ይወሰናል፤ ምንም ሄደር ካልተስማማ ወይም እምነት ካልተቀላቀለ ደግሞ ወደ የግንኙነት ጎራ አድራሻ ይመለሳል።
- CaptchaToken፦ ከretry ሄደር c ውስጥ ያለውን base64url የካፕቻ መረጃ ያንብብ እና ለAPI ማረጋገጫ ወደ context ያስገባዋል።
- Cors: CorsOrigin::Any, CorsOrigin::Echo እና CorsOrigin::Fixedን ይደግፋል፤ የOPTIONS preflight ጥያቄዎችን በራስ-ሰር ይይዛል እና 204 ይመልሳል፤ በነባሪ ሁኔታ content-type ብቻ ይፈቀዳል፣ የcaptcha ሄደር ደግሞ በallow_header(hio_api_captcha::CAPTCHA_HEADER) ይጨመራል።
- BodyLimit: የጥያቄው አካል ባይት ርዝመት ገደብን በመድረክ ደረጃ ይገመግማል፣ ገደቡ ሲበላሹ 413 Payload Too Large ይመልሳል።
- TraceLog: ተዛማጁ የInfo መዝገብ ግብይት ሲነቃ፣ የእያንዳንዱን ጥያቄ ዘዴ፣ መንገድ፣ የሁኔታ ኮድ፣ የጎረቤት አድራሻ እና በማይክሮሰከንድ የሚለካ ርዝመት ይመዘግባል።

## የWire ፕሮቶኮል እና የሁኔታ ኮዶች

### የጥያቄ እና ምላሽ ማዕቀፍ

የጥያቄው ዘዴ በPUT ተወስኗል፤ አካሉም በicode የተዋቀረ አንድ CallLi ነው፦

- id_li: የጥሪ ቅደም ተከተል ቁጥሮች ዝርዝር፤ ቅደም ተከተል ቁጥሮች በተመሳሳይ ባች ውስጥ ልዩ ናቸው።
- func_li: የፈንክሽን enum ኦርዲናሎች ዝርዝር
- arg_li: ለተዛማጅ አርጉመንቶች በicode የተዋቀሩ የባይት ፓይሎቶች ዝርዝር

ምላሹ HTTP 200 ይመልሳል፤ በHTTP/1.1 Transfer-Encoding: chunked ውስጥ ወይም በHTTP/2 እና HTTP/3 DATA ስትሪም ውስጥ ግልጽ በርዝመት-ተኮር ማዕቀፍ ይጠቀማል፤ ትርጓሜው ከትራንስፖርት-ደረጃ የክፍል ማከፋፈያ ወሰኖች ጋር የተለዋጩ ነው፦

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

በተመሳሳይ ባች ውስጥ የተለያዩ call_idዎች በእውነተኛ የማጠናቀቂያ ቅደም ተከተል ይመለሳሉ፤ በአገልጋይ ወገን ያለው የስትሪሚንግ ጫፍ ለተመሳሳይ call_id ተከታታይ ብዙ StreamItem ፍሬሞችን ያሳድራል፣ ከዚያም StreamEnd ወይም የስህተት ፍሬም ይከተላል። call_id 0 ሲሆን፣ የመተርጎም ስህተት፣ የቁጥር መግጨት ወይም የመጠን ገደብ መበላሸት እንደሆነ የባች-ደረጃ የማዕቀፍ ስህተትን ያመለክታል።

### የሁኔታ ኮድ ትርጓሜዎች

መሠረታዊው ውክልና ለየቅድሚያ የጥሪ ሁኔታ u8ን ይጠቀማል፤ ፍሬምወርኩ የሚከተሉትን ትርጓሜዎች ይይዛል፦

- Ok: የአንድ ጥሪ ጥያቄ ተሳክቷል፤ ፓይሎቱ የመመለሻውን ውጤት icode ባይቶች ናቸው
- StreamItem: የስትሪሚንግ አንድ የውሂብ ንጥረ ነገር፤ ፓይሎቱ የንጥረ ነገሩን ዓይነት icode ባይቶች ናቸው
- StreamEnd: ስትሪሚንጉ በመደበኛ ሁኔታ ተጠናቋል፤ ፓይሎቱ ባዶ ነው
- Err: የንግድ-ደረጃ ስህተት ተመልሷል፤ ፓይሎቱ የጫፍ ስህተት ዓይነትን icode ባይቶች ናቸው
- Captcha: የሰው ማረጋገጫ ያስፈልጋል፤ ፓይሎቱ አማራጭ የcaptcha ፈተና ውሂብ ነው
- NeedSignin: አልተገባም ወይም ሴሽን አልቅሷል
- NoPermission: በቂ ፈቃድ የለም
- RateLimit: የጥያቄ መጠን ገደብ ተነስቷል
- MissFunc: የፈንክሽን ኦርዲናል አልተገኘም ወይም ከአገልግሎት ውጭ ተደርጓል
- ArgsInvalid: የጥያቄው አካል፣ የእታወቂያ አርጉመንቶች ወይም የcaptcha ጥያቄ ሄደር መተርጎም አልተቻለም።
- BatchLimit: በእያንዳንዱ ባች ውስጥ የጥሪ ቁጥር ወይም የፓይሎት መጠን ገደቡን አልፏል
- Internal: ያልተጠበቀ የውስጥ የአገልጋይ ስህተት
- MiddlewareErr: መድረኩ ጥያቄውን አስተጋብቶታል ወይም ማስፈጸሙ አልተሳካለትም

### የCaptcha እንደገና ሙከላ አገዛዚ

ተዛማካይ ንክኪ-ጥረቶች ብዙ በአንድ ጊዜ Captcha ሲነቀቁ፣ ፊሬንድ-ኢንድ የcaptcha ጠያቂዎችን አይዋህድም፤ በቀጥታ ለእያንዳንዱ call_id በተገባበውን የተጠቃቀመ async captcha ግዛፍን በጣልቃ ይጠይቃል፣ ከዚያም base64url ግራድን በHTTP ጠያቂ ርግ `c` ውስጥ ያስገባ የአንድ PUT ጠያቂን ወደ ሰርቨሩ በቀጥታ ያመራል።

## ኮድ ፍጠረትና ተጨማሪያ እወጥ

### ማንታቀስና CLI ፍርያቶች

የCLI መሣሪያው በclap_args አማካኝነት ፍርያቶችን ያብቃል እና በተመላከቸው የምንጭ ዕቅድ ውስጥ ያሉትን ግልጽ ሞዴሎችና ግዛፎች ያንታቃሳል፦

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- የካታ ፍርያ፡ የRust API ምንጭ ዕቅድ መስመር (mod.rs ወይም lib.rs ያካትታል)።
- --rs: የተፈጠሩ Rust enums፣ የመስመር ቁርጠት እና አስተላላፊ ዕቅድ
- --js: የተፈጠሩ የፊሬንድ-ኢንድ codecs፣ endpoint ግዛፎች እና የዓይነት መግለጫዎች ዕቅድ
- --runtime: በተፈጠረ ኮድ ውስጥ ፊሬንድ-ኢንድ runtime የመግባት መስመር፤ በቅሩ ./_.js
- --icode-pkg: በተፈጠረ ኮድ ውስጥ icode መሠረት runtime የመግባት ፓኬጅ ስም፤ በቅሩ @i18n.site/icode።
- --bigint-type: በተመላከተው የዓይነት ቀራቻን ወደ BigInt codec (u64n ወይም i64n) ያዛምዳል፤ በኮማ የተካፈሉ ዋጋዎች ወይም ደጋግሞ የተጠቀሱ ፍላጎቶችን ይቀበላል።

### ተጨማሪያ የተረጎገጡ Enumsና የፍርያ Struct ፍጠረት

እያንዳንዱ ማንታቀስ በመጀመሪያ ባሉትን የተፈጠሩ ሜሎችን ያነብባል እና በግዛፍ ሙሉ ስም መሠረት ቁጥር ያስተካካል፤ ጳሪ ግዛፎች ውሱን ተከታታይ ቁጥር ያገኛሉ፣ ለጥፉት ግዛፎች ቁጥራቸው ሳምነት-አቅራቢት ሆኖ ሳይተባለ ይቆያል፣ ድንጋዝ ተመሳሳይ ስም ካለ ወደ ጀምሩ ቁጥር ይቀጥላል፣ በግራይ ፈነታዎችና ሙቀት ሳር-ስቆት ጊዜ የሚተያይ የመስመር ተስማሚነት ያረጋግጣል፦

```rust
// ማስተካከል አይፈቀድም፣ በhio_api_gen የተገኘ

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

ለንግድ ግዛፍ ፍርያቶች (የመሠረተ-ህንፁ ፓራሜትሮችን ሳይካትት)፣ ይህን የሚከተሉት መስፈርቶች በጣልቃ ይፈጸማሉ፦

- ዜሮ የንግድ ፍርያዎች፡ ባዶ payloadን በቀጥታ ይልኩ፤ struct አይፈጠርም።
- አንድ የሆነ የንግድ ፍርያ ሲሆን አስቸኳይ ጋሊ struct ከሆነ፡ ያንዱን struct በቀጥታ ይጠቀሙ።
- አንድ የሆነ scalar፣ container፣ ወይም enum የእሳፊት ፓራሜትሮች፣ እንዲሁም ብዙ-ፓራሜትር ግዛፎች፣ በተፈጠረው ሜል ውስጥ icode metadata trailing annotationsን ለማድረግ ጠፍቶ input structን በጣልቃ ያፈጣሉ፣ በሌላ ጊዜ በድንጋዥ የማይፈልጉ ፓራሜትሮችን ለመጨመር ቀላል ሲሆን የቀላት ክላየንት ተስማሚነትን ሳይረብስ።
- ከንግድ ፋንክሽን አርጉመንቶችን በ &str ወይም &[u8] ቅርጸት ከቀበለ፣ የተፈጠረው የአርጉመንት መዋቅር በራሱ የሕይወት ጊዜ ሌቫሪዘት ይይዛል እና ያለ-ማስገባት ከጥረት ቡፈር ይቅበላል፤ በመጨረሻ የሚመጡ ተከታታይ Option መለኪያዎች በicode የመነሻ-እሴት ምልክቶች በራሳቸው ይደረጃሉ።

### የዓይነት መዳረሻ መከታተል እና ማረጋገጥ

ስካነሩ ከእያንዳንዱ መንገድ የሚጋራቸውን መሠረታዊ የኢንተርፌስ ዓይነቶች ከመነሻው ይጀምራል፣ ከዚያም በአርጉመንቶች፣ በመመለሻ እሴቶች፣ በStreamTx ነገሮች እና በንግድ ስህተቶች አማካይነት ወደ ታች በመከታተል በተለያዩ ሞዱሎችና በሙያ ስፍራው ውስጥ የሚጠቀሱትን ልዩ መዋቅሮች፣ ኢንምስ እና የዓይነት ማስተላለፊያዎች ይከታተላል፦

- ከኢንተርፌሱ በእውነት ሊደረሱ የሚችሉ ዓይነቶች ብቻ ይፈጠራሉ፤ ውስጣዊ የግል የውሂብ መዋቅሮች ለፊትኛው ክፍል አይጋሩም።
- ጄኔሪክ መዋቅሮች በእያንዳንዱ የኢንተርፌስ ዓይነት አርጉመንት መሠረት ይሞኖርፎርማይዝ ይደረጋሉ፤ የዓይነት ማስተላለፊያዎች በግልጽነት ይፈታሉ።
- በመስክ ደረጃ የሚጠቀሙት የመሰረጥ እና የቋሚ መነሻ-እሴት ባህሪያት ይመሳሰላሉ፤ የመነሻ እሴቱ በስታቲክ ወገን ሊገመገም የማይችል ውስብስብ አገላለጽ ካለበት፣ በስካን ጊዜ ስህተት ይዘገባል።
- ሙሉ የስድሳ-አራት-ቢት ትክክለኛነት የሚፈልጉ የቁጥር ዓይነቶች ለማስቀመጥ፣ --bigint-type የተወሰነ ማስተላለፊያ ወደ BigInt ኮደክ ያስተላልፋል፤ ይህም ከድር ገጽ ውስጥ ከድርብ-ትክክለኛነት ፍሎቶች የሚመጣ የትክክለኛነት ኪሳራን ይከላከላል።
- ሊደረስ የሚችል ልዩ ዓይነት icode Encode ወይም Decode ዲራይቭ ካልተካተተበት፣ የስካን ደረጃው ትክክለኛውን የፋይል መንገድ ጨምሮ ስህተት ይዘግባል።

### የJS ምርት መዋቅር እና የአስተያየት አስተላላፊ

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) የስታቲክ ማኑፋክቸሪንግ ስልትን በመከተል፣ የፊትኛው ክፍል ኮድ ማመንጨት በንጹህ Rust ተግባራዊ ሆኗል፤ ለአስተናጋጅ Node ወይም Bun ራይትም ምንም ጥገኝነት የለውም፦

- መዋቅሮችና ቱፕሎች የቀላል ቦታ-አቀማመጥ-አርቤይ ምስላቸውን ይጠብቃሉ፤ በማኑፋክቸሪንግ ጊዜ ደጋግም የሚጠቀሙትን ተፈጥሯዊ ኮምቢኔተሮች ወደ የጋራ _e.js እና _d.js ይለያያሉ፤ ተመሳሳይ የውሽጥ-ሽቦ ምልክት ያላቸው ዓይነቶች ለዳግም ጥቀም በራሳቸው ይወጣሉ፣ ይህም ባንደለሩ በፍላጎት ላይ የገጣ-ማጣሪያን እንዲጠቀም ያስችላል።
- ለእያንዳንዱ መዋቅር ከመዋቅሩ ጋር የሚመሳሰል የመስክ-ኢንዴክስ ቋሚ ኦብጀክት ይፈጠራል፤ ይህም የአርቤይ መፍታትንም ሆነ በኢንዴክስ ቋሚዎች አማካይነት በስም የመስክ መዳረስን ይደግፋል፣ ያለምንም የኦብጀክት-መሸፈኛ ጭነት።
- የጭነት የሌላቸው ኢንምስ የተሰኙ የቁጥር ቋሚ ኦብጀክቶችን ይፈጥራሉ፤ ጭነት የሚያስተላልፉ ኢንምስ ደግሞ የተለዩ ቱፕል ዩኒዮኖችን ይፈጥራሉ፤ የንግድ ስህተት ኢንምስና መዋቅሮችም በራሳቸው ከተዛማጁ የጥሪ ስህተት ዲኮደር ጋር ይያያዛሉ።
- እያንዳንዱ የኢንተርፌስ ፋይል የመሠረታዊ ጥሪ መሣሪያዎችን ከ./_.js ይገባል፣ እንዲሁም የፋንክሽን መለያ፣ የእቅራጭ ማስተካከያ፣ የውጤት ዲኮደር እና የስህተት ዲኮደርን በራሱ ያያዛል።
- እንዲሁም ሙሉ .d.ts መግለጫ ፋይሎችን በተመሳሳይ ጊዜ ይፈጥራል፤ የTypeScript የተሰየሙ ቱፕሎችን በመጠቀም ሁሉንም የመስክ ስሞች፣ የመስክ-ኢንዴክስ ቋሚ ዓይነቶች እና የኢንም ልዩነት ትርጓሜዎችን ይጠብቃል።
- ከRust ምንጭ ውስጥ የሥነ-ጽሑፍ አስተያየቶችን በማውጣት በተፈጠሩት .js እና .d.ts ፋይሎች ውስጥ ለፈንክሽኖች፣ ለመለኪያዎች፣ ለስትራክቶች፣ ለመስኮች እና ለኢንም ልዩነቶች በራሱ ያስተላልፋል።

## የፊት ገጽ ምቾት

### የሮተይም አወቃቀር

የፊት ገጽ ሮተይም ./_.js State፣ StatusError እና የሚከተሉትን የአካባቢ አወቃቀር ማንሳቶች ያውጣል፦

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// የAPIን መሠረት አድራሻ ወይም የመንገድ ቅድመ ቅጥያ
መሠረታዊ አድራሻውን '/api' ላይ ያዘጋጁ

// ምርጫዊ፦ የባች ወሰኑን ያስተካክሉ (የመነሻ ዋጋ፦ በእያንዳንዱ ባች ውስጥ እስከ 64 ነገሮች እና 256 KiB)።
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// የአሲንክሮኒስ CAPTCHA ፑፕአፕ አሠራርን ይመዝገቡ፤ እያንዳንዱ ማነሳሻ ሳይዋሃድ በተናጠል ያነሳሳዋል።
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// የግሎባል የስቴታስ-ኮድ ሁክን ይመዝገቡ፤ የመመለሻው ዋጋ ለመሰረዝ ሊጠቀም ይችላል።
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### የንግድ ጥሪዎች እና አውቶማቲክ ባች ማድረግ

የተፈጠሩት የፊት ገጽ ፋንክሽኖች ከመደበኛ አሲንክሮኒስ ፋንክሽኖች ጋር ፍጹም ተመሳሳይ ሆነው ይሠራሉ፤ ራይትሜሩ በእያንዳንዱ ሩት ለተጠባባቂ ተራ ይጠብቃል፣ እንዲሁም በአማራጭ የመጨረሻ ፓራሜትር አማካይነት ሲግናል እና ሄደሮችን ለማስተላለፍ ይደግፋል፦

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// በተመሳሳይ የኢቨንት ሉፕ ውስጥ ለተመሳሳይ ሩት የሚደረጉ ጥሪዎች በማይክሮታስኮች አማካይነት በአውቶማቲክ ወደ አንድ PUT ይዋሃዳሉ።
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// ፊልዶችን በዲስትራክቸሪንግ ወይም በስትራክ-ኢንዴክስ ቋሚዎች መዳሰስ ይቻላል፤ ተጨማሪ የሽፋን ኦብጀክቶች የለም።
const [uid, name] = user
console.log(uid, name, user[User.name])

// ጠንካራ ታይፕ ያላቸው የንግድ ስህተቶች በአውቶማቲክ ይፈታሉና ከዚያም ይተላለፋሉ።
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// የሰርቨር-ሳይድ ስትሪሚንግ ፑሽ የሚመልሱት AsyncIterable ነው፣ እንዲሁም በAbortSignal አማካይነት ተንቀሳቃሽ ማሰረዝን ይደግፋሉ።
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

የባች ማድረግ እና በቀጥታ ማስተላለፍ ደንቦች፦

- በተመሳሳይ ሩት ላይ የሚደረጉ ዩናሪ ጥሪዎች ወደ ተራ ይከታተላሉ፤ የመጀመሪያውን ነገር ለመጠቀም የማስወጣት ተራ በአውቶማቲክ ይቀርጻል፤ የተራው ነገሮች ብዛት ወይም የተመዘገበው የባይት ብዛት ወሰኑን ሲደርስ፣ ባችው ወዲያውኑ ይላካል።
- captcha ኃደር cን የሚይዙ የዳግም ጥሪዎች፣ ከአንድ-ባች ባይት ደረት በላይ የሚሆኑ ግዙፍ ፓይሎቶች እና በሰርቨር ወገን የሚከናወኑ ስትሪሚንግ ጥሪዎች በራሳቸው የባች ተራውን ያሳልፋሉ እና ራሳቸውን ለቀው የተነጠሉ PUT ጥሪዎችን ያቀርባሉ፤ ይህም በፍሮንትከንድ ላይ የስትሪሚንግ ጥሪን ማሰረዝ በተመሳሳይ ባች ውስጥ ላሉ አጫጭር ጥሪዎች በድንገት እንዳይቋረጥ ይከላከላል።

## ተለዋዋጭ የስርዓተ መለያ ማከማቻ

ለብዙ ዶሜይን TLS እና QUIC ሁኔታዎች፣ የስርዓተ መለያ ማጭበርበሪያ ውሎ እና በአንድ ኮር ላይ የሚሰራ ከቁልፍ ነፃ ማከማቻ ይሰጣል፦

- ከማከማቻ ማላመድ የተነጠለ ሥርዓት፦ hio_cert_trait::CertLoader Send ባውንድን አይፈልግም፤ ስለዚህ የመሠረቱ ንብርብር በቀጥታ ለቱራድ የተለየ የግንኙነት ስብስብን መያዝ ይችላል፤ load ምርጫዊ SNIን ይቀበላል (SNI ሲጎድል CertScope::Defaultን ይመልሳል) እና Exact እና Wildcard ስኮፖችን ይደግፋል።
- ተመሳሳይ ጊዜ ጥሪዎችን በአንድ ማዋሃድ እና ማስወገድ፦ hio_cert::CertStore በእያንዳንዱ ኮር Rc አማካይነት ይካፈላል፤ ለተመሳሳይ ዶሜይን የሚደረጉ ተመሳሳይ ጊዜ የቀዝቃዛ ማጭበርበሪያ�
- የጊዜ ማለፍ ደህንነት ያለው ማስወገድ፦ የጊዜው ሲያልፍ ምስክር ወረቀት ሲገኝ፣ የሊፍ ምስክር ወረቀቱን SHA-256 ፊንገርፕሪንት የያዘ ExpiredCert ወደ CertLoader::remove ይላካል፤ ይህም በአንድ ጊዜ በሚከናወን ማሻሻያ ምክንያት አዲስ የተሰጠ ምስክር ወረቀት በስህተት እንዳይሰረዝ ይከላከላል።
- በተለያዩ ፕሮቶኮሎች መካከል ዳግም ማጠቀም፦ ተመሳሳይው CertStore፣ በተዘጋጀው ALPN ዝርዝሮች መሠረት resolve_tcp እና resolve_quicን በመጠቀም የTCP እና QUIC የሰርቨር ኮንፊግረሽኖችን ይፈጥራል እና ይቀመጣል፤ እንዲሁም ከTLS ሃንድሸክ ጋር በቀጥታ ለመዋሃድ SniResolve ኢንተርፌስን ይተገብራል።

## ለስላሳ ማጥፋት እና ምንም መቋረጥ ሳይኖር መልሶ መጀመር

### የማጥፋት ምልክቶች እና ግንኙነቶችን በዝግታ ማሳረፍ

ሰርቨሩ hio_signal::ShutdownFlag (Server::with_shutdown_flag ወይም ፋሳዱ Server::with_ctrl_c)ን በመጠቀም የመታገስ እና የማጥፋት ምልክቶችን ይከታተላል፦

- ምልክቱን ከተቀበለ በኋላ፣ አዳዲስ ግንኙነቶችን ለመቀበል ወዲያውኑ ይቆማል፤ ያልተጠቀሙና ረዘም ያለ ጊዜ የቆዩ ግንኙነቶችን ያነቃል እና ይዘጋል፤ በተመሳሳይ ጊዜም ደንበኞች እንዲሸጋገሩ ለማሳወቅ ከተጣበቁ HTTP/2 እና HTTP/3 ግንኙነቶች ላይ GOAWAY ፍሬሞችን ይልካል።
- በdrain_timeout ጊዜ ውስጥ በመንገድ ላይ ያሉ ጥያቄዎች እና ከተጣበቁ ስትሪሞች በተፈጥሯቸው እስኪጠናቀቁ ይጠብቃል፤ ከዚያም የቀሩትን ግንኙነቶች በለስላሳ ሁኔታ ይመልሳል፣ የጊዜው ሲያልፍም ሂደቱን ይጨርሳል።

### የሊኑክስ ሆት ሪስታርት እና ከsystemd ጋር መዋሃድ

በሊኑክስ ላይ ለእያንዳንዱ ኮር ገደ

- የኬርነል ደረጃ የትራፊክ ማከፋፈያ እና የTCP ማፈጋፈያ፦ እያንዳንዱ የሥራ ኮር በSO_REUSEPORT አማካይነት በወደ
- በDCID ላይ የተመሠረተ QUIC መመሪያ፦ QUIC ሰርቨሩ የማጂክ ስሪትን፣ የመውለድ ቁጥርን እና የሠራተኛ ኮር መለያን ወደ መዳረሻ የግንኙነት መለያ DcidRoute ውስጥ ያስገባል። በምትክ ጊዜያቱ ውስጥ፣ የeBPF ፕሮግራሙ ረጅም ራስ ያላቸውን የእጅ መግባቢያ ፓኬቶች ወደ አዲሱ መውለድ ያመራል፤ የአሮጌውን መውለድ የሚይዙትን አጭር ራስ ያላቸውን የውሂብ ፓኬቶች ደግሞ ወደ አሮጌው ፕሮሰስ ተዛማጅ ኮር ይመልሳቸዋል፤ ይህ ኮርም የደንበኛ ሽግግርን ለመመራት HTTP/3 GOAWAY በመላክ ይተባበራል።
- የsystemd ማስተባበሪያ ፍሰት፦ የአገልግሎት አሃዱ Type=notify ሁነታን ይጠቀማል፤ SdNotify Ready፣ Reloading እና Stopping ሁኔታዎችን ለsystemd ይዘግባል፣ ከዚያም አሮጌውን ኢንስታንስ ለመጨረስ ከማሳወቁ በፊት የBPF ማፕ ፋይል ዲስክሪፕተሩን በUnix domain socket ይሰጣል።
- የልማት ማሽን እና የተገደበ አካባቢ ምትክ፦ በmacOS ላይ ወይም CAP_BPF / CAP_NET_ADMIN ፍቃዶች በሌሉባቸው አካባቢዎች፣ ሥርዓቱ በራሱ ወደ Unix domain socket SCM_RIGHTS (handoff_listener) በኩል የመስማት ፋይል ዲስክሪፕተሩን የመስጠት ሁነታ ይወርዳል፣ እንዲሁም ከGOAWAY ጋር በመተባበር የግንኙነት ማጠናቀቅን ያጠናቅቃል።

## ይህንን የሥራ ስፍራ መገንባት

crates ወደ ሬጂስትሪ `version` ከሚቀጥለው `path` ጥያቄ አማካይነት ለሬንታይም ይመሰረታሉ፤ ስለዚህ የ[hio](https://atomgit.com/net3/hio) ቅጂ ከዚህ ሪፖዚቶሪ ጎን መኖር አለበት። `cargo publish` የpathን ይሰርዛል እና የversion ጥያቄን ይጠብቃል፤ ስለዚህ የአካባቢው አደረጃጀት የመለቀቂያውን አይቀይርም።
