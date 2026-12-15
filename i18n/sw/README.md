# API ya hio

Mfumo mshikamano wa HTTP (HTTP/1.1, HTTP/2, HTTP/3), ukariri wa cheti cha kipekee, na uchakataji wa kundi kwa mtiririko, uliojengwa juu ya mazingira ya hio ya kazi za kipekee na [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kodi ya binary ya safu.

Ombi zote za RPC hutumia PUT kwa usawa; ingizo, tokeo, na makosa ya biashara yote yamekodishwa kwa icode. Ombi moja linasaidia mawasiliano ya pamoja na kusisitiza mtiririko kutoka upande wa seva, na enum ya kuongezeka na moduli ya kuita kutoka kwenye kivinjari huzalishwa kiotomatiki kupitia uchunguzi wa kanuni tu, bila makro.

## Lengo za Uundaji

- Seva mshikamano ya mikataba mingi: HTTP/1.1 inatolewa kiasili, huku TLS, HTTP/2 (QUIC ya ndani kabisa), na HTTP/3 zikawezeshwa kwa mahitaji kupitia vipengele, zikitoa ubunifu wa usambazaji na majibu ya mtiririko ulioendelea.
- Muundo wa kipekee usio na kufuli: Unarithi mfumo wa hio wa mzunguko wa matukio wa kipekee kwa kila kiini; njia za haraka hazina kufuli za kati ya viini, shughuli za atomiki, au uwekaji wa mawasiliano ya kipekee, na mnyororo wa middleware unabadilishwa kuwa aina moja wakati wa ukokotoaji.
- Uchakataji wa kundi na mtiririko uliochanganuliwa: Inasaidia kuweka middleware huru kwenye njia. Ombi zinazofanywa kwa wakati mmoja kwenye njia moja hupangwa katika PUT moja; seva huzifanya kwa wakati mmoja na kurejesha kwa mpangilio wa ukamilishaji kupitia mtiririko ulioeleweka kwa fremu, huku pia ikisaidia kusisitiza mfululizo kutoka upande wa seva kwa ombi moja.
- Mfumo wa kizuizi cha kuanza kuandika: Kizalishaji cha msimbo huchunguza saini za kiolesura wakati wa ukokotoaji kwa ajili ya SetCookie au SetHeader na kuzalisha RpcHandler::writes_head. Seva hupunguza kutoa vichwa vya majibu hadi maombi yote ya kuanza kuandika yakamilike, kisha hupanga vichwa na kuanza tena kutolewa kwa mtiririko.
- Kukariri cheti cha kipekee cha kipekee cha kiini kimoja: Hupakia kwa mahitaji kwa SNI na hupanga ombi zinazofanywa kwa wakati mmoja, husaidia kushiriki kwa wild card na kumbukumbu za mwisho. Mfumo huo huo wa kukariri hutolea mipangilio ya seva ya TCP na QUIC kwa mtiririko kulingana na ALPN.
- Uzalishaji wa msimbo wa kufuata kanuni tu, bila makro: Hutumia uchanganuzi wa muundo wa Rust kuchunguza dirijeti ya kanuni na vitendaji vya async vya umma, huku ukidumisha kwa hatua hatua orodha ya vitendaji yenye vitambulisho visivyotumiwa tena na mpelelezi, na kuzalisha moduli za JS zinazoweza kufutwa na maelezo kamili ya aina kulingana na [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Ukusanyaji otomatiki wa vikundi usio na mshono na kujaribu tena CAPTCHA: Mfumo wa utekelezaji wa kivinjari huweka kazi ndogo katika vikundi kiotomatiki kwa kila njia; miito ya mtiririko upande wa seva hutumwa kivyake na inaweza kufutwa. Msimbo wa hali ya CAPTCHA unapowashwa, madirisha kidokezi hayachanganywi—kila mlio hujaribiwa tena kivyake, huku hati za uthibitishaji zikirudishwa kupitia vichwa vya ombi.
- Kuanzisha upya bila kukatizwa na kuzima kwa utaratibu: hujumuisha ishara ya ShutdownFlag kwa ajili ya kumaliza shughuli zinazoendelea, na hutoa mchakato wa kuanzisha upya bila kusitisha huduma wala kupoteza pakiti kwenye Linux kwa kushirikiana na systemd, ukijumuisha uhamishaji wa TCP na uelekezaji wa QUIC wa kiwango cha kernel kulingana na usimbaji wa DCID.

## Mpangilio wa Moduli

Eneo hili la kazi lina seti ya RPC ya kiwango cha juu pekee:

- core (hio_api_core): Kiini cha uchakataji wa mtiririko kwa vikundi kinachotumia icode, kikinafafanua muundo dhahiri wa fremu za majibu, misimbo ya hali ya State, muktadha wa ombi wa Ctx na ufikiaji wa sifa, uhifadhi wa kichimbuzi kwa kila kikundi, kizuizi cha RpcHandler::writes_head cha uandishi wa kichwa, na StreamTx.
- cookie (hio_api_cookie): Programu ya kati ya kuki ya kifaa na kichimbuzi cha DeviceId; kuki moja i hubeba kitambulishi cha urefu uliowekwa na tarehe ya kutolewa.
- captcha (hio_api_captcha): Kichimbuzi cha hati za uthibitishaji za kujaribu tena Captcha, kinachosimbua base64url isiyo na ujazo katika kichwa cha c.
- gen (hio_api_gen / hio-api-gen): zana ya CLI ya kuchunguza sintaksia ya Rust na kuzalisha msimbo, inayochanganua hoja kupitia clap_args na kutoa enum ya Func yenye uthabiti unaoongezeka hatua kwa hatua, mgawaji wa upande wa seva, moduli za kodeki za sehemu ya mbele, na matamko ya aina.
- js: mfumo wa utekelezaji wa upande wa kivinjari _.js, unaotoa foleni ya vikundi inayounganisha kazi ndogo kiotomatiki kwa kutumia microtask, uchanganuzi wa fremu za mtiririko, kujaribu tena captcha kivyake, na ndoano za misimbo ya hali.

## Urahisishaji wa Matumizi ya Backend

### Ufafanuzi wa Kiolesura kwa Mikataba Pekee, Bila Makro

Kwa kufuata mikataba ya muundo wa saraka ya [hpc](https://github.com/i18n-site/hpc), moduli ndogo za umma zilizo chini ya saraka mzizi huchunguzwa na kulingana na vikundi vya njia; kazi za async za umma ndani ya moduli ndogo huwekwa wazi moja kwa moja kama violesura bila kuhitaji maelezo ya makro za kiutaratibu kwenye kazi za biashara.

Kwa mfano, ulinganishaji wa saraka ni kama ifuatavyo:

- pub mod pub_api katika api/mod.rs huwekwa wazi kama moduli ya uelekezaji gen::pub_api
- pub async fn signin katika api/auth.rs huwekwa wazi kama kiolesura chini ya kikundi hicho.

Vigezo huainishwa kiotomatiki kulingana na aina zake wakati wa uchanganuzi wa sintaksia:

- Vipengele vya msingi na vishikizi vya mfumo, ikijumuisha &Ctx, SetCookie, SetHeader, na StreamTx, havijumuishwi katika orodha ya vigezo vya sehemu ya mbele.
- Vichukuzi hutangazwa kwa namna sawa kupitia Ext, kwa mfano Ext(user): Ext<AuthUser>; aina za biashara hutumia njia kamili, kwa mfano Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, huchukuliwa kiotomatiki na muktadha wa upande wa seva.
- Vigezo vyote vilivyosalia vinahamishwa kwenye hoja za kuita upande wa mbele kwa mpangilio wa utangazaji, huku mizigo yote ikitumwa kama icode.

Mfano wa kazi ya biashara:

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

// Kuita la unary: acha kipimo cha pili cha kijeneriki pale ambapo aina maalum ya hitilafu haihitajiki.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Vichukuzi maalum na hitilafu za biashara zenye aina thabiti.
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

// Kiolesura cha kuandika kichwa: huwekwa kuwa kweli katika writes_head iliyozalishwa ikiwa saini inajumuisha SetCookie au SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Hurejesha msimbo wa hali ya CAPTCHA wenye mzigo wa jaribio wa hiari.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Hitilafu za biashara hubadilishwa kiotomatiki kuwa fremu za hitilafu zenye aina thabiti kupitia ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Utoaji wa mtiririko upande wa seva: hutuma vigezo mfululizo kupitia StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Ikiwa mteja amekatika uhusiano, send hurejesha hitilafu; toka mara moja na ukomeshe kazi ya upande wa juu.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Vichukuzi na Uhifadhi wa Ndani ya Kundi

Kuita kwa wakati mmoja ndani ya kundi moja hugawiana muktadha wa ombi Ctx. Baada ya kichukuzi maalum kutekeleza Extract, huhifadhiwa kwa kutumia TypeId katika muktadha unaohusishwa na utendaji ndani ya kundi hilo, jambo linalozuia kuita ndogo kadhaa kwa wakati mmoja kushuku tena hali ya kuingia au hifadhidata.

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
      // Ikoa sub-call ya sasa moja kwa moja kwa kutumia msimbo wa hali wa framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Kizuizi cha Kichwa cha Uandikaji na Utekelezaji wa Wakati Mmoja

Maandishi ya kichwa ya jibu la HTTP lazima yatumwe kabla ya sehemu ya kwanza ya mwili; vinginevyo, seva haitaweza tena kutuma Set-Cookie.

Kitengeneza msimbo hutengeneza RpcHandler::writes_head(&self, func_id: u32) -> bool kulingana na saini za utendaji wa biashara; seva hubadilisha hali ya utoaji kulingana na kama batch inajumuisha miito ya kichwa-cha-uandikaji:

- Kwa batch ya kawaida isiyo na vichwa vya uandikaji, middleware ya nje zaidi hufanya kutoa maandishi ya kichwa ya jibu la HTTP mara tu baada ya kuyaandika; miito midogo hutekelezwa kwa wakati mmoja na kuandika fremu tena kwa mpangilio wa ukamilishaji.
- Wakati batch inajumuisha vichwa vya uandikaji, miito midogo yote bado huanzishwa kwa wakati mmoja, lakini kutoa maandishi ya kichwa ya jibu la HTTP huahirishwa hadi kila kiito cha kichwa-cha-uandikaji kikamilishe; fremu kutoka kwa miito ya kawaida iliyokamilika mapema huhifadhiwa kwenye bafa ya kumbukumbu. Wakati kiito cha mwisho cha kichwa-cha-uandikaji kimekamilika au kimeondoka mapema, maandishi ya kichwa ya jibu huunganishwa na kutumwa mara moja, bafa hutolewa, na utoaji wa mtiririko wa moja kwa moja huanza tena.

### Uelekezaji, Middleware, na Uanzishaji

Uelekezaji hutumia usanifu wa jumla unaotegemea minyororo, ukuruhusu kuwepo kwa pamoja kwa njia za kawaida za HTTP na njia za usindikaji wa batch zilizokundiwa; njia zote na middleware hufutwa kuwa muundo mmoja wakati wa ukokotoaji bila gharama ya uwekaji wa kimkakati. Tabaka huzunguka kutoka ndani hadi nje kwa mpangilio wa usajili; tabaka zilizosajiliwa baadaye huwa upande wa nje na hupokea maombi kwanza.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Kundi la umma: weka middleware ya Cookie ya utambulisho wa kifaa
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Kundi la uthibitishaji: ongeza middleware huru kwa hiari kabla ya kuunganisha kwenye njia kuu
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Njia ya kawaida ya HTTP.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware ya nje ya pamoja.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Kukuki za kifaa za chanzo cha nje zinahitaji uthibitishaji uwekezwe waziwazi
        .with_credential(true)
        // Kichwa cha kurudia captcha kinahitaji kuwekwa kwenye orodha ya ruhusu waziwazi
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

Server::hio_srv::Server inayohusika hutoa pointi za kuingilia zinazohitaji uamuzi wa programu dhibiti: Server::on(core, addr) na Server::with_listener(listener); kipengele cha h3 kinapowezeshwa, with_alt_svc na serve_h3(app, h3_cfg) huruhusu kutumia HTTP/1.1, HTTP/2, na HTTP/3 kwa wakati mmoja kwenye port ileile, huku zikishiriki uainishaji uleule, middleware, na bendera ya kuzima.

### Middleware na Zana za Ombi

Zimefupishwa kutoka [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) na [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) kuwa middleware na vichujio vya ndani ya thread. Kukuki za kifaa hutolewa na `hio_api_cookie`, middleware ya jumla ya HTTP na `hio_srv_mw`, na uthibitishaji wa captcha na `hio_api_captcha`:

- CookieI: hutumia kukuki moja ya i ambayo thamani yake ni utambulisho wa kifaa wa baiti kumi na sita pamoja na tarehe ya utoaji ya herufi nne zisizobadilika; iwapo haipo au imeandikwa vibaya, baiti nasabu huzalishwa na kutumwa kwa ufuatiliaji wa base64url, pamoja na sifa za HttpOnly, Secure, Path=/, Partitioned, na muda wa hatima wa siku mia nne.
- Uaaji upya: tarehe ya utoaji inapozidi kipindi cha kawaida cha siku ~12 cha kuaa upya au iko siku za baadaye, i ileile hutozwa tena ikiwa na tarehe ya utoaji iliyosasishwa; hakuna kichwa cha jibu kinacholemwa kwa maombi yaliyofanywa ndani ya kipindi hicho. Vyombo vya kati vya mpakani hutumia herufi 22 za kwanza kama ufunguo thabiti wa uainishaji.
- Sera ya kikoa: huchagua CookieDomain::AUTO_TLD kiotomatiki, ambayo huchota lebo ya mwisho ya sufiksi ya umma kutoka kwenye Host ya ombi (inaweza kurekebishwa kwa kutumia with_tld_level); CookieDomain::fixed kwa kikoa maalumu kilichowekwa na CookieDomain::HOST_ONLY ili kikoa kiwe na upeo wa Host ya sasa pia vinaweza kutumiwa.
- RealIp: kichwa cha proxy hakikwaminiki kiotomatiki; baada ya kuita .trusted(), anwani halisi ya mteja hutambuliwa kwa mpangilio huu wa kipaumbele: CF-Connecting-IP, X-Real-IP, X-Forwarded-For, kisha hurejea kwenye anwani ya muunganisho wa mshirika iwapo hakuna kichwa kinacholingana au uaminifu haujawezeshwa.
- CaptchaToken: husoma uthibitishaji wa captcha uliofuatiliwa kwa base64url kutoka kwenye kichwa cha kurudia c na kuuingiza kwenye muktadha kwa ajili ya uthibitishaji wa API.
- Cors: inasaidia CorsOrigin::Any, CorsOrigin::Echo, na CorsOrigin::Fixed; inakamata kiotomatiki ombi za OPTIONS preflight na kurudisha 204; kwa chaguo-msingi content-type pekee ndiyo inayoruhusiwa, na kichwa cha captcha hupigwa kupitia allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: inathibitisha kikomo cha urefu wa baiti wa mwili wa ombi katika hatua ya middleware na kurudisha 413 Payload Too Large kinapozidiwa.
- TraceLog: lengo la kumbukumbu ya Info linalolingana linapowashwa, inarekodi mbinu, njia, msimbo wa hali, anwani ya mshirika, na muda wa mikrosekunde ya kila ombi.

## Protokoli ya Wire na Misimbo ya Hali

### Ufungaji wa Ombi na Jibu

Mbinu ya ombi imewekwa kuwa PUT; mwili ni CallLi moja iliyofungwa kwa icode:

- id_li: orodha ya nambari za mfuatano wa miito; nambari za mfuatano ni za kipekee ndani ya batch moja.
- func_li: Orodha ya ordinali za enum za vitendo
- arg_li: Orodha ya mizigo ya baiti iliyofungwa kwa icode kwa hoja zinazolingana

Jibu hurudisha HTTP 200, likitumia ufungaji dhahiri unaotegemea urefu ndani ya HTTP/1.1 Transfer-Encoding: chunked au mtiririko wa DATA wa HTTP/2 na HTTP/3; uchanganuzi hautegemei mipaka ya ugawaji wa tabaka la usafirishaji:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Ndani ya batch moja, call_ids tofauti huandikwa tena katika mpangilio halisi wa ukamilishaji; ncha ya mtiririko ya upande wa seva hutuma fremu nyingi za StreamItem mfululizo kwa call_id moja, zikifuatiwa na fremu ya StreamEnd au fremu ya hitilafu. Call_id ikiwa 0, inaonyesha hitilafu ya ufungaji wa kiwango cha batch kama vile kushindwa kufasiri, kupita kiwango cha idadi, au kuzidi kikomo cha ukubwa.

### Ufafanuzi wa Misimbo ya Hali

Uwakilishi wa msingi hutumia u8 kwa hali ya kila mlio; mfumo huchagulia maana zifuatazo:

- Ok: Mlio wa Unary umefanikiwa; payload ni baiti za icode za thamani iliyorudishwa
- StreamItem: Kipande kimoja cha data ya mtiririko; payload ni baiti za icode za aina ya kipande
- StreamEnd: Mtiririko umekamilika kwa kawaida; payload ni tupu
- Err: Hitilafu ya tabaka la biashara imerudishwa; payload ni baiti za icode za aina ya hitilafu ya ncha
- Captcha: Uthibitishaji wa binadamu unahitajika; payload ni data hiari ya changamoto ya captcha
- NeedSignin: Hajaingia au session imeisha
- NoPermission: Haki hazitoshi
- RateLimit: Kikomo cha kasi kimefikiwa
- MissFunc: Ordinali ya kitendo haipatikani au imedharauliwa
- ArgsInvalid: kushindwa kufasiri mwili wa ombi, hoja za ingizo, au kichwa cha ombi cha captcha.
- BatchLimit: Idadi ya miito au ukubwa wa payload kwa batch imezidi kikomo
- Internal: Hitilafu isiyoletajwa ya ndani ya seva
- MiddlewareErr: Middleware imekataa au imekosa kutekeleza

### Utaratibu wa Kujaribu Upya Captcha

Wakati sub-call nyingi zinazofanywa kwa pamoja zinazua Captcha kwa wakati mmoja, frontend haunganishi maombi ya captcha; badala yake, huita kazi ya async ya captcha iliyosajiliwa na mtumiaji kwa kila call_id, kisha ituma tena ombi moja la PUT linalobeba cheti cha base64url katika kichwa cha ombi la HTTP `c` moja kwa moja kwenye seva.

## Uzalishaji wa Msimbo na Ubadilishaji Hatua kwa Hatua

### Uchunguzi na Hujia za CLI

Zana ya CLI huchanganua hujia kupitia clap_args na kuchunguza moduli na kazi za umma chini ya direktori maalumu ya chanzo:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Hujia ya nafasi: njia ya direktori ya chanzo cha API ya Rust (inayomo mod.rs au lib.rs).
- --rs: Direktori ya toleo kwa enums zilizozalishwa, viungio vya njia, na ya dispatcher ya Rust
- --js: Direktori ya toleo kwa codecs zilizozalishwa za frontend, kazi za endpoint, na maelezo ya aina
- --runtime: Njia ya uingizaji wa runtime ya frontend katika msimbo uliozalishwa; thamani chache ni ./_.js
- --icode-pkg: jina la kifurushi cha uingizaji cha runtime ya msingi ya icode katika msimbo uliozalishwa; thamani chache ni @i18n.site/icode.
- --bigint-type: hupanga alias maalumu ya aina kwenye codec ya BigInt (u64n au i64n); hulegea thamani zilizotenganishwa kwa koma au bendera zinazorudiwa.

### Uzalishaji wa Enums Tuli Hatua kwa Hatua na Miundo ya Hujia

Kila uchunguzi huanza kwa kusoma faili zilizozalishwa tayari na kulinganisha namba kwa jina kamili la kazi; kazi mpya hupewa namba inayofuata mfululizo, kazi zilizofutwa hubaki na namba zao kama nafasi ya maoni ambayo haiwezi kutumiwa tena, na kazi iliyorejeshwa yenye jina lifu linaendelea kutumia namba yake ya awali, hivyo kuhakikisha uendanao wa itifaki kati ya vitoleo wakati wa utoaji wa gray na kuanzisha upya kwa haraka:

```rust
// USIHEKILI , ZALISHWA NA hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Kwa hujia za kazi za biashara (isipokuwa vigezo vya mfumo), kanuni zifuatazo hutumika kiotomatiki:

- Hakuna hujia za biashara: tumia payload tupu moja kwa moja; hakuna muundo unaozalishwa.
- Hujia moja ya biashara ambayo tayari ni muundo maalumu: tumia muundo huo moja kwa moja.
- Vigezo vya ingizo vya scalar, kifungu, au enum moja, pamoja na kazi zenye vigezo vingi, huzalisha kiotomatiki muundo fiche wa ingizo katika faili iliyozalishwa ili kubeba maudhui ya icode na maoni yanayoendelea, hivyo kurahisisha kuongeza vigezo vya hiari mwishoni baadaye bila kuvunja uendanao na wateja wa zamani.
- Ikiwa kazi ya biashara inakubali hoja kama &str au &[u8], muundo wa hoja unaozalishwa hupakia kiotomatiki vigezo vya muda wa uhai na kukopa kutoka kwenye kiolesura cha ombi kwa utatuzi usiokopa nafasi; vigezo vya Option vinavyofuatana mwishoni huwekewa kiotomatiki alama za thamani chaguo-msingi za icode.

### Ufuatiliaji na Uthibitishaji wa Ufikikaji wa Aina

Kikaguzi huanzia kwenye aina za vyanzo vya kiolesura vinavyofichuliwa na kila njia, kisha hufuatilia chini kupitia hoja, thamani zinazorudishwa, vipengele vya StreamTx, na makosa ya biashara ili kufuatilia miundo maalum, enums, na majina ya aina yaliyorejelewa katika moduli na nafasi ya kazi:

- Ni aina zinazoweza kufikiwa kikamilifu kutoka kwenye kiolesura pekee zinazozalishwa; miundo ya ndani ya data isiyo ya umma haifichuliwi kwa sehemu ya mbele.
- Miundo ya jumla hupewa umbo moja kwa kila hoja ya aina ya kiolesura; majina ya aina hutatuliwa kwa uwazi.
- Sifa za kuruka uga na thamani chaguo-msingi ya const hulinganishwa; ikiwa thamani chaguo-msingi ina usemi tata usioweza kutathminiwa upande wa kimiminika, hitilafu ya wakati wa ukaguzi huarifiwa.
- Kwa aina za nambari zinazohitaji usahihi kamili wa biti 64, --bigint-type hupanga jina la aina lililobainishwa kwenye kodi ya BigInt ili kuepuka kupoteza usahihi kutokana na nambari za uendeshaji zenye usahihi maradufu za kivinjari.
- Ikiwa aina maalum inayoweza kufikiwa haina icode Encode au Decode derive, awamu ya ukaguzi huarifu hitilafu ikiwa na njia kamili ya faili.

### Muundo wa Vitu vya JS na Uhamishaji wa Maoni

Kwa kufuata mtindo wa ukokotoaji kimiminika wa [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), uzalishaji wa msimbo wa sehemu ya mbele unatekelezwa kwa Rust safi bila kutegemea mazingira ya uendeshaji ya Node au Bun:

- Miundo na tupeli hudumisha uwakilishi wao hafifu wa orodha ya nafasi; wakati wa ukokotoaji, vikombo vya asili vinavyotumiwa mara kwa mara hutolewa na kuwekwa katika _e.js na _d.js za pamoja; aina zenye saini sawa ya waya hurekodiwa tena kiotomatiki kwa ajili ya kutumiwa upya, hali inayowezesha bundla kufanya tree-shaking kadiri inavyohitajika.
- Kitu cha konstanti cha fahirisi ya uga huzalishwa sambamba na kila muundo, huku kikiiwezesha kuvunja orodha na kufikia uga kwa jina kupitia konstanti za fahirisi, bila gharama yoyote ya kuzungusha kitu.
- Enums zisizobeba bete huzalisha vitu vya konstanti vya nambari vilivyo na majina; enums zinazobeba bete huzalisha muungano wa tupeli uliotofautishwa; enums na miundo ya makosa ya biashara hupangwa kiotomatiki kwenye kodi ya utatuzi wa makosa ya kuita inayolingana.
- Kila faili ya kiolesura huingiza vitu vya msingi vya kuita kutoka ./_.js, huku ikipanga kiotomatiki utambulisho wa kazi, kodi ya ingizo, kodi ya tokeo, na kodi ya utatuzi wa makosa.
- Pia huzalisha kwa usawazishaji faili kamili za utoaji wa .d.ts, kwa kutumia tupeli zilizowekewa majina za TypeScript ili kuhifadhi majina yote ya viwanja, aina za konstanti za fahirisi ya viwanja, na ufafanuzi wa tofauti za enum.
- Huchimba comments za maelezo kutoka msimbo chanzo wa Rust na kuzipitisha kiotomatiki kwenye vitendaji, vigezo, miundo, viwanja, na tofauti za enum katika faili za .js na .d.ts zilizozalishwa.

## Ubofya na urahisi wa upande wa mbele

### Mipangilio ya wakati wa utekelezaji

Wakati wa utekelezaji wa upande wa mbele, ./_.js hutoa State, StatusError, na vifungu vifuatavyo vya mipangilio ya mazingira:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Weka anwani ya msingi ya API au kiambishi cha njia
setBase('/api')

// Hiari: rekebisha kikomo cha kikundi (chaguo-msingi: hadi vipengele 64 na 256 KiB kwa kila kundi).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Jisajili mantiki ya kiisaghalo ya dirisha linalojitokeza la CAPTCHA; kila kitendaji hulikita kwa mtoto bila kuunganisha
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Jisajili kifungu cha msimbo wa hali cha jumla; thamani inayorudishwa inaweza kutumiwa kufuta usajili.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Miidho ya biashara na uunganishaji wa vikundi kiotomatiki

Vitendaji vilivyozalishwa vya upande wa mbele hufanya kazi kwa namna sawa kabisa na vitendaji kawaida vya kiisaghalo; wakati wa utekelezaji huhifadhi folio ya maombi yaliyosubiri kwa kila njia na huruhusu kupitisha ishara na vichwa kupitia kigezo cha hiari kilicho mwishoni:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Ombi za njia ileile ndani ya mzunguko wa matukio huja pamoja katika PUT moja kupitia mikro-kazi
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Viwanja vinaweza kufikiwa kwa kutumia uondoaji au vigezo vya muundo-kielelezo, bila vitu vya kufunika vya ziada
const [uid, name] = user
console.log(uid, name, user[User.name])

// Makosa ya biashara yenye aina imara huchanganuliwa kiotomatiki kisha yakatirirwa
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Fungu lisilo sahihi')
  }
}

// Uhamishaji wa mtiririko upande wa seva hurudisha AsyncIterable na unauwezesha kughairi kwa kutumia AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Kanuni za kuunganisha na kutuma moja kwa moja:

- Ombi za unary katika njia ileile huingizwa katika folio, na kazi ndogo huwekwa kwenye kipengele cha kwanza ili kutoa folio kwa pamoja; wakati idadi ya vipengele au idadi ya byte zilizosimbwa inapofikia kikomo, bado hutumwa mara moja.
- Ombi za kujaribu tena zenye kichwa cha captcha c, mizigo yenye ukubwa kupita kikomo cha baiti cha kundi moja, na ombi za mtiririko upande wa seva hupita moja kwa moja foli ya makundi na kutoa ombi za PUT zinazojitegemea, hivyo kuzuia kufutwa kwa ombi la mtiririko kutoka sehemu ya mbele kumaliza kwa ajabu ombi fupi katika kundi hicho.

## Kashe ya Cheti Inayobadilika

Kwa hali za TLS na QUIC zenye maeneo mengi, hutoa mkataba wa kupakia cheti na kashe isiyo na kufuli ya kiini kimoja:

- Urekebishaji wa uhifadhi uliotenganishwa: hio_cert_trait::CertLoader haistahili kiungo cha Send, hivyo tabaka la chini linaweza kuhifadhi moja kwa moja mkusanyiko wa viungo unaohusishwa na uti; load hukubali SNI ya hiari (hurejesha CertScope::Default wakati SNI haipo) na huunga mkoa mipaka ya Exact na Wildcard.
- Uunganishaji na uondoaji kwa wakati mmoja: hio_cert::CertStore hugawanywa kupitia Rc ya kila kiini; upakuaji wa baridi unaofanywa kwa wakati mmoja kwa eneo lilelile huunganishwa kuwa upakuaji mmoja wa juu wenye udhibiti wa muda; huunga mkoa sera za uondoaji za S3-FIFO na LRU, kashe hasi kwa matokeo matupu na makosa, na usafishaji wa mara kwa mara wa nyuma.
- Uondoaji ulio salama kuhusu muda wa kutumika: cheti kilichopita muda wake kinapogunduliwa, ExpiredCert yenye alama ya SHA-256 ya cheti cha jani hupitishwa kwa CertLoader::remove, hivyo kuzuia kufutwa kwa ajabu cha cheti kilichotolewa hivi karibuni wakati wa kuendelezwa kwa wakati mmoja.
- Utumiaji tena wa kutegemea itifaki: CertStore ileile huzalisha na kuhifadhi mipangilio ya seva ya TCP na QUIC kupitia resolve_tcp na resolve_quic kulingana na orodha za ALPN zilizowekwa, na hutekeleza kiolesura cha SniResolve kwa ajili ya kuunganishwa moja kwa moja na mkabiliano wa TLS.

## Kuzimwa kwa ustadi na kuanzisha upya bila kukatika

### Alama za kuzima na kumaliza viungo

Seva hufuatilia alama za kukatika na kumaliza kupitia hio_signal::ShutdownFlag (Server::with_shutdown_flag au kiolesura cha Server::with_ctrl_c):

- Alama inapopokelewa, inaacha mara moja kukubali viungo vipya, inaamsha na kufunga viungo vya muda mrefu visivyotumika; wakati huohuo, inatumia fremu za GOAWAY kwa viungo vya HTTP/2 na HTTP/3 vinavyofanya kazi ili kuwajulisha wateja kuhama.
- Inasubiri ombi zinazofanywa na mitiririko inayofanya kazi ikamilike kwa kawaida ndani ya muda wa drain_timeout, kisha inarejesha kwa ustadi viungo vilivyobaki na kumaliza mchakato ukati wa muda huo ukapita.

### Kuanzisha upya kwa joto kwenye Linux na Uunganishaji wa systemd

Kwa kulenga usanifu wa Linux wenye mizunguko ya matukio inayojitegemea kwa kila kiini, hio_restart na hio_quic_dcid hushirikiana kufikia kuanzisha upya kwa joto bila kupoteza pakiti hata moja:

- Ugawaji wa trafiki na uhamishaji wa TCP kiwango cha kernel: kila kiini cha mfanyakazi hakisikiliza kwenye port kupitia SO_REUSEPORT; kwenye Linux, KernelRouter hunda ramani ya pamoja na kuambatisha BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Mara tu toleo jipya linapokuwa tayari, uzalishaji wa active_gen hubadilishwa ili kuelekeza mahitaji mapya ya muunganisho kwenye mchakato mpya, wakati net.ipv4.tcp_migrate_req inahamisha mahitaji ya handshake ambayo hayajachukuliwa bado kwa accept.
- Uelekezaji wa QUIC kulingana na DCID: seva ya QUIC huweka toleo la magic, namba ya uzalishaji, na ID ya kiini cha mfanyakazi katika utambulisho wa muunganisho wa kuelekezwa DcidRoute. Wakati wa dirisha la uboreshaji, programu ya eBPF huielekeza pakiti za handshake zenye kichwa kirefu kwenye uzalishaji mpya, na pakiti za data zenye kichwa kifupi zilizobeba uzalishaji wa zamani kurudi kwenye kiini husika cha mchakato wa zamani, ambacho hushirikiana kwa kutoa HTTP/3 GOAWAY ili kuongoza uhamishaji wa mteja.
- Mchakato wa uratibu wa systemd: kitengo cha huduma hutumia hali ya Type=notify; SdNotify hujulisha systemd kuhusu hali za Ready, Reloading, na Stopping, na hupitisha desipeta ya faili ya ramani ya BPF kupitia soketi ya Unix domain kabla ya kuambulia toleo la zamani kuanza kumaliza mahitaji yaliyosalia.
- Njia mbadala ya mashine ya maendeleo na mazingira yenye vizuizi: kwenye macOS au katika mazingira yasiyo na vikundi vya CAP_BPF / CAP_NET_ADMIN, mfumo hujishusha kiotomatiki hadi kufikisha desipeta ya faili ya kusikiliza kupitia SCM_RIGHTS ya soketi ya Unix domain (handoff_listener) na kukamilisha kumaliza mahitaji ya muunganisho kwa kushirikiana na GOAWAY.

## Kujenga Kazi Hii

Crate zinategemea runtime kupitia mahitaji ya `path` yaliyowekwa karibu na `version` ya registry, hivyo nakala iliyochukuliwa ya [hio](https://atomgit.com/net3/hio) lazima iwe upande wa hifadhi hii. `cargo publish` huondoa `path` na kuhifadhi mahitaji ya `version`, hivyo mpangilio wa ndani haubadili toleo linalotolewa.
