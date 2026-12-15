# hio_api

Çarçoveyeke yekgirtî ya HTTP (HTTP/1.1, HTTP/2, HTTP/3), depokirina dînamîk a bawernameyan û pêvajoya batch-ê ya herikbar, ku li ser bingeha runtime-a async a hio ya herikbar bi her têlê û [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) codec-a binary ya stûnî hatiye avakirin.

Hemû daxwazên RPC bi awayekî yekgirtî PUT bikar tînin; têketin, derketin û xeletiyên karsaziyê hemû bi icode tên kodkirin. Daxwazek tenê piştgirî dide bangkirinên hevdem ên multiplexkirî û push-a herikbar a aliyê serverê; herwiha enum-a zêdekirî û module-a bangkirinê ya aliyê browserê bi awayekî xweber, tenê li ser bingeha konvansiyonê û bi skanîna bê-macro tên çêkirin.

## Armancên Sêwiranê

- Servera yekgirtî ya pir-protokolî: HTTP/1.1 bi awayekî default tê peyda kirin, lê TLS, HTTP/2 (QUIC-a bi tevahî navxweyî) û HTTP/3 li gorî daxwazê bi taybetmendiyan tên çalak kirin û abstraksiyoneke yekgirtî ya rêçêkirin û bersiva herikbar pêşkêş dikin.
- Avahiya bê-qefl a herikbar bi her têlê: Modela hio ya loop-a bûyerê ya taybet bi her core-ê mîras digire; rêyên germ tu qeflên di navbera core-an de, operasyonên atomî an jî boxing-a dispatch-a dînamîk nahewînin, û zincîra middleware-ê di dema compile-ê de monomorphize dibe.
- Pêvajoya batch-ê ya komkirî û herikbariya multiplexkirî: Piştgirî dide montajkirina middleware-ên serbixwe li ser rêyan. Bangkirinên hevdem ên heman rêyê di PUT-ekê de tên komkirin; server wan bi awayekî hevdem pêk tîne û li gorî rêza temamkirinê bi herikbariya bi frame-an veqetandî vedigere, herwiha push-a domdar a aliyê serverê ji bo bangkirineke tenê jî piştgirî dike.
- Mekanîzma astengiya serê nivîsandinê: Generatora kodê di dema compile-ê de îmzayên interface-ê ji bo SetCookie an SetHeader skan dike û RpcHandler::writes_head çêdike. Server heta ku hemû bangkirinên serê nivîsandinê temam bibin, şandina header-ên bersivê paşde dixe; paşê header-an yek dike û derxistina herikbar ji nû ve dest pê dike.
- Depoya dînamîk a bawernameyan a bê-qefl û yek-core-î: Li gorî SNI-ê li daxwazê bar dike û daxwazên hevdem yek dike; piştgirî dide parvekirina wildcard û callback-ên expiry-ê. Heman instance-a depoyê li gorî ALPN-ê bi rêzê konfîgurasyonên serverê yên TCP û QUIC derdixe.
- Çêkirina kodê ya tenê li ser konvansiyonê û bê-macro: Bi parsing-a syntax-a Rustê rêya konvansiyonê û fonksiyonên async ên giştî skan dike, bi awayekî zêdekirî enumeration-a fonksiyonan bi ID-ên ku qet nayên dubarekirin û dispatcher-ek diparêze; herwiha module-ên JS ên tree-shakable û deklarasyonên tam ên type-ê yên li gorî [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) li gorî daxwazê çêdike.
- Batchkirina xweber a bêkêmasî û dubarekirina CAPTCHA: Rûyê gerokê di dema xebitandinê de mîkrokarên li gorî her rêçê bi awayekî xweber kom dike; bangên herikandinê yên aliyê serverê bi serbixwe tên şandin û piştgirî didin betalkirinê. Dema ku koda rewşa CAPTCHA tê çalak kirin, pencereyên pop-up nayên yekxistin—her bang bi awayekî takekesî bi krediyên ku bi sernavên daxwazê tên vegerandin, ji nû ve tê ceribandin.
- Destpêkirina ji nû ve bêqutbûn û girtina bi rêkûpêk: nîşana ShutdownFlag ji bo derxistina hêdî yek digire û li ser Linuxê, bi hevkariya systemd, rêça destpêkirina germ a bêwindabûna pakêtan peyda dike; ev pêvajoyê koçkirina TCP û rêçkirina QUIC a asta kernelê li ser bingeha kodkirina DCID dihewîne.

## Rêzkirina Modulan

Ev cihê kar tenê komeleke RPC ya asta jorîn dihewîne:

- core (hio_api_core): Navoka pêvajokirina batchê ya herikandinê ya li ser icode, ku çarçovekirina eşkere ya bersivan, kodên rewşa State, konteksta daxwazê ya Ctx û gihîştina taybetmendiyan, depokirina ekstraktorê ji bo her batchê, astengiya nivîsandina sernavê ya RpcHandler::writes_head û StreamTx diyar dike.
- cookie (hio_api_cookie): Nivîsara navîn a Cookie-ya amûrê û ekstraktora DeviceId; yek Cookie-ya i naskerê bi dirêjahiya sabît û roja derxistinê dihewîne.
- captcha (hio_api_captcha): Ekstraktora krediyên dubarekirina Captcha, ku base64url-a bêpadkirî di sernavê c de vedikole.
- gen (hio_api_gen / hio-api-gen): Amûreke CLI ya skanîkirina syntaxa Rust û hilberandina kodê ye ku argumanan bi clap_args analîz dike û enum-a Func-a bi awayekî hêdî stabîl, dispacherê aliyê serverê, modûlên codec ên rûyê pêşîn û daxuyaniyên cureyan hilberîne.
- js: Rûyê xebitandinê yê aliyê gerokê, _.js, ku safekî batchê yê xweber-yekxistî li ser mîkrokaran, analîzkirina çarçoveyên herikandinê, dubarekirina serbixwe ya captcha û hookên koda rewşê peyda dike.

## Rehetiya Backendê

### Pênasekirina Rûyê Tenê Bi Konvensiyon, Bêyî Makroyan

Li gorî konvensiyonên peldankê yên [hpc](https://github.com/i18n-site/hpc), binmodûlên giştî yên di bin kokê de tên skankirin û bi komên rêçan re têkildar in; fonksiyonên async ên giştî di binmodûlekê de rasterast wekî rûyên navberê tên eşkerekirin, bêyî ku li ser fonksiyonên bazirganî anotasyonên makroyên proseduralî hewce bin.

Bo nimûne, têkiliya peldankan wiha ye:

- pub mod pub_api di api/mod.rs de wekî modûla rêçkirinê ya gen::pub_api tê eşkerekirin
- pub async fn signin di api/auth.rs de wekî rûyek navberê di bin wê komê de tê eşkerekirin.

Parametre di dema analîzkirina syntaxê de bi awayekî xweber li gorî cureyê tên dabeşkirin:

- Prîmîvên çarçoveyê û handle-ên wekî &Ctx, SetCookie, SetHeader û StreamTx di lîsteya parametreyên rûyê pêşîn de nayên hesibandin.
- Ekstraktor bi awayekî yekreng bi rêya Ext tên ragihandin, wekî Ext(user): Ext<AuthUser>; cureyên karsaziyê rêyên temam bi kar tînin, wekî Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, ku bi awayekî xweber ji aliyê konteksta aliyê serverê ve tên derxistin.
- Hemû parametreyên mayî li gorî rêza ragihandinê tên nexşandin bo argumanên bangkirina rûbera pêş-berê, û hemû payload wekî icode tê veguhestin.

Mînaka fonksiyona karsaziyê:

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

// Bangkirina yekane: dema ku cureyekî xeletiyê yê taybet ne pêwîst e, parametreya generîk a duyemîn derxe.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Ekstraktorên taybet û xeletiyên karsaziyê yên bi awayekî xurt hatine curekirin.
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

// Rûyê nivîsandina serê: dema ku di îmzeyê de SetCookie an SetHeader hebe, di writes_head-a hilberandî de wekî rast tê nîşankirin.
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Koda rewşa CAPTCHA-yê bi payloadekî challenge-yê yê opsional vedigere.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Xeletiyên karsaziyê bi awayekî xweber bi rêya ? tên veguherandin bo çarçoveyên xeletiyê yên bi awayekî xurt hatine curekirin.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Şandina herikbar a aliyê serverê: bi rêya StreamTx bi berdewamî entryan belav bike.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Dema ku client têk diçe, send xeletiyekê vedigere; yekser derkeve û task-a jorîn berdin.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktor û Xezînkirina Di Nav Batchê de

Bangkirinên hevdem di heman batchê de konteksta daxwazê Ctx parve dikin. Piştî ku ekstraktorekî taybet Extract pêk tîne, ew bi TypeId di konteksta herikbar a têlê de di nav wê batchê de tê xezînkirin; ev yek rê li ber bangkirinên binê yên hevdem digire ku rewşa loginê an database-yê bi awayekî zêde dubare bipirsin.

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
      // Sub-callê heyî rasterast bi koda statûyê ya çarçoveyê betalkirî bike.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Astengiya Write-Header û Çalakiya Hevdem

Headersên bersiva HTTP divê berî destpêka yekem a laşê bersivê bên şandin; ger neyên şandin, server êdî nikare Set-Cookie derxîne.

Generatora kodê li gorî îmzayên fonksiyonên karê xebatê RpcHandler::writes_head(&self, func_id: u32) -> bool çêdike; server li gorî ku batch callên write-head dihewîne yan na, moda derxistineyê diguherîne:

- Ji bo batcheke asayî ya bê interfeysên write-head, middlewareya herî derve headersên bersiva HTTP yekser piştî nivîsandina wan diflûşdike; sub-invocation bi awayekî hevdem têne çalakirin û framean li gorî rêza temamkirinê vedigere.
- Gava ku batch interfeysên write-head dihewîne, hemû sub-invocation hîn jî bi awayekî hevdem destpêkirin, lê flûşkirdina headersên bersiva HTTP heta ku her calla write-head temam bibe tê paşxistin; frameên ji callên asayî yên bêrtamam di buffera bîrê de tên komkirin. Gava ku calla dawî ya write-head temam dibe an jî zû derdikeve, headersên bersivê tên yekxistin û yekser tên şandin, buffer tê valakirin, û derxistina streamingê ya rasterast ji nû ve dest pê dike.

### Rêveberî, Middleware û Destpêkirin

Routing komkirina generic a bingeha zincîrê bi kar tîne û hevgirtina rêyên HTTP yên sade û rêyên batch-processing ên komkirî piştgirî dike; hemû rê û middleware di dema compileê de monomorphize dibin û tu xerckirina dynamic dispatch tune ye. Layer ji hundir ber bi derve ve li gorî rêja qeydkirinê tên pêçandin; layerên ku paşê tên qeydkirin li aliyê derve ne û pêşî daxwazan werdigirin.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Koma giştî: middlewareya Cookie ya naskerê cîhazê biqarîne
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Koma Auth: bi awayekî ne-pêwîst middlewareya serbixwe berî yekxistinê bi rêya sereke ve girê bide
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Rêya HTTP ya asayî.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middlewareya hevpar a derve.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Cookieyên cîhazê yên çavkaniya-derveyî hewceyî kredî ne ku bi awayekî eşkere bên çalakkirin
        .with_credential(true)
        // Sernavê dubarekirina captcha-yê hewce dike ku bi awayekî eşkere li lîsteya destûrdayî bên kirin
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

Servera bingehîn a hio_srv::Server xalên vegerdanê yên ku ajokar bi awayekî eşkere destnîşan dikin peyda dike: Server::on(core, addr) û Server::with_listener(listener); dema taybetmendiya h3 çalak be, with_alt_svc û serve_h3(app, h3_cfg) dihêlin ku HTTP/1.1, HTTP/2 û HTTP/3 bi heman demê li ser heman portê bên xizmetkirin, bi parvekirina heman rêçdan, middleware û alaya rawestandinê.

### Middleware û Amûrên Daxwazê

Ji [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) û [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) hatine sadekirin û veguherandina middleware û extractorên herikîna-xêzikî. Cookieyên Cîhazê ji aliyê `hio_api_cookie` ve tên peydakirin, middlewareyên HTTP yên bi armancên giştî ji aliyê `hio_srv_mw` ve, û krediyên captcha-yê ji aliyê `hio_api_captcha` ve:

- CookieI: cookieyek tenê bi navê i bikar tîne ku nirxa wê naskerê cîhazê yê deh-û-şeş-byte û dîroka derxistinê ya çar-herfî ya sabît dihewîne; dema ku winda an şikandî be, byteyên rasthatî tên çêkirin û bi awayê base64url-encoded tên şandin, bi taybetmendiyên HttpOnly, Secure, Path=/, Partitioned û dema derbasbûna herî zêde çar-sed rojan.
- Nûvekirina xweber: dema ku dîroka derxistinê ji navbera nûvekirinê ya standard ya nêzîkî 12 rojan derbas bibe an di pêşerojê de be, heman i bi dîroka derxistinê ya nû ve dîsa tê derxistin; ji bo daxwazên di navbera demê de tu sernavê bersivê nayê nivîsandin. Proxîyên sînorî 22 karakterên pêşîn wek mifteya rêçdanê ya sabît bikar tînin.
- Siyaseta domainê: bi xweberî CookieDomain::AUTO_TLD e, ku labela paşîn a suffixa giştî ji Host-a daxwazê derdixe (bi with_tld_level dikare were guhertin); CookieDomain::fixed ji bo domainekî sabît û destnîşankirî û CookieDomain::HOST_ONLY ji bo sînordarkirina Host-a heyî jî tên piştgirîkirin.
- RealIp: sernavên proxy-yê bi xweberî nayên bawerkirin; piştî ku .trusted() tê gazîkirin, navnîşana rastîn a xerîdar bi rêza pêşîniyê ya CF-Connecting-IP, X-Real-IP, X-Forwarded-For tê diyarkirin, û dema ku tu sern
- CaptchaToken: kredensiyala captcha ya base64url ji sernavê dubarekirinê c dixwîne û wê ji bo piştrastkirina APIyê di nav kontekstê de dixe.
- Cors: CorsOrigin::Any, CorsOrigin::Echo û CorsOrigin::Fixed piştgirî dike; daxwazên pêş-çêkirina OPTIONS bi awayekî xweber asteng dike û 204 vedigere; bi awayê bingehîn tenê content-type tê destûrdayîn, û sernavê captcha bi allow_header(hio_api_captcha::CAPTCHA_HEADER) tê zêdekirin.
- BodyLimit: di qonaxa middleware de sînorê dirêjahiya byte-yên laşê daxwazê derbas dike û dema ku tê derbaskirin 413 Payload Too Large vedigere.
- TraceLog: dema ku hedefa loga Info ya têkildar çalak be, rêbaz, rê, koda rewşê, navnîşana hevpeyman û dema mîkrosekondî ya her daxwazê tomar dike.

## Protokola Wire û Kodên Rewşê

### Çarçovekirina Daxwaz û Bersivê

Rêbaza daxwazê bi awayekî sabît PUT e; laş CallLi-ya yekane ya bi icode kodkirî ye:

- id_li: lîsteya hejmarên rêzika bangê; hejmarên rêzikê di heman batchê de yekta ne.
- func_li: Lîsteya ordinalên enum-a fonksiyonan
- arg_li: Lîsteya payloadên byte-yên bi icode kodkirî ji bo argumanên têkildar

Bersiv HTTP 200 vedigere, bi çarçovekirina eşkere ya li ser bingeha dirêjahiyê di nav Transfer-Encoding: chunked a HTTP/1.1 an jî herikîna DATA ya HTTP/2 û HTTP/3 de; şîfrekirin ji sînorên parçebûna qata veguhastinê serbixwe ye:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Di heman batchê de, call_id-yên cuda li gorî rêza rastîn a temamkirinê tên nivîsandin; xaleke herikandina aliyê serverê ji bo heman call_id-ê çend çarçoveyên StreamItem li pey hev derdixe, paşê jî çarçoveyeke StreamEnd an çarçoveyeke xeletiyê tê şandin. Dema ku call_id 0 be, ev nîşana xeletiya çarçovekirinê ya asta batchê ye, wekî têkçûna şîfrekirinê, zêdebûna hejmarê an derbasbûna sînorê mezinahiyê.

### Pênaseyên Kodên Rewşê

Nûnertiya bingehîn ji bo rewşa her bangê u8 bi kar tîne; çarçove semantîkên jêrîn veqetandiye:

- Ok: Banga Unary serkeftî bû; payload byte-yên icode yên nirxa vegerê ye
- StreamItem: Yek parçeya daneyên herikandî; payload byte-yên icode yên cureya parçeyê ye
- StreamEnd: Herikandin bi awayekî asayî temam bû; payload vala ye
- Err: Xeletiya asta karsaziyê hat vegerandin; payload byte-yên icode yên cureya xeletiya endpointê ye
- Captcha: Piştrastkirina mirovî pêwîst e; payload daneyên opsiyonel ên testê captcha-yê ye
- NeedSignin: Ne ketiye navperdeyê an jî session derbas bûye
- NoPermission: Destûr têr nake
- RateLimit: Sînorê rêjeyê çalak bû
- MissFunc: Ordinala fonksiyonê nehat dîtin an jî ji kar hatiye derxistin
- ArgsInvalid: têkçûna şîfrekirina laşê daxwazê, argumanên têketinê an sernavê daxwaza captcha-yê.
- BatchLimit: Hejmara bangan an mezinahiya payloadê di her batchê de ji sînorê derbas bûye
- Internal: Xeletiya navxweyî ya neçaverêkirî ya serverê
- MiddlewareErr: Middleware red kir an jî di pêkanînê de têk çû

### Mekanîzmaya Dîsa-Hevkarîya Captcha

Dema ku çend bin-daxwazên hevdem bi hev re Captcha çalak dikin, pêşveçûnê daxwazên captcha yek nakin; li şûna wê, ji bo her call_id fonksiyona captcha ya asînkron a ku bikarhêner qeyd kiriye bi serbixwe bang dike, paşê daxwazeke PUT ya yekane bi krediyala base64url di sernavê daxwaza HTTP ya `c` de rasterast ji bo serverê dişîne.

## Hilberîna Kodê û Pêşveçûna Pêşeng

### Skanîkirin û Argumanên CLI

Amaca CLI argumanan bi clap_args analîz dike û modul û fonksiyonên giştî di binê peldanka çavkaniyê ya diyarkirî de skan dike:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argumana pozîsyonî: rêya peldanka çavkaniyê ya API-ya Rust (ku mod.rs an lib.rs dihewîne).
- --rs: Peldanka derketinê ji bo enumên hilberandî, girêdanên rê û dispacherê
- --js: Peldanka derketinê ji bo codecên pêşveçûnê, fonksiyonên endpoint û daxuyaniyên cureyê
- --runtime: Rêya importê ji bo runtime-a pêşveçûnê di kodê hilberandî de; bi xweberî ./_.js e
- --icode-pkg: navê pakêta importê ji bo runtime-a bingehîn a icode di kodê hilberandî de; bi xweberî @i18n.site/icode e.
- --bigint-type: aliasa cureyekî diyarkirî bi codec-a BigInt (u64n an i64n) ve girêdide; nirxên bi koma veqetandî an flagên dubarekirî piştgirî dike.

### Hilberîna Enumên Pêşeng û Stabil û Struktûrên Argumanan

Her skanîkirinê pêşî pelên hilberandî yên heyî dixwîne û hejmarandinê li gorî navê tevahî yê fonksiyonê rêk dixe; fonksiyonên nû hejmareke peywendîdar digirin, fonksiyonên jêbirî hejmarê xwe wekî şîîşanekê dihêlin ku qet ji nû ve nayê bikaranîn, û fonksiyoneke vegerandî ya bi heman navê hîn jî hejmarê xwe yê orîjînal bi kar tîne; ev yek li seranserê guhertoyan di dema weşanên testî û vegerandina germ de lihevhatina protokolan diparêze:

```rust
// NEDESTEKIRIN , JI ALIYÊ hio_api_gen VE HILBERANDI

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Ji bo argumanên fonksiyonên bazirganî (ji bilî parametreyên çarçoveyê), rêzikên jêrîn bi xweberî tên sepandin:

- Sifir argumanên bazirganî: rasterast payloadeke vala bişîne; tu struktûr nayê hilberandin.
- Argumaneke bazirganî ya yekane ku jixwe struktûreke taybet e: ew struktûr rasterast ji nû ve bi kar bîne.
- Parametreyên têketinê yên yekane yên skalar, konteyner an enum, herwiha fonksiyonên bi çend parametreyan, bi xweberî struktûreke veşartî ya têketinê di pêleke hilberandî de çêdikin da ku anotasyonên paşîn ên metadata-ya icode hilgirin; ev yek di paşê de zêdekirina parametreyên vebijarkî li dawiya wê bêyî şikandina lihevhatina bi xerîdarên kevn re hêsan dike.
- Heke fonksiyoneke bazirganî argumanan wekî &str an &[u8] qebûl bike, struktureke argumanan a hilberandî bi awayekî xweber parametreyên demjîrê digire û ji buffera daxwazê bi dekodkirina bê-kopîkirinê deyn digire; parametreyên Option ên li pey hev ên dawî bi awayekî xweber bi nîşaneyên nirxên standard ên icode tên nîşankirin.

### Şopandin û Piştrastkirina Gihîştbariya Tîpan

Skanner ji cureyên navrûyê yên bingehîn ên ku ji aliyê her rêçê ve tên pêşkêşkirin dest pê dike û ber bi jêr ve bi rêya argumanan, nirxên vegerandinê, hêmanên StreamTx û xeletiyên bazirganî şopê dike da ku strukturen taybet, enum û navên alternatîf ên tîpan ku di navbera modul û workspace de tên referanskirin bişopîne:

- Tenê cureyên ku bi rastî ji navrûyê ve digihîjin tên hilberandin; avahiyên daneyên navxweyî yên taybet ji frontendê re nayên eşkerekirin.
- Strukturen generic li gorî argumanên cureyê navrûyê tên monomorfîzekirin; navên alternatîf ên tîpan bi awayekî zelal tên çareserkirin.
- Attributeyên derbasbûnê û nirxa standard a const di asta qadan de tên hevdemkirin; heke nirxa standard têgeheke aloz dihewîne ku nikare li aliyê statîk were nirxandin, di dema skankirinê de xeletî tê ragihandin.
- Ji bo cureyên hejmarî yên ku tamahiya 64-bitê ya tijî dixwazin, --bigint-type navê alternatîfê yê diyarkirî bi codec-a BigInt re girêdide da ku ji windabûna tamahiyê ji ber hejmarên ducar-tamaha floats yên browserê were dûrketin.
- Heke cureyeke taybet a gihîştî derive-a icode Encode an Decode tune be, qonaxa skankirinê bi rêya pelê ya rast xeletiyê ragihîne.

### Avahiya Artifakta JS û Derbasbûna Şîroveyan

Bi şêwaza kompîlasyona statîk a [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), hilberandina kodê ya frontendê bi Rusta safî tê pêkanîn û tu girêdayîbûna bi runtime-a hostê Node an Bun re tune ye:

- Strukturen û tuplean temsîla xwe ya kompakt a rêzefîlên cihî diparêzin; di dema kompîlasyonê de, kombînatorên xwemalî yên ku carcaran tên bikaranîn tên derxistin û di _e.js û _d.js de tên parvekirin; cureyên xwedî îmzeya heman-wayrê bi awayekî xweber ji bo bikaranîna nû tên re-exportkirin, ku rê dide bundlerê ku li gorî daxwazê tree-shakingê bike.
- Objekteke sabîteke indeksa qadan bi her strukturekê re bi awayekî hevdem tê hilberandin; ev hem ji bo destrukturekirina rêzefîlê hem jî ji bo gihîştina qadan bi navê wan, bi rêya sabîteyên indeksê, piştgirî dike û tu barê zêde yê pêçandina objektê tune ye.
- Enumên bê-payload objekteyên sabîteyên hejmarî yên navdar hilberînin; enumên xwedî-payload yekîtiyên tuple yên cuda-kirî hilberînin; enum û strukturen xeletiyên bazirganî bi awayekî xweber bi dekodera xeletiyê ya callê têkildar tên girêdan.
- Her pelê navrûyê primitiveyên bingehîn ên bangkirinê ji ./_.js import dike û bi awayekî xweber ID-ya fonksiyonê, encoder-a inputê, decoder-a outputê û decoder-a xeletiyê girêdide.
- Ew her wiha bi awayekî hevdem dosyeyên ragihandina .d.ts yên temam diafirîne, bi bikaranîna tuple-ên navdar ên TypeScript da ku hemû navên qadan, cureyên sabît ên indeksa-qadan û pênaseyên guhertoyên enumê biparêze.
- Şîroveyên belgeyê ji çavkaniya Rust derdixe û bi awayekî xweber wan digihîne fonksiyon, parametre, struktur, qad û guhertoyên enumê di dosyeyên .js û .d.ts yên çêkirî de.

## Ergonomiya beşa pêşîn

### Rêveberiya dema xebatê

Rûmeta dema xebatê ya beşa pêşîn ./_.js State, StatusError û hook-ên rêveberiya hawîrdorê yên jêrîn derdixe:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Navnîşana bingehîn a API-yê an pêşgira rêyê saz bike
setBase('/api')

// Vekirî: sînorê batchê sererast bike (bixweber: heta 64 hêman û 256 KiB ji bo her batchê).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Mantiqa pop-up-a CAPTCHA ya asînkron tomar bike; her tetîkandin wê bi awayekî cuda bang dike bêyî yekbûnê
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Hook-a giştî ya kodê-rewşê tomar bike; nirxa vegerê dikare ji bo betalkirina aboniyê were bikaranîn.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Bangên bazirganî û batchkirina xweber

Fonksiyonên beşa pêşîn ên çêkirî bi awayekî wekhev bi fonksiyonên asînkron ên asayî re dixebitin; dema xebatê ji bo her rêyê kûveyeke çavdêrî diparêze û piştgirî dide derbaskirina signal û headeran bi rêya parametreke vekirî ya dawî:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Bangên heman rêyê di heman loop-a bûyerê de bi awayekî xweber bi rêya microtask-an tên yekbûn û tên şandin wekî yek PUT
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Qad bi rêya destrukturekirinê an jî sabîtên indeksa-strukturê tên gihîştin, bêyî objeyên pêçayî yên zêde
const [uid, name] = user
console.log(uid, name, user[User.name])

// Çewtiyên bazirganî yên bi cureyên xurt bi awayekî xweber tên şîfrehêlankirin û paşê tên avêtin
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Şîfreya ne rast e')
  }
}

// Streaming-a aliyê serverê vegerê AsyncIterable vedigire û bi rêya AbortSignal piştgirî dide betalkirina çalak
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Rêzikên batchkirinê û şandina rasterast:

- Bangên unary yên heman rêyê tên kûvekirin, û ji bo hêmana yekem microtaskek tê plansazkirin da
- Rehîlên dubarekirinê yên ku sernavê captcha-ya c hilgirin, barên zêde yên ku ji sînorê byte-yên batch-a yekane derbas dibin, û rehîlên herikî yên aliyê serverê, bi awayekî xweber ji kuyê batchê derbas dibin û daxwazên PUT-ê yên serbixwe dişînin; ev yek pêşî li wê digire ku betalkirina daxwazeke herikî ji aliyê frontendê ve, bi xeletî rehîlên kurt di heman batchê de berî demê biqede.

## Depoya Sertîfîkayên Dînamîk

Ji bo senaryoyên pir-domainî yên TLS û QUIC, peymanek barjkirina sertîfîkayan û depoyeke bêqefl a yek-koor pêşkêş dike:

- Adaptasyona depokirinê ya veqetandî: hio_cert_trait::CertLoader hewcedarî sînorkirina Send nîne, ji ber vê yekê qata binîn dikare rasterast komeke girêdanên thread-local hilgire; load SNI-yeke vebijarkî qebûl dike (dema SNI tune be CertScope::Default vedigerîne) û herikên Exact û Wildcard piştgirî dike.
- Yekxistina hevpar û derxistina kevn: hio_cert::CertStore bi rêya Rc-yeke her-koor tê parvekirin; barjkirinên sar ên hevpar ji bo heman domainê di yek kişandina jorîn de tên yekxistin, bi kontrola dema bendê; polîtîkayên derxistinê yên S3-FIFO û LRU, depokirina neyînî ji bo encamên vala û xeletiyan, û paqijkirina paşxanî ya bi demkî piştgirî dike.
- Rakirina ewle li hember derbasbûna demê: dema sertîfîkayeke derbasbûyî tê dîtin, ExpiredCert-ek ku fingerprinta SHA-256 ya sertîfîkaya pelê dihewîne, tê şandin bo CertLoader::remove; ev yek pêşî li jêbirina xeletî ya sertîfîkayeke nû derketî di dema nûkirina hevpar de digire.
- Ji nû ve bikaranîna di navbera protokolên cuda de: heman CertStore bi rêya resolve_tcp û resolve_quic, li gorî lîsteyên ALPN ên veqetandî, konfigurasyonên serverê yên TCP û QUIC çêdike û depokirî dike; herwiha SniResolve interface ji bo entegrekirina rasterast bi TLS handshake re pêk tîne.

## Girtina nerm û destpêkirinên nû bê navber

### Nîşanên girtinê û valakirina girêdanan

Server bi rêya hio_signal::ShutdownFlag (Server::with_shutdown_flag an jî rûyê Server::with_ctrl_c) nîşanên interrupt û termination dişopîne:

- Piştî wergirtina nîşanê, yekser qebûlkirina girêdanên nû rawestîne, girêdanên bêkar ên dirêj-dem hişyar bike û wan bigire; di heman demê de çarçoveyên GOAWAY ji bo girêdanên çalak ên HTTP/2 û HTTP/3 bişîne da ku xerîdar agahdar bikin ku derbas bibin.
- Li bendê bimîne ku daxwazên di rê de û herikên çalak di nav pencera drain_timeout de bi awayekî xwezayî biqedin; paşê girêdanên mayî bi nermî vegerîne û di dema derbasbûna demê de pêvajoyê biqedîne.

### Nûkirina Germ a Linuxê û Entegrekirina systemd

Bi armanca avahiya her-koor a serbixw a event-loop-ê ya Linuxê, hio_restart û hio_quic_dcid bi hev re dixebitin da ku nûkirina germ bêyî windabûna pakêtan pêk bînin:

- Parçekirina trafîkê û koçkirina TCP li asta kernelê: her coreyê kar li ser portê bi rêya SO_REUSEPORT guhdarî dike; li ser Linuxê, KernelRouter nexşeyeke hevpar diafirîne û BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) pê ve girêdide. Gava instanceya nû amade bû, nifşa active_gen tê guhertin da ku girêdanên nû ber bi pêvajoya nû ve birin, lê net.ipv4.tcp_migrate_req girêdanên handshake yên ku hîn ji aliyê accept ve nehatine standin koç dike.
- Rêçapkirina QUIC li ser bingeha DCID: servera QUIC guhertoya magic, hejmara nifşê û nasnameya coreyê kar di naskerê girêdana armançê DcidRoute de kod dike. Di pencereya bilindkirinê de, bernameya eBPF pakêtên handshake yên serê dirêj ber bi nifşa nû ve rê dike û pakêtên daneyê yên serê kurt ku nifşa kevn dihewînin vedigerrîne coreyê têkildar ê pêvajoya kevn, ku bi derxistina HTTP/3 GOAWAY hevkariyê dike da ku koçkirina xerîdar rêberî bike.
- Rêjeya hevahengkirina systemd: yekeya xizmetê moda Type=notify bi kar tîne; SdNotify rewşên Ready, Reloading û Stopping ji systemd re ragihîne, û berî ku instanceya kevn agahdar bike da ku drenajê bike, descriptora pelê nexşeya BPF bi rêya soketa domena Unix radest dike.
- Guhertona rezervê ji bo makîneya pêşxistinê û hawîrdorên sînordar: li ser macOSê an di hawîrdorên ku destûrên CAP_BPF / CAP_NET_ADMIN tune, pergal bi awayekî xweber bi radestkirina descriptora guhdarîkirinê bi rêya soketa domena Unix SCM_RIGHTS (handoff_listener) vedigere û drenajkirina girêdanên bi hevkariya GOAWAY temam dike.

## Avakirina Vê Qeraxê

Crates bi rêya pêdiviya `path` li kêleka `version`-a registry bi runtimeê ve girêdayî ne, ji ber vê yekê divê checkouteke [hio](https://atomgit.com/net3/hio) li kêleka vê repozitoryyê hebe. `cargo publish` `path` radike û pêdiviya guhertoyê diparêze, ji ber vê yekê avahiya herêmî guhertoya belavkirî naguherîne.
