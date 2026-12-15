# hio_api

hio થ્રેડ-લોકલ એસિંક રનટાઇમ અને [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) કૉલમર બાઇનેરી કૉડેક પર આધારિત સંયુક્ત HTTP (HTTP/1.1, HTTP/2, HTTP/3), ગાતશીલ સમાનસેત કૅશિંગ અને સ્ટ્રીમિંગ બેચ-પ્રોસેસિંગ ફ્રેમવર્ક.

બધા RPC રિક્વેસ્ટ્સ એકસમાન રીતે PUT વાપરે છે; ઇનપુટ્સ, આઉટપુટ્સ અને બિઝનેસ એરર બધા icode દ્વારા એન્કોડ કરવામાં આવે છે. એકલ રિક્વેસ્ટ મલ્ટિપ્લેક્સ કરેલ સમદાયી કૉલ્સ અને સર્વર-સાઇડ સ્ટ્રીમિંગ પુશ ટેસ્ટી કરે છે, અને ઇન્ક્રિમેન્ટલ એનમ તથા બ્રાઉઝર-સાઇડ કૉલિંગ મૉડ્યુલ શૂદ્ધ નિયમ-આધારિત, શૂન્ય-મૉરક્રો સ્કેનિંગ દ્વારા આત્મ-સર્જિત થાય છે.

## ડિઝાઇન લક્ષ્યો

- સંયુક્ત મલ્ટિ-પ્રોટોકોલ સર્વર: HTTP/1.1 ડિફોલ્ટ પ્રદાન કરવામાં આવે છે, જ્યારે TLS, HTTP/2 (પૂર્ણ આત્મ-નિર્ભર QUIC), અને HTTP/3 ફીચર્સ દ્વારા માંગ પ્રમાણે સક્રિય થાય છે, એક સતત રાઉટિંગ અને સ્ટ્રીમિંગ રિસ્પોન્સ અબ્સ્ટ્રેક્શન ઉત્પાદિત કરે છે.
- થ્રેડ-લોકલ લોક-ફ્રી આર્કિટેક્ચર: hio ની પર-કોર એક્ક્લૂસિવ ઇવેન્ટ-લૂપ મૉડેલ ઇનહેરિટ કરે છે; હોટ પાથ કોઈ ક્રોસ-કોર લોક, એટોમિક ઓપરેશન કે ડાયનેમિક-ડિસ્પેચ બોક્સિંગ ઓળગાડતી નથી, અને મિડલવેર ચેઇન કૉમ્પાઇલ ટાઇમ પર મોનોમોર્ફાઇઝ થાય છે.
- ગ્રુપ્સ મુજબ બેચ પ્રોસેસિંગ અને મલ્ટિપ્લેક્સ સ્ટ્રીમિંગ: રૂટ્સ પર સ્વતંત્ર મિડલવેર માઉન્ટ કરવાનું સપોર્ટ કરે છે. એક જ રૂટ પર સમદાયી કૉલ્સ એકલ PUT માં પેક થાય છે; સર્વર તેમને સમદાયી રીતે ચલાવે છે અને સ્પષ્ટ ફ્રેમ-ડિલિમિટેડ સ્ટ્રીમિંગ દ્વારા પૂર્ણતા ક્રમમાં રિટર્ન કરે છે, એકલ કૉલ માટે સતત સર્વર-સાઇડ પુશ પણ ટેસ્ટી કરે છે.
- વૈટ-હેડ બેરિયર મિકેનિઝમ: કોડ જનરેટર કૉમ્પાઇલ ટાઇમ પર ઇન્ટરફેસ સિગ્નેચરોમાં SetCookie અથવા SetHeader માટે સ્કેન કરે છે અને RpcHandler::writes_head ઉત્પાદિત કરે છે. સર્વર બધા વૈટ-હેડ કૉલ્સ પૂર્ણ થાય ત્યાં સુધી રિસ્પોન્સ હેડર્સ ફ્લેશ કરવાનું રોકી રાખે છે, પછી હેડર્સ મર્જ કરે છે અને સ્ટ્રીમિંગ આઉટપુટ ફરી શરૂ કરે છે.
- સિંગલ-કોર લોક-ફ્રી ડાયનેમિક સમાનસેત કૅશ: SNI દ્વારા માંગ પ્રમાણે લોડ કરે છે અને સમદાયી રિક્વેસ્ટ્સ કોએલેસ કરે છે, વાઇલ્ડકાર્ડ શેરિંગ અને એક્સપાયરી કૉલબેક ટેસ્ટી કરે છે. એક જ કૅશ ઇન્સ્ટન્સ ALPN આધારે TCP અને QUIC સર્વર કન્ફિગરેશન અલગ-અલગ ઉત્પાદિત કરે છે.
- શૂદ્ધ-નિયમ, શૂન્ય-મૉરક્રો કોડ જનરેશન: Rust સિન્ટેક્સ પાર્સિંગનો ઉપયોગ કરીને નિયમ ડિરેક્ટરી અને પ્રાઇવેટ એસિંક ફંક્શન સ્કેન કરે છે, ક્યારેય ફરીથી ન વપરાતા ઍડીસ ધરાવતું ફંક્શન એનમ અને ડિસ્પેચર ઇન્ક્રિમેન્ટલ રૂપે જાળવી રાખે છે, અને [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) સાથે અસંચિત ટ્રી-શેકેબલ JS મૉડ્યુલ્સ અને પૂર્ણ ટાઇપ ડેક્લેરેશન માંગ પ્રમાણે ઉત્પાદિત કરે છે.
- સીમલેસ ઓટોમેટિક બેચિંગ અને CAPTCHA રિટ્રાય: બ્રાઉઝર રનટાઇમ દરેક route માટે microtasks ને સ્વયંચાલિત રીતે batchમાં ગોઠવે છે; server-side streaming calls સ્વતંત્ર રીતે મોકલવામાં આવે છે અને cancellation ને સપોર્ટ કરે છે. જ્યારે CAPTCHA status code trigger થાય, ત્યારે popups merged નથી થતી—દરેક call વ્યક્તિગત રીતે retry થાય છે અને credentials request headers દ્વારા પાછા મોકલવામાં આવે છે.
- શૂન્ય-વિક્ષેપ રિસ્ટાર્ટ અને સુવ્યવસ્થિત shutdown: ShutdownFlag signal ને draining માટે સંલગ્ન કરે છે, અને Linux પર systemd સાથે સમન્વયે zero-packet-loss hot-restart flow પ્રદાન કરે છે, જેમાં TCP migration અને DCID encoding પર આધારિત kernel-level QUIC routingનો સમાવેશ થાય છે.

## મોડ્યૂલ લેઆઉટ

આ workspace માં માત્ર upper-level RPC suite જ સમાવિષ્ટ છે:

- core (hio_api_core): icode-આધારિત streaming batch-processing kernel, જે explicit response framing, State status codes, Ctx request context અને property access, per-batch extractor caching, RpcHandler::writes_head write-head barrier, અને StreamTx ને વ્યાખ્યાયિત કરે છે.
- cookie (hio_api_cookie): Device Cookie middleware અને DeviceId extractor; એક i Cookie fixed-length identifier અને issue date રાખે છે.
- captcha (hio_api_captcha): Captcha retry credential extractor, જે c header માંના unpadded base64url ને decode કરે છે.
- gen (hio_api_gen / hio-api-gen): Rust syntax scanning અને code-generation CLI tool, જે clap_args દ્વારા arguments parse કરે છે અને incrementally stable Func enum, server-side dispatcher, frontend codec modules, અને type declarations ઉત્પન્ન કરે છે.
- js: browser-side runtime _.js, જે microtask-based auto-coalescing batch queue, streaming frame parsing, independent captcha retry, અને status-code hooks પ્રદાન કરે છે.

## બેકએન્ડ Ergonomics

### શુદ્ધ-કન્વેન્શન, શૂન્ય-મેક્રો ઇન્ટરફેસ વ્યાખ્યા

[hpc](https://github.com/i18n-site/hpc) ની directory conventions ને અનુસરી, root હેઠળના public submodules ને scan કરવામાં આવે છે અને તે route groups સાથે અનુરૂપ હોય છે; કોઈ submodule માંની public async functions business functions પર procedural-macro annotations વગર સીધી interfaces તરીકે expose થાય છે.

ઉદાહરણ તરીકે, directory mapping નીચે મુજબ છે:

- api/mod.rs માંનો pub mod pub_api routing module gen::pub_api તરીકે expose થાય છે
- api/auth.rs માંની pub async fn signin તે group હેઠળ interface તરીકે expose થાય છે.

syntax parsing દરમિયાન parameters ને સ્વયંચાલિત રીતે type પ્રમાણે વર્ગીકૃત કરવામાં આવે છે:

- Framework primitives અને handles, જેમાં &Ctx, SetCookie, SetHeader, અને StreamTx સામેલ છે, frontend parameter list માં સામેલ નથી.
- એક્સ્ટ્રેક્ટરોને સર્વસમ રીતે Ext દ્વારા જાહેર કરવામાં આવે છે, દા.ત. Ext(user): Ext<AuthUser>; વ્યાવસાયિક પ્રકારો સંપૂર્ણ પાથનો ઉપયોગ કરે છે, દા.ત. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, જે સર્વર-સાઇડ કોન્ટેક્સ્ટ દ્વારા આપોઆપ એક્સ્ટ્રેક્ટ થાય છે.
- બાકીના તમામ પેરામીટરો જાહેરાતના ક્રમમાં ફ્રન્ટ-એન્ડ કૉલ આર્ગ્યુમેન્ટ્સ સાથે મેપ થાય છે, અને સમગ્ર પેલોડ icode તરીકે પ્રસારિત થાય છે.

ઉદાહરણ વ્યાવસાયિક ફંક્શન:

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

// યુનરી કૉલ: જ્યારે કસ્ટમ એરર પ્રકારની જરૂર ન હોય ત્યારે બીજું જેનેરિક પેરામીટર છોડી દો.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// કસ્ટમ એક્સ્ટ્રેક્ટરો અને મજબૂત રીતે ટાઇપ કરેલા વ્યાવસાયિક એરર્સ.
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

// રાઇટ-હેડ ઇન્ટરફેસ: જ્યારે સિગ્નેચરમાં SetCookie અથવા SetHeader સામેલ હોય ત્યારે જનરેટ થયેલા writes_headમાં true તરીકે ચિહ્નિત થાય છે
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // વૈકલ્પિક ચેલેન્જ પેલોડ સાથે CAPTCHA સ્ટેટસ કોડ પરત કરે છે.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // વ્યાવસાયિક એરર્સ ?. દ્વારા આપોઆપ મજબૂત રીતે ટાઇપ કરેલા એરર ફ્રેમ્સમાં રૂપાંતરિત થાય છે.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// સર્વર-સાઇડ સ્ટ્રીમિંગ પુશ: StreamTx દ્વારા સતત એન્ટ્રીઓ બહાર પાડો.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // જ્યારે ક્લાયન્ટ ડિસ્કનેક્ટ થાય ત્યારે send એરર પરત કરે છે; તરત જ બહાર નીકળો અને અપસ્ટ્રીમ ટાસ્ક મુક્ત કરો.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### એક્સ્ટ્રેક્ટરો અને ઇન્ટ્રા-બેચ કેશિંગ

એક જ બેચમાં સમવર્તી કૉલ્સ રિક્વેસ્ટ કોન્ટેક્સ્ટ Ctx શેર કરે છે. એકવાર કસ્ટમ એક્સ્ટ્રેક્ટર Extract અમલમાં મૂકે, પછી તે તે બેચની અંદર થ્રેડ-લોકલ કોન્ટેક્સ્ટમાં TypeId દ્વારા કેશ થાય છે, જેથી ઘણા સમવર્તી સબ-કૉલ્સ લૉગિન સ્થિતિ કે ડેટાબેઝને વારંવાર પૂછતા અટકે.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    જો કોઈ યુઝર મળી ન આવે તો,
      // વર્તમાન ઉપ-કૉલને સીધા જ ફ્રેમવર્ક સ્ટેટસ કોડ સાથે રદ કરો.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### વાઇટ-હેડર બેરિયર અને સમકાલીન નિષ્પાદન

HTTP પ્રતિભાવ હેડર્સ પહેલા બોડી ચંક પહેલાં ભેજવા જોઈએ; નહીં તો સર્વર હવે Set-Cookie જારી કરી શકતું નથી.

કોડ જનરેટર વ્યવસાયિક ફંક્શન સિગ્નેચર્સના આધારે RpcHandler::writes_head(&self, func_id: u32) -> bool બનાવે છે; સર્વર આઉટપુટ મોડ બદલે છે, આધારે કે બેચમાં વાઇટ-હેડ કૉલ્સ છે કે નહીં:

- વાઇટ-હેડ ઇન્ટરફેસ વિનાના સામાન્ય બેચ માટે, બહારનું મિડલવેર HTTP પ્રતિભાવ હેડર્સને તેમને લખ્યા પછી તરત જ ફ્લશ કરે છે; ઉપ-કૉલ્સ સમકાલીન રીતે નિષ્પાદિત થાય છે અને પૂર્ણતાના ક્રમમાં ફ્રેમ્સ પાછા લખે છે.
- જ્યારે બેચમાં વાઇટ-હેડ ઇન્ટરફેસ હોય, ત્યારે બધા ઉપ-કૉલ્સ હજુ પણ સમકાલીન રીતે શરૂ થાય છે, પરંતુ HTTP પ્રતિભાવ હેડર્સને ફ્લશ કરવાનું દરેક વાઇટ-હેડ કૉલ પૂર્ણ થાય ત્યાં સુધી મુલતવી રાખવામાં આવે છે; પહેલાં પૂર્ણ થયેલા સામાન્ય કૉલ્સના ફ્રેમ્સ મેમરી બફરમાં સંગ્રહિત થાય છે. જ્યારે છેલ્લો વાઇટ-હેડ કૉલ પૂર્ણ થાય છે અથવા વહેલો બંધ થાય છે, ત્યારે પ્રતિભાવ હેડર્સને એકત્રિત કરીને તરત જ મોકલવામાં આવે છે, બફર ખાલી કરવામાં આવે છે અને સીધા સ્ટ્રીમિંગ આઉટપુટ ફરી શરૂ થાય છે.

### રૂટિંગ, મિડલવેર અને સ્ટાર્ટઅપ

રૂટિંગ ચેન-આધારિત જનેરિક એસેમ્બલીનો ઉપયોગ કરે છે, જે સાદા HTTP રૂટ્સ અને સમૂહિત બેચ-પ્રોસેસિંગ રૂટ્સના સહઅસ્તિત્વને સમર્થન આપે છે; બધા રૂટ્સ અને મિડલવેર કમ્પાઇલ સમયે મોનોમોર્ફાઇઝ થાય છે, ડાયનેમિક ડિસ્પેચ ઓવરહેડ વિના. લેયર્સ નોંધણીના ક્રમમાં અંદરથી બહાર તરફ વરાળ થાય છે; પછી નોંધાયેલા લેયર્સ બહારની બાજુએ રહે છે અને પહેલાં અરજીઓ પ્રાપ્ત કરે છે.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // સાર્વજનિક સમૂહ: ડિવાઇસ-આઇડેન્ટિફાયર કૂકી મિડલવેર માઉન્ટ કરો
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // પ્રામાણીકરણ સમૂહ: મુખ્ય રૂટમાં મર્જ કરવા પહેલાં વૈકલ્પિક રીતે સ્વતંત્ર મિડલવેર જોડો
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // સામાન્ય HTTP રૂટ.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // સામાન્ય બહારનું મિડલવેર.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // ક્રોસ-ઓરિજિન ડિવાઇસ કૂકીઓ માટે ક્રેડેન્શિયલ્સ સ્પષ્ટપણે સક્રિય કરવા જરૂરી છે
        .with_credential(true)
        // કેપ્ચા રિટ્રાય હેડર માટે સ્પષ્ટ અનુમોદન જરૂરી છે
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

અંતર્નિહિત hio_srv::Server ડ્રાઇવર-સ્પષ્ટ એન્ટ્રી પોઇન્ટ્સ Server::on(core, addr) અને Server::with_listener(listener) પૂરા પાડે છે; h3 ફીચર સક્રિય હોય ત્યારે, with_alt_svc અને serve_h3(app, h3_cfg) સમાન પોર્ટ પર એકસાથે HTTP/1.1, HTTP/2 અને HTTP/3 સર્વ કરવાની સુવિધા આપે છે, જ્યારે સમાન રૂટિંગ, મિડલવેર અને શટડાઉન ફ્લેગ શેર કરાય છે.

### મિડલવેર અને રિક્વેસ્ટ યુટિલિટીઝ

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) અને [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip)માંથી સારાંશ કાઢીને થ્રેડ-લોકલ મિડલવેર અને એક્સ્ટ્રેક્ટર્સ તૈયાર કરવામાં આવ્યા છે. ડિવાઇસ કૂકીઝ `hio_api_cookie` દ્વારા, સામાન્ય હેતુના HTTP મિડલવેર `hio_srv_mw` દ્વારા અને કેપ્ચા ક્રેડેન્શિયલ્સ `hio_api_captcha` દ્વારા પૂરા પાડવામાં આવે છે:

- CookieI: એક જ i કૂકીનો ઉપયોગ કરે છે, જેનું મૂલ્ય સોળ-બાઇટની ડિવાઇસ ઓળખકર્તા સાથે ચાર અક્ષરની નિશ્ચિત જારી કરવાની તારીખથી બનેલું હોય છે; તે ગેરહાજર અથવા ખોટા સ્વરૂપની હોય તો યાદૃચ્છિક બાઇટ્સ બનાવીને base64url-એન્કોડ કરીને આપવામાં આવે છે, જેમાં HttpOnly, Secure, Path=/, Partitioned એટ્રિબ્યુટ્સ અને વધુમાં વધુ ચારસો દિવસની સમયમર્યાદા હોય છે.
- સ્વયંચાલિત નવીનીકરણ: જારી કરવાની તારીખ ડિફૉલ્ટ ~12 દિવસના નવીનીકરણ અંતરાલથી વધુ થઈ જાય અથવા ભવિષ્યની તારીખ હોય તો સમાન iને અપડેટ કરેલી તારીખ સાથે ફરીથી જારી કરવામાં આવે છે; આ અંતરાલ દરમિયાનના રિક્વેસ્ટ્સ માટે કોઈ પ્રતિભાવ હેડર લખવામાં આવતો નથી. એજ પ્રોક્સીઓ પહેલા 22 અક્ષરોને સ્થાયી રૂટિંગ કી તરીકે ઉપયોગમાં લે છે.
- ડોમેન નીતિ: ડિફૉલ્ટ રીતે CookieDomain::AUTO_TLDનો ઉપયોગ થાય છે, જે રિક્વેસ્ટના Hostમાંથી અંતે આવેલો પબ્લિક-સફિક્સ લેબલ કાઢે છે (with_tld_level દ્વારા સમાયોજન કરી શકાય છે); નિર્દિષ્ટ સ્થિર ડોમેન માટે CookieDomain::fixed અને વર્તમાન Host સુધી મર્યાદિત કરવા માટે CookieDomain::HOST_ONLY પણ સમર્થિત છે.
- RealIp: ડિફૉલ્ટ રીતે પ્રોક્સી હેડર્સને વિશ્વસનીય ગણવામાં આવતા નથી; .trusted() કૉલ કર્યા પછી, ક્લાયન્ટનું વાસ્તવિક સરનામું CF-Connecting-IP, X-Real-IP, X-Forwarded-Forના પ્રાથમિકતા ક્રમમાં નક્કી કરવામાં આવે છે, અને કોઈ હેડર મેળ ખાતું ન હોય અથવા વિશ્વસનીયતા સક્રિય ન હોય તો પીયર કનેક્શન સરનામાં પર પાછા ફરાય છે.
- CaptchaToken: retry header cમાંથી base64url કેપ્ચા ક્રેડેન્શિયલ વાંચે છે અને તેને API સત્યાપન માટે કોન્ટેક્સ્ટમાં સમાવે છે.
- Cors: CorsOrigin::Any, CorsOrigin::Echo અને CorsOrigin::Fixed નું સમર્થન; OPTIONS પ્રીફ્લાઇટ requests ને સ્વયંસેવક રીતે intercept કરે છે અને 204 return કરે છે; ડિફોલ્ટે ફક્ત content-type જ allow છે, અને captcha header allow_header(hio_api_captcha::CAPTCHA_HEADER) દ્વારા append થાય છે.
- BodyLimit: middleware તબક્કે request body ની byte-length સીમાની ચકાસણી કરે છે અને સીમા પાર થાય ત્યારે 413 Payload Too Large return કરે છે.
- TraceLog: જ્યારે સંબંધિત Info log target enabled હોય ત્યારે, દરેક request ની method, path, status code, peer address અને microsecond duration નો record કરે છે.

## વાયર પ્રોટોકોલ અને સ્ટેટસ કોડ્સ

### Request અને Response ફ્રેમિંગ

request ની method PUT પર fixed છે; body એ single icode-encoded CallLi છે:

- id_li: call sequence numbers ની યાદી; sequence numbers સમાન batch માં unique છે.
- func_li: function enum ordinals ની યાદી
- arg_li: સંબંધિત arguments માટે icode-encoded byte payloads ની યાદી

response HTTP 200 return કરે છે, HTTP/1.1 Transfer-Encoding: chunked અથવા HTTP/2 અને HTTP/3 ની DATA stream માં explicit length-based framing નો ઉપયોગ કરે છે; parsing transport-layer segmentation boundaries માંથી independent છે:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

સમાન batch માં, વવિધ call_ids વાસ્તવિક completion order માં write back થાય છે; server-side streaming endpoint સમાન call_id માટે multiple consecutive StreamItem frames emit કરે છે, તે પછી StreamEnd અથવા error frame આવે છે. જ્યારે call_id 0 હોય, ત્યારે તે decode failure, count overflow અથવા size limit exceeded જેવી batch-level framing error દર્શાવે છે.

### સ્ટેટસ કોડ વ્યાખ્યાઓ

underlying representation individual call status માટે u8 નો ઉપયોગ કરે છે; framework નીચેના semantics reserve કરે છે:

- Ok: Unary call સફળ થયું; payload એ return value ના icode bytes છે
- StreamItem: single streaming data item; payload એ item type ના icode bytes છે
- StreamEnd: streaming સામાન્ય રીતે પૂર્ણ થયું; payload empty છે
- Err: business-layer error return કરવામાં આવી; payload એ endpoint error type ના icode bytes છે
- Captcha: માનવ verification જરૂરી છે; payload optional captcha challenge data છે
- NeedSignin: signed in નથી અથવા session expired છે
- NoPermission: પર્યાપ્ત permissions નથી
- RateLimit: rate limit triggered થયું
- MissFunc: function ordinal મળ્યું નથી અથવા decommission કરવામાં આવ્યું છે
- ArgsInvalid: request body, input arguments અથવા captcha request header નું decode નિષ્ફળ.
- BatchLimit: પ્રતિ batch call count અથવા payload size સીમા પાર થઈ ગઈ છે
- Internal: અપ્રાપ્ત internal server error
- MiddlewareErr: middleware reject થયું અથવા execute નિષ્ફળ રહ્યું

### કેપ્ચા રિટ્રાય મિકેનિઝમ

જ્યારે અનેક સમકાલીન સબ-કૉલ્સ એકસાથે કેપ્ચા ટ્રિગર કરે, ત્યારે ફ્રન્ટએન્ડ કેપ્ચા પ્રોમ્પ્ટ્સને મર્જ કરતું નથી; તેના બદલે, દરેક call_id માટે વપરાશકર્તા-રજિસ્ટર્ડ એસિંક કેપ્ચા ફંક્શનને સ્વતંત્ર રીતે કૉલ કરે છે, ત્યારબાદ HTTP રિક્વેસ્ટ હેડર `c` માં base64url ક્રેડેન્શિયલ ધરાવતી એકમાત્ર PUT રિક્વેસ્ટ સીધી સર્વરને ફરી મોકલે છે.

## કોડ જનરેશન અને ઇન્ક્રિમેન્ટલ ઇવોલ્યુશન

### સ્કેનિંગ અને CLI આર્ગ્યુમેન્ટ્સ

CLI ટૂલ clap_args દ્વારા આર્ગ્યુમેન્ટ્સ પાર્સ કરે છે અને નિર્દિષ્ટ સોર્સ ડિરેક્ટરી હેઠળના જાહેર મોડ્યુલ્સ અને ફંક્શન્સને સ્કેન કરે છે:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- પોઝિશનલ આર્ગ્યુમેન્ટ: Rust API સોર્સ ડિરેક્ટરીનો પાથ (જેમાં mod.rs અથવા lib.rs હોય).
- --rs: જનરેટ થયેલા Rust એન્યુમ્સ, રૂટ બાઇન્ડિંગ્સ અને ડિસ્પેચર માટેનું આઉટપુટ ડિરેક્ટરી
- --js: જનરેટ થયેલા ફ્રન્ટએન્ડ કોડેક્સ, એન્ડપોઇન્ટ ફંક્શન્સ અને ટાઇપ ડિક્લેરેશન્સ માટેનું આઉટપુટ ડિરેક્ટરી
- --runtime: જનરેટ થયેલા કોડમાં ફ્રન્ટએન્ડ રનટાઇમનો ઇમ્પોર્ટ પાથ; ડિફૉલ્ટ ./_.js
- --icode-pkg: જનરેટ થયેલા કોડમાં icode બેઝ રનટાઇમ માટેનું ઇમ્પોર્ટ પેકેજ નામ; ડિફૉલ્ટ @i18n.site/icode.
- --bigint-type: નિર્દિષ્ટ ટાઇપ એલિયાસને BigInt કોડેક (u64n અથવા i64n) સાથે મેપ કરે છે; કોમા-અલગ મૂલ્યો અથવા પુનરાવર્તિત ફ્લેગ્સને સમર્થિત કરે છે.

### ઇન્ક્રિમેન્ટલી સ્થિર એન્યુમ્સ અને આર્ગ્યુમેન્ટ સ્ટ્રક્ચર જનરેશન

દરેક સ્કેન પહેલાં અસ્તિત્વ ધરાવતી જનરેટ થયેલી ફાઇલો વાંચે છે અને ફંક્શનના સંપૂર્ણ નામ પ્રમાણે નંબરિંગ સંરેખિત કરે છે; નવા ફંક્શન્સને આગામી ક્રમિક નંબર મળે છે, ડિલીટ કરાયેલા ફંક્શન્સનો નંબર ક્યારેય પુનઃપ્રયોગમાં ન આવે તેવા કમેન્ટ પ્લેસહોલ્ડર તરીકે જાળવવામાં આવે છે, અને સમાન નામનું પુનઃસ્થાપિત ફંક્શન પોતાનો મૂળ નંબર જાળવી રાખે છે, જેથી ગ્રે રિલીઝ અને હોટ રિસ્ટાર્ટ દરમિયાન વર્ઝન વચ્ચે પ્રોટોકોલ સુસંગતતા પામી રહે:

```rust
// બદલવા નહીં , hio_api_gen દ્વારા જનરેટ થયેલું

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

બિઝનેસ ફંક્શનના આર્ગ્યુમેન્ટ્સ માટે (ફ્રેમવર્ક પેરામીટર્સ સિવાય) નીચેના નિયમો સ્વચાલિત રીતે લાગુ પડે છે:

- શૂન્ય બિઝનેસ આર્ગ્યુમેન્ટ્સ: સીધી જ ખાલી પેલોડ મોકલો; કોઈ સ્ટ્રક્ચર જનરેટ થતું નથી.
- એક બિઝનેસ આર્ગ્યુમેન્ટ જે પહેલેથી જ કસ્ટમ સ્ટ્રક્ચર હોય: તે સ્ટ્રક્ચર સીધું પુનઃપ્રયોગમાં લો.
- એકલા સ્કેલર, કન્ટેનર અથવા એન્યુમ ઇનપુટ પેરામીટર્સ, સાથે જ બહુ-પેરામીટર ફંક્શન્સ, જનરેટ થયેલી ફાઇલમાં એક છુપા ઇનપુટ સ્ટ્રક્ચર સ્વચાલિત રીતે રચે છે જે icode મેટાડેટા ટ્રેઇલિંગ એનોટેશન્સ ધરાવે છે; આનાથી પછીથી ટેલમાં વૈકલ્પિક પેરામીટર્સ ઉમેરવા સરળ બને છે, જૂના ક્લાયન્ટ-સુસંગતતા ભંગ થાય વિના.
- જો કોઈ વ્યાવસાયિક ફંક્શન &str અથવા &[u8] તરીકે આર્ગ્યુમેન્ટ્સ સ્વીકારે, તો જનરેટ થયેલું આર્ગ્યુમેન્ટ સ્ટ્રક્ચર સ્વયંચાલિત રીતે લાઇફટાઇમ પેરામીટર્સ ધારણ કરે છે અને જીરો-કોપી ડિકોડિંગ સાથે રિક્વેસ્ટ બફરમાંથી બોરો કરે છે; અંતે આવતા સળંગ Option પેરામીટર્સને સ્વયંચાલિત રીતે icode ડિફોલ્ટ-વેલ્યુ માર્કર્સ સાથે એનોટેટ કરવામાં આવે છે.

### ટાઇપ રીચેબિલિટી ટ્રેકિંગ અને વેલિડેશન

સ્કેનર દરેક રૂટ દ્વારા એક્સપોઝ કરાયેલા રૂટ ઇન્ટરફેસ ટાઇપ્સથી શરૂઆત કરીને, આર્ગ્યુમેન્ટ્સ, રિટર્ન વેલ્યુઝ, StreamTx આઇટમ્સ અને વ્યાવસાયિક એરર્સ દ્વારા નીચેની દિશામાં ટ્રેસ કરે છે, જેથી વિવિધ મોડ્યુલ્સ અને વર્કસ્પેસમાં રેફર થયેલા કસ્ટમ સ્ટ્રક્ચર્સ, એનમ્સ અને ટાઇપ એલિયાસ ટ્રેક કરવામાં આવે:

- ફક્ત ઇન્ટરફેસથી વાસ્તવમાં પહોંચી શકાય તેવા ટાઇપ્સ જ જનરેટ થાય છે; આંતરિક ખાનગી ડેટા સ્ટ્રક્ચર્સ ફ્રન્ટએન્ડને એક્સપોઝ કરવામાં આવતા નથી.
- જેનેરિક સ્ટ્રક્ચર્સને દરેક ઇન્ટરફેસ ટાઇપ આર્ગ્યુમેન્ટ્સ પ્રમાણે મોનોમોર્ફાઇઝ કરવામાં આવે છે; ટાઇપ એલિયાસને પારદર્શક રીતે રિઝોલ્વ કરવામાં આવે છે.
- ફિલ્ડ-લેવલ skip અને const ડિફોલ્ટ એટ્રિબ્યુટ્સ સિંક્રોનાઇઝ કરવામાં આવે છે; જો ડિફોલ્ટ વેલ્યુમાં એવી જટિલ એક્સપ્રેશન હોય જે સ્ટેટિક પાસે ઇવેલ્યુએટ કરી શકાય નહીં, તો સ્કાન-ટાઇમ એરર રિપોર્ટ કરવામાં આવે છે.
- પૂર્ણ સાઠ-ચાર-બિટ પરિશુદ્ધતા જરૂરી ઇન્ટિજર ટાઇપ્સ માટે, --bigint-type નિર્દિષ્ટ aliasને BigInt કોડેક સાથે મેપ કરે છે, જેથી બ્રાઉઝરના ડબલ-પ્રિસિઝન ફ્લોટ્સને કારણે થતી પરિશુદ્ધતાની હાનિ ટાળવામાં આવે.
- જો કોઈ પહોંચી શકાય તેવો કસ્ટમ ટાઇપ icode Encode અથવા Decode derive ધરાવતો ન હોય, તો સ્કાન ફેઝ ચોક્કસ ફાઇલ પાથ સાથે એરર રિપોર્ટ કરે છે.

### JS આર્ટિફેક્ટ સ્ટ્રક્ચર અને કોમેન્ટ પાસ-થ્રૂ

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) ની સ્ટેટિક કમ્પાઇલેશન શૈલી પ્રમાણે, ફ્રન્ટએન્ડ કોડ જનરેશન શુદ્ધ Rustમાં અમલમાં મૂકવામાં આવ્યું છે અને તે કોઈ હોસ્ટ Node અથવા Bun રનટાઇમ પર નિર્ભર નથી:

- સ્ટ્રક્ચર્સ અને ટ્યુપલ્સ પોતાની કોમ્પેક્ટ પોઝિશનલ-એરે રિ
- દરેક struct સાથે સમકાલીન રીતે એક field-index constant object જનરેટ થાય છે, જે array destructuring અને index constants દ્વારા name-based field access બંનેને સપોર્ટ કરે છે, અને object-wrappingનો કોઈ overhead નથી.
- Payload રહિત enums નામવાળા integer constant objects જનરેટ કરે છે; payload ધરાવતા enums discriminated tuple unions જનરેટ કરે છે; business error enums અને structs સંબંધિત callના error decoder સાથે સ્વયંચાલિત રીતે bound થાય છે.
- દરેક interface file ./_.js માંથી basic invocation primitives import કરે છે અને function ID, input encoder, output decoder, અને error decoder ને સ્વયંચાલિત રીતે bind કરે છે.
- આ સાથે સમકાલીન રીતે સંપૂર્ણ .d.ts ડિક્લેરેશન ફાઇલો પણ તૈયાર કરે છે, જેમાં TypeScript નામિત ટ્યુપલ્સનો ઉપયોગ કરીને તમામ ફિલ્ડનાં નામો, ફિલ્ડ-ઇન્ડેક્સ કોન્સ્ટન્ટ પ્રકારો અને enum વેરિયન્ટ વ્યાખ્યાઓ જાળવી રાખવામાં આવે છે.
- Rust સોર્સમાંથી ડોક કમેન્ટ્સ કાઢીને તેને સ્વચાલિત રીતે જનરેટ થયેલી .js અને .d.ts ફાઇલોમાં ફંક્શન્સ, પેરામીટર્સ, સ્ટ્રક્ચર્સ, ફિલ્ડ્સ અને enum વેરિયન્ટ્સ સુધી પહોંચાડે છે.

## ફ્રન્ટએન્ડ એર્ગોનોમિક્સ

### રનટાઇમ કન્ફિગરેશન

ફ્રન્ટએન્ડ રનટાઇમ ./_.js દ્વારા State, StatusError અને નીચેની એન્વાયર્નમેન્ટ કન્ફિગરેશન હુક્સ એક્સપોર્ટ કરે છે:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// APIનું બેઝ એડ્રેસ અથવા રૂટ પ્રિફિક્સ સેટ કરો
setBase('/api')

// વૈકલ્પિક: બેચ મર્યાદા સમાયોજિત કરો (ડિફૉલ્ટ: દરેક બેચમાં વધુમાં વધુ 64 આઇટમ્સ અને 256 KiB).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// અસિંક્રોનસ CAPTCHA પોપઅપ લોજિક રજિસ્ટર કરો; દરેક ટ્રિગર તેને મર્જ કર્યા વિના અલગથી બોલાવે છે
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// ગ્લોબલ સ્ટેટસ-કોડ હુક રજિસ્ટર કરો; રિટર્ન મૂલ્યનો ઉપયોગ અનસબ્સ્ક્રાઇબ કરવા માટે કરી શકાય.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### બિઝનેસ કૉલ્સ અને સ્વચાલિત બેચિંગ

જનરેટ થયેલા ફ્રન્ટએન્ડ ફંક્શન્સ સામાન્ય અસિંક્રોનસ ફંક્શન્સ જેવા જ વર્તન કરે છે; રનટાઇમ દરેક રૂટ માટે પેન્ડિંગ ક્યૂ જાળવે છે અને વૈકલ્પિક ટ્રેઇલિંગ પેરામીટર દ્વારા સિગ્નલ તથા હેડર્સ પાસ કરવાનું સમર્થન આપે છે:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// સમાન ઇવેન્ટ લૂપમાં સમાન રૂટ પર થતા કૉલ્સ માઇક્રોટાસ્ક્સ દ્વારા સ્વચાલિત રીતે એક જ PUTમાં મર્જ થાય છે
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// ફિલ્ડ્સને ડિસ્ટ્રક્ટરિંગ અથવા સ્ટ્રક્ચર-ઇન્ડેક્સ કોન્સ્ટન્ટ્સ દ્વારા એક્સેસ કરી શકાય; કોઈ વધારાના રેપર ઑબ્જેક્ટ્સ રહેતા નથી
const [uid, name] = user
console.log(uid, name, user[User.name])

// મજબૂત-ટાઇપ બિઝનેસ એરર્સ સ્વચાલિત રીતે ડિકોડ થઈને થ્રો થાય છે
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('ખોટો પાસવર્ડ')
  }
}

// સર્વર-સાઇડ સ્ટ્રીમિંગ પુશના રિટર્નમાં AsyncIterable મળે છે અને AbortSignal દ્વારા સક્રિય કેન્સલેશનનું સમર્થન મળે છે
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

બેચિંગ અને ડાયરેક્ટ-સેન્ડ નિયમો:

- સમાન રૂટ પરના યુનરી કૉલ્સ ક્યૂમાં મૂકવામાં આવે છે અને પહેલા આઇટમ પર ક્યૂને બલ્કમાં ફ્લશ કરવા માટે માઇક્રોટાસ્ક શેડ્યૂલ થાય છે; જ્યારે ક્યૂમાં આઇટમ્સની સંખ્યા અથવા એન્કોડ કરેલા બાઇટ્સની સંખ્યા મર્યાદા સુધી પહોંચે છે, ત્યારે બેચ તરત જ મોકલવામાં આવે છે.
- કેપ્ચા હેડર c ધરાવતા રિટ્રાય કૉલ્સ, સિંગલ-બેચ બાઇટ મર્યાદાથી વધારે મોટા પેલોડ્સ અને સર્વર-સાઇડ સ્ટ્રીમિંગ કૉલ્સ સ્વયંચાલિત રીતે બેચ ક્યૂને બાઇપાસ કરીને સ્વતંત્ર PUT રિક્વેસ્ટ્સ જારી કરે છે, જેથી સ્ટ્રીમિંગ રિક્વેસ્ટનું ફ્રન્ટએન્ડ દ્વારા કેન્સલ કરવાથી સમાન બેચમાં રહેલા ટૂંકા કૉલ્સ અનિચ્છનીય રીતે અધૂરા રહે તે ટાળવામાં આવે છે.

## ગતિશીલ સર્ટિફિકેટ કૅશ

બહુ-ડોમેન TLS અને QUIC ડ્રોમાં, સર્ટિફિકેટ-લોડિંગ કોન્ટ્રાક્ટ અને સિંગલ-કોર લૉક-ફ્રી કૅશ પૂરો પાડે છે:

- અલગ-અલગ સ્ટોરેજ અનુકૂલન: hio_cert_trait::CertLoader માટે Send બાઉન્ડની જરૂર નથી, તેથી અંતર્નિહિત લેયર સીધી જ થ્રેડ-લોકલ કનેક્શન પૂલ રાખી શકે છે; load વૈકલ્પિક SNI સ્વીકારે છે (SNI ગેરહાજર હોય ત્યારે CertScope::Default પરત કરે છે) અને Exact તથા Wildcard સ્કોપને સપોર્ટ કરે છે.
- સમકાલીન સંયોજન અને એવિક્શન: hio_cert::CertStoreને per-core Rc દ્વારા શેર કરવામાં આવે છે; એક જ ડોમેન માટેના સમકાલીન કોલ્ડ લોડ ટાઇમઆઉટ નિયંત્રણ સાથે એક જ અપસ્ટ્રીમ ફેચમાં સંયોજિત થાય છે; S3-FIFO અને LRU એવિક્શન નીતિઓ, ખાલી પરિણામો અને ભૂલો માટે નેગેટિવ કૅશિંગ, તથા પૃષ્ઠભૂમિમાં નિયમિત સફાઈને સપોર્ટ કરે છે.
- એક્સપાયરી-સુરક્ષિત દૂરી: જ્યારે એક્સપાયર થયેલું સર્ટિફિકેટ શોધાય છે, ત્યારે લીફ સર્ટિફિકેટનું SHA-256 ફિંગરપ્રિન્ટ ધરાવતું ExpiredCert, CertLoader::removeમાં પાસ કરવામાં આવે છે, જેથી સમકાલીન રિન્યુઅલ દરમિયાન નવું જારી કરાયેલું સર્ટિફિકેટ અદૃષ્ટપોષેણે ડિલીટ થતું નથી.
- ક્રોસ-પ્રોટોકોલ પુનઃઉપયોગ: સમાન CertStore, ગોઠવેલી ALPN યાદીઓ પ્રમાણે resolve_tcp અને resolve_quic દ્વારા TCP તથા QUIC સર્વર કૉન્ફિગરેશન બનાવે છે અને કૅશ કરે છે, તથા TLS હેન્ડશેક સાથે સીધા એકીકરણ માટે SniResolve ઇન્ટરફેસ અમલમાં લાવે છે.

## સુમેળભર્યું શટડાઉન અને શૂન્ય-વિક્ષોભ રિસ્ટાર્ટ્સ

### શટડાઉન સિગ્નલ્સ અને કનેક્શન ડ્રેઇનિંગ

સર્વર hio_signal::ShutdownFlag દ્વારા ઇન્ટરપ્ટ અને ટર્મિનેશન સિગ્નલ્સની દેખરેખ રાખે છે (Server::with_shutdown_flag અથવા ફાસાડ Server::with_ctrl_c):

- સિગ્નલ મળતાં જ નવા કનેક્શન્સ સ્વીકારવાનું તરત બંધ કરો, ઇડલ લાંબા-કાળગી ચાલતા કનેક્શન્સને જગાવીને બંધ કરો; સાથે જ સક્રિય HTTP/2 અને HTTP/3 કનેક્શન્સને GOAWAY ફ્રેમ્સ મોકલીને ક્લાઇન્ટ્સને માઇગ્રેટ કરવાની જાણ કરો.
- drain_timeout વિંડો દરમિયાન ચાલુ રહેલી રિક્વેસ્ટ્સ અને સક્રિય સ્ટ્રીમ્સને સ્વાભાવિક રીતે પૂર્ણ થવા દો, ત્યારબાદ બાકી રહેલા કનેક્શન્સને સુમેળભર્યા રીતે પુનઃપ્રાપ્ત કરો અને ટાઇમઆઉટ થતાં પ્રોસેસને સમાપ્ત કરો.

### Linux હોટ રિસ્ટાર્ટ અને systemd એકીકરણ

Linuxના per-core સ્વતંત્ર ઇવેન્ટ-લૂપ આર્કિટેક્ચરને ધ્યાનમાં રાખીને, hio_restart અને hio_quic_dcid સંયુક્ત રીતે શૂન્ય-પૅકેટ-લોસ હોટ રિસ્ટાર્ટ સાધે છે:

- કર્નેલ-સ્તરીય ટ્રાફિક વિભાજન અને TCP સ્થળાંતર: દરેક વર્કર કોર SO_REUSEPORT દ્વારા પોર્ટ પર સાંભળે છે; Linux પર, KernelRouter એક સામાન્ય મેપ બનાવે છે અને BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) જોડે છે. નવું ઇન્સ્ટાન્સ તૈયાર થતાં જ, નવા પ્રોસેસ તરફ નવા કનેક્શનો મોકલવા માટે active_gen જનરેશન બદલાઈ જાય છે, જ્યારે net.ipv4.tcp_migrate_req એ accept દ્વારા હજુ મેળવાયેલા ન હોય તેવા હેન્ડશેક કનેક્શનોને સ્થળાંતરિત કરે છે.
- DCID-આધારિત QUIC રૂટિંગ: QUIC સર્વર મેજિક વર્ઝન, જનરેશન સંખ્યા અને વર્કર કોર IDને ડેસ્ટિનેશન કનેક્શન ઓળખ DcidRouteમાં એન્કોડ કરે છે. અપગ્રેડ વિન્ડો દરમિયાન, eBPF પ્રોગ્રામ લાંબા-હેડર હેન્ડશેક પેકેટોને નવી જનરેશન તરફ અને જૂની જનરેશન ધરાવતા ટૂંકા-હેડર ડેટા પેકેટોને જૂના પ્રોસેસના સંબંધિત કોર તરફ પાછા મોકલે છે, જે HTTP/3 GOAWAY જારી કરીને ક્લાયન્ટ સ્થળાંતરને માર્ગદર્શન આપે છે.
- systemd સમન્વય પ્રવાહ: સર્વિસ યુનિટ Type=notify મોડનો ઉપયોગ કરે છે; SdNotify તૈયાર, રિલોડિંગ અને સ્ટોપિંગ સ્થિતિઓ systemdને જણાવે છે અને જૂના ઇન્સ્ટાન્સને ડ્રેન કરવાની સૂચના આપતાં પહેલાં Unix ડોમેન સોકેટ દ્વારા BPF મેપ ફાઇલ ડિસ્ક્રિપ્ટર સોંપે છે.
- વિકાસ મશીન અને પ્રતિબંધિત વાતાવરણ ફૉલબૅક: macOS પર અથવા CAP_BPF / CAP_NET_ADMIN અધિકારો ધરાવતા ન હોય તેવા વાતાવરણમાં, સિસ્ટમ સ્વયંચાલિત રીતે Unix ડોમેન સોકેટ SCM_RIGHTS (handoff_listener) દ્વારા લિસનિંગ ફાઇલ ડિસ્ક્રિપ્ટર સોંપવાની પદ્ધતિ અપનાવે છે અને GOAWAY સાથે મળીને કનેક્શન ડ્રેનિંગ પૂર્ણ કરે છે.

## આ વર્કસ્પેસનું બિલ્ડિંગ

ક્રેટ્સ રજિસ્ટ્રી `વર્ઝન`ની બાજુમાં `પાથ` આવશ્યકતા દ્વારા રનટાઇમ પર નિર્ભર છે, તેથી [hio](https://atomgit.com/net3/hio)નું ચેકઆઉટ આ રિપોઝિટરીની બાજુમાં હોવું જરૂરી છે. `cargo પબ્લિશ` પાથને દૂર કરે છે અને વર્ઝન આવશ્યકતા જાળવે છે, તેથી સ્થાનિક લેઆઉટ રિલીઝને બદલતો નથી.
