# hio_api

Fframwaith unedig ar gyfer HTTP (HTTP/1.1, HTTP/2, HTTP/3), storio tystiolaethau ddeinamig a phrosesu grŵp ffrydio, a adeiladwyd ar amserlen asyncronaidd lleol-dedl hio a chodwr deuaidd colofnol [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Mae pob cais RPC yn defnyddio PUT yn unffurf; mae mewnbwn, allbwn a gwallau busnes i gyd wedi'u codio â icode. Mae un cais yn cefnogi galwadau cydamserol amlgyfunol a thwll ffrydio ochr-gweinydd, ac mae enwgrif cynyddol a modiwl galw ochr-borwr yn cael eu cynhyrchu'n awtomatig drwy sganio pur yn seiliedig ar gonfensiwn, heb ficros.

## Nodau Dylunio

- Gweinydd aml-brotocol unedig: darperir HTTP/1.1 yn ddiofyn, tra bo TLS, HTTP/2 (QUIC yn gwbl fewn-haus) a HTTP/3 yn cael eu galluogi ar alw drwy nodweddion, gan ddatgelu abstracsiwn gyson o rutio ac ymatebion ffrydio.
- Architectura heb gloi ac yn lleol-dedl: mae'n etifeddu model cylch digwyddiadau unigryw pob craidd hio; nid yw llwybrau poeth yn cyflwyno cloeon rhwng craiddau, gweithrediadau atomig na bocsio dosbarthu deinamig, ac mae'r gadwyn o feddalwedd canol yn cael ei monomorffio ar adeg ymgodymu.
- Prosesu grŵp a ffrydio amlgyfunol: mae'n cefnogi gosod meddalwedd canol annibynnol ar lwybrau. Mae galwadau cydamserol i'r un llwybr yn cael eu pacio i mewn i un PUT; mae'r gweinydd yn eu gweithredu'n gydamserol ac yn eu hysgrifennu'n ôl yn nhrefn cwblhau drwy ffrydio amlwg wedi'i ddiffinio â fframiau, ac mae hefyd yn cefnogi twllau parhaus ochr-gweinydd ar gyfer un galwad.
- Mechanwaith argest pen ysgrifennu: mae'r cynhyrchydd cod yn sganio arwyddion rhyngwyneb ar adeg ymgodymu am SetCookie neu SetHeader ac yn cynhyrchu RpcHandler::writes_head. Mae'r gweinydd yn ohirio fflwshio pennawdau ymateb nes bod pob galwad pen ysgrifennu wedi'i gwblhau, yna mae'n uno'r pennawdau ac yn aildechrau allbwn ffrydio.
- Cach tystiolaethau ddeinamig heb gloi ar un craidd: mae'n llwytho ar alw yn ôl SNI ac yn uno cais cydamserol, gan gefnogi rhannu nododau gwyllt a chysylltiadau dyddiad dod i ben. Mae'r un enghraifft o'r cach yn rhyddhau gosodiadau gweinydd TCP a QUIC yn y drefn honno yn ôl ALPN.
- Cynhyrchu cod pur yn seiliedig ar gonfensiwn, heb ficros: mae'n defnyddio dadansoddiad cystrawen Rust i sganio'r cyfeiriadur confensiwn a ffwythiannau asyncronaidd cyhoeddus, gan gynnal yn raddol enwgrif o ffwythiannau ag IDau na chânt eu hailddefnyddio a dosbarthiwr, ac yn cynhyrchu ar alw fodiwlau JS y gellir eu tynnu a datganiadau mathau llawn sy'n cyd-fynd â [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Batchio awtomatig di-dorri a chadwain CAPTCHA: Mae'r rhaglen weithredu ar y porwr yn grwpio micro-dasgau'n awtomatig yn ôl llwybr; anfonir galwadau ffrydio ochr-gweinydd yn annibynnol ac maent yn cefnogi canslo. Pan fydd cod statws CAPTCHA yn cael ei ysgogi, ni chynhwysir y ffenestri pop-up—ceir ailgeisio pob galwad yn unigol, gyda'r credydau'n cael eu dychwelyd drwy benawdau'r gofyniad.
- Ailgychwyn heb ymyrryd a diffodd yn dda: mae'n integreiddio signal ShutdownFlag ar gyfer draenio, ac yn darparu llif ailgychwyn poeth heb golli paciau ar Linux mewn cydgysylltiad â systemd, gan gynnwys symud TCP a llywio QUIC lefel y gronyn yn seiliedig ar godio DCID.

## Drefn y Modwl

Nid yw'r gweithfan hon yn cynnwys ond y pecyn RPC lefel uchel:

- core (hio_api_core): y gronyn prosesu batchio ffrydio sy'n seiliedig ar icode, sy'n diffinio fframing ymatebion penodol, codau statws State, cyd-destun gofyniad Ctx a mynediad priodweddau, storio cachu ar gyfer pob casglu, y rhwystr pen ysgrifennu RpcHandler::writes_head, a StreamTx.
- cookie (hio_api_cookie): meddalwedd canolrwyd Cwcys Dyfais a thynnydd DeviceId; mae un Cwcys i yn cario adnabyddiad hyd sefydlog a dyddiad cyhoeddi.
- captcha (hio_api_captcha): tynnydd credydau ailgeisio Captcha, gan ddehongli'r base64url heb ei lapio yn y penawd c.
- gen (hio_api_gen / hio-api-gen): offeryn CLI sy'n sganio cystrawen Rust ac yn cynhyrchu cod, sy'n dehongli dadleuon drwy clap_args ac yn cynhyrchu enwm Func sy'n sefydlog yn raddol, dosbarthwr ochr-gweinydd, modwlau codio blaenffrynt, a datganiadau mathau.
- js: y rhaglen weithredu ochr-borwr _.js, sy'n darparu ciw batchio awtomatig sy'n uno ar sail micro-dasgau, dehongli fframiau ffrydio, ailgeisio captcha annibynnol, a hookiau cod statws.

## Effeithlonrwydd y Gwaelod

### Diffiniad Rhyngwyneb yn Seiliedig ar Gonfensiwn Pur, Heb Ficro-destun

Yn dilyn confensiynau cyfeiriadur [hpc](https://github.com/i18n-site/hpc), caiff is-fodwlau cyhoeddus o dan y gwreiddyn eu sganio ac maent yn cyfateb i grwpiau llwybrau; caiff ffwythiannau async cyhoeddus o fewn is-fodwl eu datgelu'n uniongyrchol fel rhyngwynebau heb fod angen nodiadau macro gweithredol ar ffwythiannau busnes.

Er enghraifft, dyma'r mapio cyfeiriadur:

- Caiff y modwl cyhoeddus pub_api yn api/mod.rs ei ddatgelu fel y modwl llywio gen::pub_api
- Caiff y ffwythiant async cyhoeddus signin yn api/auth.rs ei ddatgelu fel rhyngwyneb o dan y grŵp hwnnw.

Caelir dosbarthu paramedrau'n awtomatig yn ôl math yn ystod dehongli cystrawen:

- Nid yw primitifau a delwyr y fframwaith, gan gynnwys &Ctx, SetCookie, SetHeader, a StreamTx, yn cael eu cynnwys yn rhestr paramedrau'r blaenffrynt.
- Datganiwyd echdynwyr yn unffurf drwy Ext, e.e. Ext(user): Ext<AuthUser>; defnyddir llwybrau llawn ar gyfer mathau busnes, e.e. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, a echdynnir yn awtomatig gan y cyd-destun gweinydd.
- Mapirir pob paramedr sy'n weddill i argumentau galw'r rhanbarol blaen yn nhrefn y datganiad, gyda'r cyllid cyfan yn cael ei drosglwyddo fel icode.

Enghraifft o ffwythiant busnes:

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

// Galw unar: hepgor yr ail baramedr generig pan nad oes angen math gwall arferol.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Echdynwyr arferol a gwallau busnes cryf-dypedig.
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

// Rhyngwyneb pen-ysgrifennu: marcir fel true yn writes_head a gynhyrchir pan fydd y llofnod yn cynnwys SetCookie neu SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Dychwela cod statws CAPTCHA gyda chyllid her dewisol.
    return Err(State
  }
  os pwd.len() yn llai na 6 {
    // Caiff gwallau busnes eu trosi'n awtomatig yn fframiau gwall â phwysau cryf drwy ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Pŵer ffrydio ar y gweinydd: cyhoeddi nodiadau'n barhaus drwy StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Pan fydd y cleient yn datgysylltu, mae send yn dychwelyd gwall; gadael ar unwaith a rhyddhau'r tasg uwchlaw.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractors a Chachio Mewn-Batch

Mae galwadau cydamserol yn yr un batch yn rhannu'r cyd-destun gofyniad Ctx. Unwaith y bydd extractors addasol yn gweithredu Extract, caiff ei gachio gan TypeId yn y cyd-destun lleol y thread o fewn y batch hwnnw, gan atal galwadau is-sub cydamserol o ymholi'n ddiangen i gyflwr mewngofnodi neu'r gronfa ddata.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract ar gyfer AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Torri'r is-galwad bresennol yn uniongyrchol gyda chod statws fframwaith.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barricâd Pennawd-ysgrifennu a Gweithredu Ar Adeg Un

Mae'n rhaid anfon pennawdau ymateb HTTP cyn y darn corff cyntaf; fel arall, ni all y gweinydd allbynnu Set-Cookie mwyach.

Mae'r cynhyrchydd cod yn cynhyrchu RpcHandler::writes_head(&self, func_id: u32) -> bool yn seiliedig ar arwyddion swyddogaethau busnes; mae'r gweinydd yn newid modd allbynnu yn dibynnu a yw'r batch yn cynnwys galwadau write-head:

- Ar gyfer batch arferol heb rhyngwynebau write-head, mae'r haen allanolaf yn gwaredu pennawdau ymateb HTTP ar unwaith ar ôl eu hysgrifennu; mae is-galwadau'n gweithredu ar yr un pryd ac yn ysgrifennu fframiau yn ôl trefn cwblhau.
- Pan fydd y batch yn cynnwys rhyngwynebau write-head, mae'r holl is-galwadau'n dal i gael eu lansio ar yr un pryd, ond mae gwaredu pennawdau ymateb HTTP yn cael ei ohirio nes bod pob galwad write-head wedi cwblhau; mae fframiau o alwadau arferol a gwblhawyd yn gynharach yn cael eu paratoi mewn byffer cof. Pan fydd y galwad write-head olaf yn cwblhau neu'n gadael yn gynnar, mae'r pennawdau ymateb yn cael eu cyfuno a'u hanfon ar unwaith, mae'r byffer yn cael ei wagio, ac mae allbynnu ffrydio uniongyrchol yn parhau.

### Llywio, Middleware, a Chychwyn

Mae llywio yn defnyddio cynulliad generig seiliedig ar gadwyn, gan gefnogi cyd-fodolaeth llwybrau HTTP cyffredin a llwybrau prosesu batch grwpiedig; mae'r holl lwybrau a middleware yn cael eu monomorffio ar adeg cyfieithu heb gost dyfarniad dynamig. Mae haenau'n lapio o'r tu mewn i'r tu allan yn nhrefn cofrestru; mae haenau a gofrestrwyd yn ddiweddarach yn gorwedd ar yr ochr allanol ac yn derbyn gofynion yn gyntaf.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grŵp cyhoeddus: mowntiwch y middleware Cookie dynodwr-dyfais
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grŵp awdurdod: ychwanegwch haenau middleware annibynnol yn ddewisol cyn eu cyfuno â'r prif lwybr
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Llwybr HTTP arferol.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware allanol cyffredin.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Mae cwcis dyfeisiau traws-ffin yn gofyn i gredydau gael eu galluogi'n benodol
        .with_credential(true)
        // Mae'r pennawd ailgeisio captcha yn gofyn am restru ganiatâd penodol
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

Mae'r Server hio_srv::Server sylfaenol yn darparu pwyntiau mynediad penodol i'r gyriant: Server::on(core, addr) a Server::with_listener(listener); pan fo nodwedd h3 wedi'i galluogi, mae with_alt_svc a serve_h3(app, h3_cfg) yn caniatáu gwasanaethu HTTP/1.1, HTTP/2, a HTTP/3 ar yr un port ar yr un pryd, gan rannu'r un fforddio, meddalwedd ganolrwydd, a baner cau i lawr.

### Meddalwedd Ganolrwydd a Defnyddiolion Gofyniad

Wedi'i ddisgleirio o [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) a [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) i feddalwedd ganolrwydd ac echdynnwyr lleol i fflwch. Darperir Cwcis Dyfeisiau gan `hio_api_cookie`, meddalwedd ganolrwydd HTTP ar gyfer dibenion cyffredinol gan `hio_srv_mw`, a chredydau captcha gan `hio_api_captcha`:

- CookieI: defnyddia un cwci i y mae gwerth yn un deg a sodd o beidiau ar gyfer dynodwr dyfais ynghyd â dyddiad cyhoeddi pedwar nod penodol; pan fydd yn absennol neu'n anghywir, cynhyrchir byciau ar hap a'u dosbarthu mewn codiad base64url, gyda nodweddion HttpOnly, Secure, Path=/, Partitioned, a chyfnod amgylchwydd o saig cant o ddyddedd ar y mwyaf.
- Ailnewid awtomatig: pan fydd y dyddiad cyhoeddi'n mynd heibio i gyfnod adnewyddu arferol o tua 12 diwrnod neu'n disgyn yn y dyfodol, ailgyhoeddir yr un i gyda dyddiad cyhoeddi diweddarach; ni chaiff pennawd ymateb ei ysgrifennu ar gyfer gofyniadau o fewn y cyfnod. Mae procsïau ymyl yn defnyddio'r 22 nod cyntaf fel allwedd fforddio sefydlog.
- Polisïau parth: mae'n rhagosol i CookieDomain::AUTO_TLD, sy'n echdynnu label y sufs cyhoeddus olaf o Host y gofyniad (gellir ei addasu drwy with_tld_level); mae CookieDomain::fixed ar gyfer parth penodol a CookieDomain::HOST_ONLY i gyfyngu i'r Host cyfredol hefyd yn cael eu cefnogi.
- RealIp: nid yw pennawdau procsïo yn cael eu ymddiried ynddynt yn rhagosol; ar ôl galw .trusted(), datrysir cyfeiriad gwir y cleient yn ôl y drefn flaenoriaeth CF-Connecting-IP, X-Real-IP, X-Forwarded-For, gan ddychwelyd i gyfeiriad cysylltiad y cydymaeth pan nad oes pennawd yn cyfaddas neu pan nad yw ymddiriedaeth wedi'i galluogi.
- CaptchaToken: darllenir y credyd captcha base64url o'r pennawd ailgeisio c a'i chwistrellu i'r cyd-destun ar gyfer gwirio API.
- Cors: yn cefnogi CorsOrigin::Any, CorsOrigin::Echo, a CorsOrigin::Fixed; yn ymyrryd yn awtomatig â gofynion rhagflaen OPTIONS ac yn dychwelyd 204; yn ddiofyn dim ond content-type y caniateir, ac yn ychwanegu pen-cynnwys captcha drwy allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: yn dilyswch terfyn hyd beitau corff y gofyniad yn y cam meddalwedd-rhyngweithiol ac yn dychwelyd 413 Payload Too Large pan gaiff ei oresgyn.
- TraceLog: pan fydd y targed log Info cyfatebol wedi'i alluogi, yn cofnodi dull, llwybr, cod statws, cyfeiriad y cydymaith, a hyd amser y gofyniad ym myd-dros eiliadau ar gyfer pob gofyniad.

## Protocol Rhafel a Chodau Statws

### Fframio Gofyniadau ac Atebion

Mae dull y gofyniad wedi'i gyfyngu i PUT; y corff yw un CallLi wedi'i godio mewn icode:

- id_li: rhestr o rifau dilyniant galwadau; mae'r rhifau dilyniant yn unigryw o fewn yr un batch.
- func_li: Rhestr o rifau trefnol enwogaethau ffwythiannau
- arg_li: Rhestr o ddeunyddiau beit wedi'u codio mewn icode ar gyfer yr argymhellion cyfatebol

Mae'r ateb yn dychwelyd HTTP 200, gan ddefnyddio fframio penodol ar sail hyd o fewn HTTP/1.1 Transfer-Encoding: chunked neu lif DATA HTTP/2 ac HTTP/3; mae'r dadansoddiad yn annibynnol ar ymylon rhaniad haen cludo:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

O fewn yr un batch, ysgrifennir call_ids gwahanol yn ôl eu trefl gwblhau gwirioneddol; mae terfynedd ffrydio ochr-gweinydd yn allyrru fframiau StreamItem cyfagos lluosog ar gyfer yr un call_id, wedi'u dilyn gan ffram StreamEnd neu ffram gwall. Pan fo call_id yn 0, mae'n dynodi gwall fframio ar lefel y batch, megis methu dadansoddi, gorlif cyfrif, neu oresgyn terfyn maint.

### Diffiniadau Codau Statws

Mae'r cynrychioliad sylfaenol yn defnyddio u8 ar gyfer statws pob galwad; mae'r fframwaith yn neilltuo'r semantig canlynol:

- Ok: Llwyddodd y galwad unigol; y deunydd yw beitiau icode y gwerth dychwelyd
- StreamItem: Un eitem ddata ffrydio; y deunydd yw beitiau icode math yr eitem
- StreamEnd: Gorffennodd y ffrydio'n normal; mae'r deunydd yn wag
- Err: Gwall haen fusnes a ddychwelwyd; y deunydd yw beitiau icode math y gwall terfynedd
- Captcha: Angen cadarnhau bod yn ddynol; mae'r deunydd yn ddata her captcha ddewisol
- NeedSignin: Heb fewngofnodi neu mae'r sesiwn wedi dod i ben
- NoPermission: Diffyg awdurdodau
- RateLimit: Cyffyrddwyd â'r terfyn cyfradd
- MissFunc: Ni chafwyd y rhif trefnol ffwythiant neu fe'i datgysylltwyd
- ArgsInvalid: methu dadansoddi corff y gofyniad, yr argymhellion mewnbwn, neu ben-cynnwys gofyniad captcha.
- BatchLimit: Goresgynwyd y terfyn ar nifer y galwadau neu faint y deunydd fesul batch
- Internal: Gwall mewnol annisgwyl ar y gweinydd
- MiddlewareErr: Gwrthodwyd y meddalwedd-rhyngweithiol neu fethodd ei gweithredu

### Mecanwaith Ailgeisio Captcha

Pan fydd sawl is-alwad cyfoes yn sbarduno Captcha ar yr un pryd, nid yw'r rheng flaen yn uno'r hysbysiadau captcha; yn hytrach, mae'n galw'r ffwythiant captcha asynchroneg a gofnodwyd gan y defnyddiwr yn annibynnol ar gyfer pob call_id, ac yna'n ail-anfon un cais PUT sy'n cario'r credyd base64url yn y penrhawd gais HTTP `c` yn uniongyrchol i'r gweinydd.

## Cynhyrchu Cod ac Esblygiad Graddol

### Sganio a Dadleuon CLI

Mae'r offeryn CLI yn dadansoddi dadleuon drwy clap_args ac yn sganio modiwlau a ffwythiannau cyhoeddus o dan gyfeiriadur ffynhonnell penodol:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Dadlen safle: llwybr i gyfeiriadur ffynhonnell API Rust (sy'n cynnwys mod.rs neu lib.rs).
- --rs: Cyfeiriadur allbwn ar gyfer enwau-cenedl Rust a gynhyrchir, mewnblaniadau llwybrau, a'r dosbarthwr
- --js: Cyfeiriadur allbwn ar gyfer codwyr rheng flaen a gynhyrchir, ffwythiannau terfyn, a datganiadau math
- --runtime: Llwybr mewnblannu ar gyfer y rhaglen amser-rhedeg y rheng flaen yn y cod a gynhyrchir; rhagosodiad yn defnyddio ./_.js
- --icode-pkg: Enw'r pecyn mewnblannu ar gyfer y rhaglen amser-rhedeg sylfaen icode yn y cod a gynhyrchir; rhagosodiad yn defnyddio @i18n.site/icode.
- --bigint-type: Mapio enw cyfnewid math penodol i godwr BigInt (u64n neu i64n); cefnoga gwerthoedd wedi'u gwahanu â choma neu faneri ailadroddus.

### Cynhyrchu Enwau-cenedl a Strwythurau Dadleuon sy'n Sefydlog yn Raddol

Mae pob sgan yn darllen y ffeiliau a gynhyrchwyd eisoes yn gyntaf ac yn cyd-fynd â'r rhifoli yn ôl enw llawn y ffwythiant; mae ffwythiannau newydd yn cael y rhif dilynol nesaf, mae ffwythiannau a ddilewyd yn cadw eu rhif fel nodwedd sylw nad yw byth yn cael ei ail-ddefnyddio, ac mae ffwythiant a adferir o'r un enw yn parhau i ddefnyddio ei rif gwreiddiol, gan sicrhau cydnawsedd protocol ar draws fersiynau yn ystod rhyddhau llwyd a ailgychwynnau poeth:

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

Ar gyfer dadleuon ffwythiannau busnes (heblaw am baramedrau fframwaith), cymhwysir y rheolau canlynol yn awtomatig:

- Dim dadleuon busnes: anfon cyfluchin wag yn uniongyrchol; ni chynhyrchir strwythur.
- Egni masnachol unig sydd eis wrth gwrs yn strwythur addas: ailddefnyddiwch y strwythur hwnnw yn uniongyrchol.
- Paramwbrau mewnbwn unig, sgwlar, neu enw, ynghyd â ffwythiannau llawer-paramwbr, yn creu strwythur mewnbwn cudd yn y ffeil a gynhyrchir i gario nodiannau ymlaen metadata icode, gan wneud hi'n haws ychwanegu paramwbrau dewisol ar y gweddyn yn nes ymlaen heb ddinistrio cy gysondeb cleientiau hynafol.
- Os yw swyddogaeth fusnes yn derbyn dadleuon fel &str neu &[u8], mae'r struct dadleuon a gynhyrchir yn cario paramedrau oes yn awtomatig ac yn benthyg o bwffer y cais gyda dadgodio heb gopïo; nodir paramedrau Option sy'n dilyn ei gilydd ar y diwedd yn awtomatig â marcardiau gwerth rhagosodedig icode.

### Trecio a Dilysu Cyrraeddadwyedd Mathau

Mae'r sganwr yn dechrau o'r mathau rhyngwyneb craidd a ddatgelir gan bob llwybr ac yn olrhain i lawr drwy ddadleuon, gwerthoedd dychwelyd, eitemau StreamTx a gwallau busnes i ddilyn strwythurau addasedig, mathau rhagar ac enwau mathau a gyfeirir ar draws unedau a'r gweithgan:

- Dim ond mathau sy'n wirioneddol gyrraeddadwy o'r rhyngwyneb y caiff eu cynhyrchu; nid yw strwythurau data preifat mewnol yn cael eu datgelu i'r blaenwyneb.
- Mae strwythurau generig yn cael eu monomorffio yn unigol ar gyfer argymhellion mathau pob rhyngwyneb; mae enwau mathau yn cael eu datrys yn tryloyw.
- Mae nodiadau neilltu a gwerthoedd rhagosodedig cyson ar lefel maes yn cael eu cysoni; os yw gwerth rhagosodedig yn cynnwys mynegiad cymhleth na ellir ei werthuso ar y rhan statig, caiff gwall sganio ei adrodd.
- Ar gyfer mathau cyfan sydd angen cywirdeb llawn chwe deg pedwar bit, mae --bigint-type yn mapio enw arall penodol i goddecwr BigInt er mwyn osgoi colli cywirdeb oherwydd rhifau ddeg-d
- Os nad oes gan fath cyfarneiddiol gyrraeddadwy deilliad icode Encode neu Decode, mae'r cam sganio'n adrodd gwall gyda llwybr y ffeil union.

### Strwythur Arteffact JS a Phasio Sylwadau Trwy

Yn dilyn arddull cyfansoddi statig [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), mae cynhyrchu cod blaen-drefn yn cael ei weithredu mewn Rust pur heb ddim dibyniaeth ar amser rhedeg Node neu Bun gwesteiol:

- Mae strwythurau a thuplau yn cadw eu cynrychioliad arae safleol cydwasgedig; ar adeg cyfansoddi, mae cyfunyddion brodorol a ddefnyddir droeon yn cael eu tynnu allan i ffeiliau rhannu _e.js a _d.js; mae mathau â'r un arwyddion gwifren yn cael eu hail-allforio'n awtomatig i'w ail-ddefnyddio, gan alluogi tree-shaking gan y pecynnydd ar alw.
- Mae gwrthrych cysonion mynediad maes yn cael ei gynhyrchu mewn cysondd â phob strwythur, gan gefnogi dadelfennu arae a mynediad maes ar sail enw drwy gysonion mynediad, heb unrhyw gost ychwanegol o lapio gwrthrych.
- Mae enwadau heb gyflen yn cynhyrchu gwrthrychau cysonion cyfanrif enwedig; mae enwadau sy'n cario cyflen yn cynhyrchu undodau thuplau gwahaniaethol; mae enwadau a strwythurau camgymeriadau busnes yn cael eu rhwymo'n awtomatig i ddecodwr camgymeriad y galwad gyfatebol.
- Mae pob ffeil rhyngwyneb yn mewnforio'r elfennau galw sylfaenol o ./_.js, gan rwymo'n awtomatig yr ID ffwythiant, y codeir mewnbwn, y ddecodwr allbwn, a'r ddecodwr camgymeriad.
- Mae hefyd yn cynhyrchu ffeiliau datganiad .d.ts cyflawn yn unfrydol, gan ddefnyddio tuplau enwog TypeScript i gadw pob enw maes, mathau cysonyn mynegai maes, a diffiniadau amrywiadau enum.
- Mae'n echdynnu sylwadau dogfennu o ffynhonnell Rust ac yn eu trosglwyddo'n awtomatig i ffwythiannau, paramedrau, strwythurau, meysydd, ac amrywiadau enum yn y ffeiliau .js a .d.ts a gynhyrchir.

## Ergonomi'r rheng flaen

### Gosodiadau amser-yrweithred

Mae amser-yrweithred y rheng flaen ./_.js yn allforio State, StatusError, a'r croesynnau gosodiadau amgylchedd canlynol:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Gosodwch gyfeiriad gfaen API neu ragflaenydd llwybr
setBase('/api')

// Opsiynol: addasu terfyn y grŵp (rhagosodedig: hyd at 64 eitem a 256 KiB fesul grŵp).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Cofnodwch rhesymeg ymddangosiad CAPTCHA anghyfartal; mae pob ysgogiad yn ei galw'n ar wahân heb eu cyfuno
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Cofnodwch groesyn cod statws cyffredinol; gellir defnyddio'r gwerth dychwelyd i ddidynnu.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Galwadau busnes a chynllunio awtomatig

Mae ffwythiannau rheng flaen a gynhyrchir yn ymddwyn yn union fel ffwythiannau anghyfartal arferol; mae'r amser-yrweithred yn cadw ciw aros fesul llwybr ac yn cefnogi pasio signal a phennodion trwy baramedr olaf opsiynol:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Mae galwadau i'r un llwybr o fewn yr un cylch digwyddiadau yn cael eu cyfuno'n awtomatig i un PUT drwy feicro-dasgau
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Gellir cyrchu meysydd drwy ddadelfennu neu gysonynnau mynegai strwythur, heb unrhyw wrthrychau gwraidd ychwanegol
const [uid, name] = user
console.log(uid, name, user[User.name])

// Mae gwallau busnes cryf-wyriad yn cael eu dehongli'n awtomatig ac yna'u taflu
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Mae yrru adroddiadau o'r gweinydd yn dychwelyd AsyncIterable ac yn cefnogi canslo gweithredol drwy AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Rheolau cynllunio a anfon uniongyrchol:

- Mae galwadau unigol ar yr un llwybr yn cael eu ciwio, ac mae micro-dasg yn cael ei drefnu ar yr eitem gyntaf i glirio'r ciw yn fawr; pan fydd nifer yr eitemau ciw neu faint y bytedau wedi'u codio yn cyrraedd y terfyn, anfonir y grŵp ar unwaith.
- Galwadau ailgeisio sy'n cludo'r pennawd captcha c, llwythi gormodol sy'n fwy na thrwythiant bytedau'r un lith, a galwadau llyfn ochr y gweinydd yn mynd yn awtomatig heibio ciw'r lith ac yn cyflwyno gofynion PUT annibynnol, gan atal canslo gan y rheng flaen ar ofyniad llyfn rhag torri galwadau byr yn yr un lith yn anfwriadol.

## Cwc Tystiolaethau Ddeinamig

Ar gyfer senarios TLS a QUIC aml-domen, mae'n darparu contract llwytho tystiolaethau a chwc di-loc craidd unigol:

- Addasiad storio datgysylltiedig: nid yw hio_cert_trait::CertLoader yn gofyn am derfyn Send, felly gall y haen sylfaenol dal pwll cysylltiadau lleol i ddannedd yn uniongyrchol; mae llwytho yn derbyn SNI opsiynol (yn dychwelyd CertScope::Default pan fo SNI ar goll) ac yn cefnogi ystodion Union a Thagell.
- Uno a gwareddu ar y cyd: rhannir hio_cert::CertStore trwy Rc ar gyfer pob craidd; unir llwythi oer ar y cyd ar gyfer yr un domen i un cain uwchlaw gyda rheolaeth amseroedd; mae'n cefnogi polisïau gwareddu S3-FIFO a LRU, cwcio negyddol ar gyfer canlyniadau gwag a gwallau, a glanhau cefndiraidd cyfnodol.
- Dileu diogel o ran dyddiad dod i ben: pan ddarganfnir tystiolaeth wedi'i dyddio, caiff ExpiredCert sy'n cynnwys olrhyn SHA-256 y tystiolaeth ddeilen ei basio i CertLoader::remove, gan atal dileu tystiolaeth a gyhoeddwyd yn ddiweddar yn ddamweiniol o dan adnewyddu ar y cyd.
- Aildefnyddio traws-protocol: mae'r un CwcStore yn cynhyrchu ac yn cwcio cyfluniadau gweinydd TCP a QUIC trwy resolve_tcp a resolve_quic yn ôl rhestrau ALPN a sefydlwyd, ac yn gweithredu'r rhyngwyneb SniResolve ar gyfer integreiddio uniongyrchol â'r cyd-drefnu TLS.

## Cau yn llyfn ac ailgychwyniadau heb ddim oedi

### Signalau cau a draenio cysylltiadau

Mae'r gweinydd yn monitro signalau rhyfiannu a derfynu trwy hio_signal::ShutdownFlag (Server::with_shutdown_flag neu'r ffasâd Server::with_ctrl_c):

- Ar dderbyn y signal, atal derbyn cysylltiadau newydd ar unwaith, deffro a chau cysylltiadau hirhoedlog aros; ar yr un pryd, anfon fframiau GOAWAY i gysylltiadau HTTP/2 a HTTP/3 gweithredol i hysbysu cleientiaid i ymud.
- Arhoswch i ofynion sydd ar eu hôl a ffrwdiau gweithredol orffen yn naturiol o fewn y ffenestr drain_timeout, yna adennill cysylltiadau sydd weddill yn llyfn a derfynu'r broses ar amseroedd.

### Ailgychwyn Poeth Linux ac Integreiddio systemd

Wrth anelu at bensaernïaeth cylch digwyddiadau annibynnol pob craidd ar Linux, mae hio_restart a hio_quic_dcid yn gweithio gyda'i gilydd i gyflawni ailgychwyn poeth heb golli paich:

- Rhannu traffig ar lefel y kernel a threigliad TCP: mae pob craidd gweithiwr yn gwrando ar y porth drwy SO_REUSEPORT; ar Linux, mae KernelRouter yn creu map rhannol ac yn ychwanegu BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Pan fo'r enghraifft newydd yn barod, troewir y cynnyrch active_gen i gyfeirio cysylltiadau newydd at y broses newydd, tra bo net.ipv4.tcp_migrate_req yn treiglo cysylltiadau llawysgrif nad ydynt wedi'u derbyn gan accept eto.
- Rwtego QUIC yn seiliedig ar DCID: mae gweinydd QUIC yn codi'r fersiwn hud, y rhif cynnyrch a ID craidd y gweithiwr i fewn dynodydd cysylltiad y nodwr DcidRoute. Yn ystod y ffenestr uwchraddio, mae'r rhaglen eBPF yn cyfeirio pecynnau llawysgrif pen hir at y cynnyrch newydd, a phecynnau data pen byr sy'n cario'r cynnyrch hen yn ôl at y craidd cyfatebol o'r hen broses, sy'n cydweithio drwy gyhoeddi HTTP/3 GOAWAY i arwain treigliad y cleient.
- Llif cydlynu systemd: mae'r uned gwasanaeth yn defnyddio modd Type=notify; mae SdNotify yn adrodd cyflyrau Ready, Reloading, a Stopping i systemd, ac yn trosglwyddo disgrifwr ffeil y map BPF drwy soced parth Unix cyn hysbysu i'r enghraifft hen drelio'r cysylltiadau.
- Pellgwamp ar gyfer peiriant datblygu ac amgylchedd cyfyngedig: ar macOS neu mewn amgylcheddau heb bleisiau CAP_BPF / CAP_NET_ADMIN, mae'r system yn dirywio'n awtomatig i drosglwyddo'r disgrifwr ffeil gwrando drwy soced parth Unix SCM_RIGHTS (handoff_listener) ac yn cwblhau drelio cysylltiadau ar y cyd â GOAWAY.

## Adeiladu'r Gweithfan Hon

Mae'r crates yn dibynnu ar y rhedegyn trwy ofyniad `path` wrth ymyl `version` cofrestrol, felly rhaid i arolwg o [hio](https://atomgit.com/net3/hio) fod wrth ymyl y gweithgolyfyn hwn. Mae `cargo publish` yn tynnu'r llwybr ac yn cadw'r gofyniad fersiwn, felly nid yw'r drefn leol yn newid y rhyddhad.
