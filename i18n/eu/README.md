# hio_api

HTTP (HTTP/1.1, HTTP/2, HTTP/3) protokoloen, egiaztagiri dinamikoen cachearazpenaren eta fluxu bidezko lanketa-multzoen marko bateratu bat, hio erresuma-eremuaren arnasa-bidezko exekuzio asinkronoan eta [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kodekatzaile binario zutabetan oinarritua.

RPC eskaera guztiek PUT erabiltzen dute uniformeki; sarrerak, irteerak eta negozio-erroreak icode bidez kodetu egiten dira. Eskaera bakar batek deialdi anizkoiztutakoak aldi berean eta zerbitzariaren aldeko fluxu-bultzadak onartzen ditu, eta enumerazio inkrementala eta arakatzailearen aldeko deialdi-modulu bat automatikoki sortzen dira, konbentzio puruetan oinarritutako, makrorik gabeko eskaneatze bidez.

## Diseinu-helburuak

- Protokolo anitzeko zerbitzari bateratua: HTTP/1.1 lehenetsita eskaintzen da; TLS, HTTP/2 (QUIC guztiz etxekoa) eta HTTP/3, berriz, beharrezkoa denean aktibatzen dira ezaugarri bidez, bideratze eta fluxu-erantzunen abstrakzio koherentea eskainiz.
- Arnasa-bidezko, blokeorik gabeko arkitektura: hio-ren nukleo bakoitzeko gertaera-begizta esklusiboaren eredua heredatzen du; bide beroek ez dute nukleo arteko blokeorik, eragiketa atomikorik edo deialdi-dinamikoetarako enkaxatzerik sartzen, eta bitartekarien katea konpilazioan monomorfizatzen da.
- Lanketa multzokatu bat eta fluxu anizkoiztua: bideetan bitartekari independenteak muntatzeko aukera ematen du. Bide berera egindako deialdi aldi berekoak PUT bakar batean bildu egiten dira; zerbitzariak aldi berean exekutatzen ditu eta osatze-ordenan itzultzen ditu, markatzaile-bidez bereizitako fluxu bidez, eta aldi berean deialdi bakar baterako zerbitzariaren aldeko bultzada jarraituak ere onartzen ditu.
- Idazte-buruaren hesi-mekanismoa: kode-sortzaileak interfazeen sinadurak eskaneatzen ditu konpilazioan SetCookie edo SetHeader bilatuz, eta RpcHandler::writes_head sortzen du. Zerbitzariak erantzunaren kabeserak igortzea atzeratzen du idazte-buruaren deialdi guztiak amaitu arte; ondoren, kabeserak bateratzen ditu eta fluxu bidezko irteera berriro hasten du.
- Nukleo bakar bateko, blokeorik gabeko egiaztagiri-dinamikoen cachea: SNI bidez beharrezkoa denean kargatzen da eta aldi bereko eskaerak bateratzen ditu; maskara-orokorreko partekatzea eta iraungitzearen deialdi-atzerakoak onartzen ditu. Cachearen adiera berak TCP eta QUIC zerbitzariren konfigurazioak sortzen ditu, hurrenez hurren, ALPNaren arabera.
- Konbentzio-puruetan oinarritutako, makrorik gabeko kode-sortzea: Rust-en sintaxiaren analisian oinarrituta, konbentzio-direktorioa eta funtzio asinkrono publikoak eskaneatzen ditu; funtzioen zerrenda bat mantentzen du pixkanaka, berrerabiltzen ez diren IDekin eta deskpachatzaile batekin, eta beharrezkoa denean sortzen ditu zuhaitz-igorpen bidez kendu daitezkeen JS moduluak eta [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) protokoloarekin bat datozen mota-deklarazio osoak.
- Bateratze automatiko jarraitua eta CAPTCHA berriro saiatzea: arakatzailearen runtime-ak mikroeginkizunak automatikoki bateratzen ditu bide bakoitzeko; zerbitzariaren aldeko streaming deiek bereizita bidaltzen dira eta bertan behera uztea onartzen dute. CAPTCHAren egoera-kode bat aktibatzen denean, pop-upak ez dira bateratzen: dei bakoitza banan-banan berriro saiatzen da, eta kredentzialak eskaeraren goiburuetan itzultzen dira.
- Etendurarik gabeko berrabiaraztea eta itxiera leuna: ShutdownFlag seinale bat integratzen du, karga husteko; gainera, pakete-galerarik gabeko berrabiarazte beroa eskaintzen du Linuxen, systemd-rekin koordinatuta, TCP migrazioa eta DCID kodetzean oinarritutako kernel-mailako QUIC bideratzea barne.

## Moduluen antolamendua

Lan-eremu honek goi-mailako RPC sorta baino ez du:

- core (hio_api_core): icodean oinarritutako streaming bidezko prozesamendu multzoketako nukleoa; erantzunen markatze esplizitua, State egoera-kodeak, Ctx eskaera-testuingurua eta propietateetarako sarbidea, multzo bakoitzeko ateratzailearen cachetxea, RpcHandler::writes_head idazketa-buruko hesia eta StreamTx definitzen ditu.
- cookie (hio_api_cookie): Gailuaren Cookie middlewarea eta DeviceId ateratzailea; i Cookie bakar batek luzera finkoko identifikatzaile bat eta emate-data daramatza.
- captcha (hio_api_captcha): Captcha berriro saiatzeko kredentzial-ateratzailea; c goiburuan dagoen base64url betegarririk gabea deskodetzen du.
- gen (hio_api_gen / hio-api-gen): Rust sintaxia eskaneatzeko eta kodea sortzeko CLI tresna bat; clap_args bidez argudioak analizatzen ditu, eta inkrementalki egonkorra den Func enum bat, zerbitzariaren aldeko deskpatcher bat, aurrealdeko kodeketa-moduluak eta mota-deklarazioak sortzen ditu.
- js: arakatzailearen aldeko runtime-a, _.js; mikroeginkizunetan oinarritutako auto-bateratze-ilara bat, streaming markoen analisia, captcha berriro saiatze independentea eta egoera-kodeetarako kakoak eskaintzen ditu.

## Atzealdeko ergonomia

### Konbentzio hutsean oinarritutako interfaze-definizioa, makrorik gabe

[hpc](https://github.com/i18n-site/hpc) direktorioaren konbentzioei jarraituz, erroko azpimodulu publikoak eskaneatzen dira, eta bide-taldeei dagozkie; azpimodulu bateko async funtzio publikoak zuzenean interfaze gisa eskaintzen dira, negozio-funtzioei makro-prozeduralen anotaziorik gehitu gabe.

Adibidez, direktorioen mapaketa honako hau da:

- api/mod.rs-ko pub mod pub_api modulua gen::pub_api bideratze-modulu gisa eskaintzen da.
- api/auth.rs-ko pub async fn signin funtzioa talde horren barruko interfaze gisa eskaintzen da.

Parametroak automatikoki sailkatzen dira motaren arabera sintaxia analizatzean:

- Markoaren primitiboak eta manipuladoreak, besteak beste &Ctx, SetCookie, SetHeader eta StreamTx, ez dira aurrealdeko parametro-zerrendan sartzen.
- Ekstraktoreak uniformeki deklaratu egiten dira Ext bidez, adibidez Ext(user): Ext<AuthUser>; negozio-tipuek bide osokoak erabiltzen dituzte, adibidez Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, eta zerbitzariko testuingurak automatikoki ateratzen ditu.
- Gainerako parametro guztiak aurrealdeko deialdiko argumentuetara mapatzen dira deklarazio-ordenan, eta karga osoa icode gisa transmititzen da.

Adibideko negozio-funtzioa:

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

// Deialdi unarioa: ez jarri bigarren parametro generikoa akats mota pertsonalizaturik ez dagoenean.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Ekstraktore pertsonalizatuak eta negozio-akats mota sendoa.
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

// Idatzi-buruaren interfazea: true gisa markatzen da sortutako writes_head-n sinadurak SetCookie edo SetHeader barne hartzen dituenean
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // CAPTCHAren estatus-kode bat itzultzen du, erronkako karga aukeratsuarekin.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Negozio-akatsak automatikoki bihurtzen dira akats-kerale mota sendotara ? bidez.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Zerbitzariko streaming-ekarpena: etengabe igortzen ditu sarrerak StreamTx bidez.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Bezeroa deskonektatzen denean, send-ak akatsa itzultzen du; berehala irten eta askatu goiko mailako zeregina.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktoreak eta lerrokatze barruko txanponketa

Lerrokatze bereko dei konkurrenteek Ctx eskaera-testuingurua partekatzen dute. Ekstraktore pertsonal batek Extract inplementatzen duen unean, TypeId bidez txanponkatzen da lerrokatze horren hileta-lokal testuinguruan, hainbat azpidei konkurrenteek saio-egoera edo datu-basea baliogabe kontsultatzea saiatzeko.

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
      // Zuzenean amaitu uneko azpikontsua, markaren estatus-kode batekin.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Goiburua idazteko hesia eta exekuzio konkurrentea

HTTP erantzuneko goiburuak gorputzaren lehen zatia bidali aurretik bidali behar dira; bestela, zerbitzariak ezin du Set-Cookie mehatxurik gehiago bidali.

Kode-sortzaileak RpcHandler::writes_head(&self, func_id: u32) -> bool funtzioa sortzen du funtzio negozialen sinaduren arabera; zerbitzariak irteeraren modua aldatzen du, multzoak goiburua idazteko deirik baduen ala ez:

- Goiburua idazteko interfazearik gabeko multzo arrunt batean, kanpokoena den middlewareak HTTP erantzuneko goiburuak idatzi bezain laster isurtzen ditu; azpikontsuak aldi berean exekutatzen dira, eta markak amaitzearen arabera itzultzen dituzte.
- Multzoak goiburua idazteko interfazearik baditu, azpikontsu guztiak aldi berean abiarazten dira hala ere, baina HTTP erantzuneko goiburuak isurtzea atzeratzen da goiburua idazteko deialdi guztiak amaitu arte; lehen amaitutako deialdi arrunten markak memoria-buferran metatzen dira. Azken goiburua idazteko deialdia amaitzen denean edo goiz amaitzen denean, erantzuneko goiburuak bateratu eta berehala bidaltzen dira, buferra husten da, eta zuzeneko streaming-irteera berriro hasten da.

### Bideratzea, middlewarea eta abiaraztea

Bideratzeak katean oinarritutako muntaketa orokorra erabiltzen du, HTTP bide arruntak eta multzoka prozesatzeko bide multzotuen arteko biziraupena ahalbidetuz; bide eta middleware guztiak konpilazioan monomorfizatzen dira, dinamikoaren bidezko bidalketaren gainkosturik gabe. Geruza barrutik kanpora bildutzen dira erregistroaren arabera; azken erregistratutako geruzak kanpoaldean daude, eta eskaerak lehenik jasotzen dituzte.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Talde publikoa: muntatu gailuaren identifikatzailearen Cookie middlewarea
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Autentifikazio-taldea: aukeran, itsatsi middleware independentea bide nagusiarekin bateratu aurretik
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // HTTP bide arrunta.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Kanpoko middleware partekatua.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Jatorri desberdinetako gailu-kukien fidagarritasunak argi eta garbi aktibatu behar dira
        .with_credential(true)
        // Captcha berrabiarazteko kabesa argi eta garbi onartze-zerrendan jarri behar da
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

Oinarriko hio_srv::Server-ak gidariarentzat argi definitutako sarbide-puntuak eskaintzen ditu: Server::on(core, addr) eta Server::with_listener(listener); h3 ezaugarria aktibatuta dagoenean, with_alt_svc eta serve_h3(app, h3_cfg) aukerak aukera ematen dute HTTP/1.1, HTTP/2 eta HTTP/3 protokoloak portu berean aldi berean zerbitzatzeko, bideratzea, middlewareak eta itxira-seinalea partekatuz.

### Middleware eta eskaera-lanak

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) eta [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) fitxategietatik abiatuta, hari-bakoitzeko middleware eta ateratzaile bihurtu dira. Gailu-kukiak `hio_api_cookie`-k eskaintzen ditu; HTTPko middleware orokorrak `hio_srv_mw`-k, eta captcha fidagarritasunak `hio_api_captcha`-k:

- CookieI: i kuki bakarra erabiltzen du, zeinaren balioa hamasei byteko gailu-identifikatzaile bat eta lau karaktereko jaulkipen-data finko bat baitira; kuki hori ez badago edo formatu okerra badu, ausazko byteak sortu eta base64url bidez kodetuta entregatzen dira, HttpOnly, Secure, Path=/, Partitioned atributuak eta gehienez lau ehun eguneko iraungitzea dituztela.
- Berritze automatikoa: jaulkipen-datak lehenetsitako ~12 eguneko berritze-tartea gainditzen badu edo etorkizuneko data bat bada, i bera berriz jaulkitzen da jaulkipen-data eguneratua duela; tartean sartutako eskaerentzat ez da erantzun-kabederik idazten. Ertzeko proiekzioek lehen 22 karaktereak bideratze-klabe egonkor gisa erabiltzen dituzte.
- Domeinu-politika: lehenetsita CookieDomain::AUTO_TLD erabiltzen da, eskaerako Host-etik azken sufixo publikoa ateratzeko (with_tld_level bidez egokitu daiteke); CookieDomain::fixed domeinu finko baterako eta CookieDomain::HOST_ONLY gailuaren Host-erako mugatzeko aukerak ere onartzen dira.
- RealIp: proiekzio-kabeak ez dira lehenetsita fidagarritzat jotzen; .trusted() deitu ondoren, bezeroaren benetako helbidea honako lehentasun-ordenan erresolbatzen da: CF-Connecting-IP, X-Real-IP, X-Forwarded-For; kabederik ez badago edo konfiantza aktibatuta ez badago, lotura-pareko helbidea erabiltzen da.
- CaptchaToken: c berrabiarazte-kabean dagoen base64url captcha fidagarritasuna irakurtzen du eta testuinguruan txertatzen du APIaren egiaztapenerako.
- Cors: CorsOrigin::Any, CorsOrigin::Echo eta CorsOrigin::Fixed aukerak onartzen ditu; OPTIONS aurrebidaia-eskaerak automatikoki blokeatzen ditu eta 204 itzultzen du; lehenetsita, content-type baino ez da baimentzen, eta captcha burua allow_header(hio_api_captcha::CAPTCHA_HEADER) bidez gehitzen da.
- BodyLimit: eskaeraren gorputzaren byte-luzeraren muga middleware fasean egiaztatzen du eta 413 Payload Too Large itzultzen du muga gainditzen denean.
- TraceLog: dagokion Info log helburua aktibatuta dagoenean, eskaera bakoitzaren metodoa, bidea, status-kodea, peer helbidea eta mikrosegundotan adierazitako iraupena erregistratzen ditu.

## Wire Protokoloa eta status-kodeak

### Eskaera eta erantzunen markatzea

Eskaera-metodoa PUT gisa finkatuta dago; gorputza icode bidez kodetutako CallLi bakarra da:

- id_li: deialdi-sekuentzia-zenbakien zerrenda; sekuentzia-zenbakiak bakarrak dira batch berean.
- func_li: funtzioen enum ordinalen zerrenda
- arg_li: dagokien argumentuetarako icode bidez kodetutako byte-payloaden zerrenda

Erantzunak HTTP 200 itzultzen du, HTTP/1.1eko Transfer-Encoding: chunked edo HTTP/2 eta HTTP/3eko DATA fluxuaren barruan luzeraren arabera egindako markatze esplizitua erabiliz; analisia garraio-geruzako segmentazio-mugen independentea da:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Batch berean, call_id desberdinak benetako osatze-ordenan idazten dira; zerbitzari aldeko streaming amaiera batek StreamItem marko jarraituak askatzen ditu call_id berarentzat, eta ondoren StreamEnd edo error marko bat. call_id 0 denean, batch-mailako markatze-errore bat adierazten du, hala nola deskodetze-hutsegitea, kopuruaren gainbehera edo tamaina-muga gainditzea.

### Status-kodeen definizioak

Oinarrizko ordezkapenak u8 erabiltzen du deialdi bakoitzaren statuserako; markoak semantika hauek erreserbatzen ditu:

- Ok: unariko deialdia arrakastaz amaitu da; payloada balio-itzulketaaren icode byteak dira
- StreamItem: streaming datu-elementu bakarra; payloada elementu-motaren icode byteak dira
- StreamEnd: streaminga normaltasunez amaitu da; payloada hutsa da
- Err: negozio-geruzako errorea itzuli da; payloada amaierako errore-motaren icode byteak dira
- Captcha: giza egiaztapena behar da; payloada, aukeran, captcha erronkako datuak dira
- NeedSignin: ez dago saioa hasita edo saioa iraungi egin da
- NoPermission: ez dago baimen nahikorik
- RateLimit: tasa-muga aktibatu da
- MissFunc: funtzioaren ordinala aurkitu ez da edo desaktibatu egin da
- ArgsInvalid: eskaeraren gorputza, sarrera-argumentuak edo captcha eskaera-burua deskodetzen hutsegitea.
- BatchLimit: batch bakoitzeko deialdi-kopurua edo payloadaren tamaina mugatik gainera joan da
- Internal: zerbitzariaren barruko ustekabeko errorea
- MiddlewareErr: middlewareak baztertu edo ezin izan du exekutatu

### Captcha berrabiarazteko mekanismoa

Aldi bereko azpi-deialdi anitzek Captcha aldi berean aktibatzen dutenean, aurrealdeak ez ditu captcha-eskaerak bateratzen; aitzitik, deialdi bakoitzeko `call_id`-rako erabiltzaileak erregistratutako captcha asinkronoko funtzioa bereizita deitzen du, eta gero PUT eskaera bakarra berriz bidaltzen du, `c` HTTP eskaera-beraren kabean base64url kredentziala eramanez, zuzenean zerbitzarira.

## Kodearen sortzea eta bilakaera mailakatua

### Eskaneatzea eta CLI argudioak

CLI tresnak argudioak `clap_args` bidez analizatzen ditu, eta iturri-direktorio jakin baten azpiko moduluen eta funtzioen publikoak eskaneatzen ditu:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argudio posizionala: Rust API iturri-direktorioaren bidea (`mod.rs` edo `lib.rs` duena).
- --rs: sortutako Rust-enumerazioen, ibilbide-eragiketaen eta despaitatzailearen irteera-direktorioa
- --js: sortutako aurrealdeko kodekideen, amaierako funtzioen eta mota-deklarazioen irteera-direktorioa
- --runtime: aurrealdeko runtimearen inportazio-bidea sortutako kodean; balio lehenetsia `./_.js` da
- --icode-pkg: icode oinarriko runtimearen inportazio-paketearen izena sortutako kodean; balio lehenetsia `@i18n.site/icode` da.
- --bigint-type: mota-aliatu jakin bat `BigInt` kodekidearekin (u64n edo i64n) parekatzen du; koma bidez bereizitako balioak edo errepikaturiko banderak onartzen ditu.

### Enumerazio egonkor mailakatuak eta argudio-egitura sortzea

Eskaneatze bakoitzak lehenik sortutako fitxategi existenteak irakurtzen ditu, eta zenbakiztagaiak funtzioaren izen osoaren arabera lerrokatzen ditu; funtzio berriek hurrengo zenbakia zenbatu-ordenan jasotzen dute, ezabatutako funtzioek beren zenbakia iruzkin-atzitoki gisa mantentzen dute eta ez da berriz erabiltzen, eta izen bereko funtzio bat berreskuratzen bada bere jatorrizko zenbakia erabiltzen jarraitzen du, protokolo-kompatibilitatea bermatuz bertsioen artean bertsio grisetan eta berrabiarazte hotetan:

```rust
// EZ ALDATU , hio_api_gen-ek sortua

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Negozio-funtzioetako argudiotarako (markoaren parametroak izan ezik), honako arau hauek automatik

- Negozio-argumenturik ez: bidali zuzenean edukiontzi huts bat; ez da struct-rik sortzen.
- Negozio-argumentu bakarra, dagoeneko egituratutako struct pertsonalizatu bat bada: berrerabili zuzenean struct hori.
- Parametro sarrera eskalar, kontainer edo enum bakarrak, baita parametro anitzeko funtzioak ere, automatikoki sintetizatzen dute ezkutuko sarrera-struct bat sortutako fitxategian, icode metadatuak eta atzeko anotazioak eramateko; horrela, gero erraz gehitu daitezke parametro aukeratsuak amaieran, bezero zaharren bateragarritasuna haustu gabe.
- Enpresa-funtzio batek &str edo &[u8] gisa argumentuak onartzen baditu, sortutako argumentu-egiturak automatikoki bizi-aldai parametroak daramatza eta eskaera-buferratik maileguan hartzen ditu datuak, kopiatu gabe deskodetzearen bidez; amaieran agertzen diren Option parametro jarraituei icode balio-estandar-markak automatikoki gehitzen zaizkie.

### Moten irismenaren jarraipena eta balidazioa

Eskanerrak bide bakoitzak eskaintzen dituen interfaze-mota sustraitatik abiatzen da eta beherantz jarraitzen du argumentuak, itzulketa-balioak, StreamTx elementuak eta enpresa-erroreak zehazten, moduluetan eta espazio-lanean zehar aipatzen diren egitura pertsonalizatuak, enumak eta mota-aliaseak identifikatzeko:

- Interfazetik benetan irits daitezkeen motak soilik sortzen dira; barruko datu-egitura pribatuak ez dira aurrealdearen esku jartzen.
- Egitura generikoak interfaze-motaren argumentuen arabera monomorfizatzen dira; mota-aliaseak gardentasunez ebazten dira.
- Eremu-mailako skip eta const default atributuak sinkronizatzen dira; balio estandarrak adierazpen konplexu bat badu eta ezin bada aldi estatikoan ebaluatu, eskaneratze-denborako errorea jakinarazten da.
- Seiehun eta berrogeita hamabi bitetako zehaztasun osoa behar duten zenbaki-motetarako, --bigint-type-ak adierazitako aliasa BigInt kodekera mapatzen du, nabigatzaileetako doitasun bikoitzeko flotatzaileek eragindako zehaztasun-galera saihesteko.
- Irits daitekeen mota pertsonalizatu batek icode Encode edo Decode derive-a ez badu, eskaneratze-faseak errorea jakinarazten du, fitxategi-bide zehatza adieraziz.

### JS artenifakten egitura eta iruzkinen zeharkako transmititzea

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) fitxategiaren konpilazio estatikoaren estiloari jarraituz, aurrealdeko kodearen sorkuntza Rust hutsean gauzatzen da, Node edo Bun host-eragiketa-inguruneen mendekotasunik gabe:

- Egiturek eta tuplek beren posizio-arraza formatu trinkoa mantentzen dute; konpilazioan, behin eta berriz erabilitako konbinatzaile natiboak _e.js eta _d.js fitxategi partekatuetara ateratzen dira; harira-kontratu bera duten motak automatikoki berr-esportatzen dira berrerabilerarako, eta horri esker bildumagileak beharren arabera egiten ditu zuhaitz-iragazketak.
- Egitura bakoitzarekin batera eremu-indizeen konstanteen objektu bat sortzen da, bai arrayaren deskonstrukzioa bai izenaren arabera eremuetara indize-konstanteen bidez sartzea ahalbidetzen duena, objektu-baltegiratze-zerikusirik gabe.
- Kargarik gabeko enumek izendatutako zenbaki osoko konstanteen objektuak sortzen dituzte; karga daramaten enumek tupleen batutak diskriminatuak sortzen dituzte; enpresa-erroreen enumak eta egiturak automatikoki lotzen dira dagokidun deialdiaren errorea-deskodetzailearekin.
- Interfaze-fitxategi bakoitzak ./_.js fitxategitik deialdi-primitibo oinarrizkoak inportatzen ditu, eta funtzioaren IDa, sarrerako kodetzailea, irteerako deskodetzailea eta errorea-deskodetzailea automatikoki lotzen ditu.
- Gainera, .d.ts deklarazio-fitxategi osoak modu sinkronoan sortzen ditu, TypeScript-eko tupla izendatuei esker, eremu-izen guztiak, eremu-indizeen konstante-tipak eta enum-en barianten definizioak mantenduz.
- Rust-iturriko dokumentazio-iruzkinak ateratzen ditu eta automatikoki transmititzen ditu sortutako .js eta .d.ts fitxategietako funtzioetara, parametroetara, egituretara, eremuetara eta enum-en bariantetara.

## Frontend-eko ergonomia

### Exekuzio-denborako konfigurazioa

Frontend-eko exekuzio-denborako ./_.js fitxategiak honako hauek esportatzen ditu: State, StatusError eta ingurunearen konfiguraziorako honako hook hauek:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// APIaren oinarriko helbidea edo bide-prefijoa ezarri
setBase('/api')

// Aukerakoa: batcharen muga doitu (lehenetsia: batch bakoitzean gehienez 64 elementu eta 256 KiB).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// CAPTCHA pop-up asinkronoko logika erregistratu; aktibatze bakoitzak bereiziki deitzen du, bat egiten ez
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Status-kode globalerako hook bat erregistratu; itzulketa-balioa desabonatzeko erabil daiteke.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Negozio-deiak eta batch automatikoa

Sortutako frontend-funtzioek funtzio asinkrono arruntekin portaera bera dute; exekuzio-denborako sistemak bide bakoitzerako itxaroten ariko ilara bat mantentzen du, eta signalak eta cabeserak aukerako azken parametro baten bidez pasatzea onartzen du:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Gertaera-begizta berean bide berekoa diren deiak automatikoki PUT bakar batean elkartzen dira, mikro-taskeen bidez
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Eremuak desegituratzearen bidez edo egitura-indizeko konstanteen bidez sar daitezke, objektu-estalki gehigarririk gabe
const [uid, name] = user
console.log(uid, name, user[User.name])

// Negozio-errore mota sendoenak automatikoki deskodetzen dira eta gero jaurtitzen dira
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Pasahitz okerra')
  }
}

// Zerbitzari-aldeko streaming bidalketak AsyncIterable bat itzultzen dute, eta AbortSignal bidez aktiboki bertan behera uztea onartzen dute
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Bataketa eta zuzeneko bidalketarako arauak:

- Bide bereko deialdi unarioak ilaran sartzen dira, eta mikroeginkizun bat programatzen da lehen elementuan ilara masiboki husteko; ilarako elementuen kopurua edo kodetutako byteen kopurua mugara iristen denean, taldea berehala bidaltzen da.
- CAPTCHA burua c duen berridatze deialdiak, lote bakarreko byte-atalasea gainditzen duten gainbidezko datu-kargak eta zerbitzari-aldeko streaming deialdiak automatikoki lote-ilara inguratzen dute, eta PUT eskaera independenteak ematen dituzte; horrela, aurrealdeko streaming eskaera baten ezeztapenak lote bereko deialdi laburrak nahi gabe moztzea saiaten da.

## Ziurtagiri Kutxa Dinamikoa

Domainio anitzeko TLS eta QUIC egoera-estrategietarako, ziurtagiriak kargatzeko kontratu bat eta nukleo bakarreko blokeorik gabeko kutxa bat eskaintzen ditu:

- Almacenamendu deskonektatua egokitu: hio_cert_trait::CertLoader-ek ez du Send loturarik behar, beraz, azpiko geruzak hari-bakoitzeko konexio-pool bat zuzenean eduki dezake; load funtzioak SNI aukeragarria onartzen du (SNI ez dagoenean CertScope::Default itzultzen du) eta Exact eta Wildcard eskopetak babesten ditu.
- Kontingentzia bateratzea eta kanporatzea: hio_cert::CertStore nukleo bakoitzeko Rc baten bidez partekatzen da; domeinio berarentzako hot load kontingenteak goranzko eskaera bakarrera bateratzen dira, denbora-mugak kontrolatuz; S3-FIFO eta LRU kanporatze-politikaak, emaitza hutsen eta erroenen kuxka negatiboa, eta atzealdeko garbiketa periodikoa babesten ditu.
- Iraungitze-seguru ezabatzea: ziurtagiri iraungitu bat hautematen denean, ziurtagiri hostaren SHA-256 hatz-marka duen ExpiredCert bat igortzen zaio CertLoader::remove funtzioari; horrela, berritze kontingentearen pean berriki emititutako ziurtagiri bat nahi gabe ezabatzea saihesten da.
- Protokolo arteko berrerabilera: CertStore berak TCP eta QUIC zerbitzari-konfigurazioak sortu eta kutxan gordetzen ditu, konfiguratutako ALPN zerrenden arabera, resolve_tcp eta resolve_quic bidez; halaber, SniResolve interfazea inplementatzen du TLS eskukadaarekin zuzenean integratzeko.

## Itxitura arina eta etenik gabeko berrabiarazteak

### Itxitura-seinaleak eta konexioen hustutzea

Zerbitzariak interruptzio- eta terminazio-seinaleak hio_signal::ShutdownFlag bidez monitorizatzen ditu (Server::with_shutdown_flag edo Server::with_ctrl_c fatxada bidez):

- Seinalea jasotzean, berehala geldiarazten du konexio berriak onartzea, esnatu eta itxi konexio luze inaktiboak; aldi berean, GOAWAY markak bidaltzen dizkie aktibo dauden HTTP/2 eta HTTP/3 konexioei, bezeroei migrazioa jakinarazteko.
- Itxaron abian dauden eskaerek eta aktibo dauden stream-ek berez amaitu arte, drain_timeout leihoaren barruan; ondoren, gerorako konexioak arin berreskuratu eta prozesua terminatu denbora amaitzean.

### Linux-eko berrabiarazte beroa eta systemd integrazioa

Linux-eko nukleo bakoitzeko gertaera-begizta independenteetako arkitektura helburu hartuta, hio_restart eta hio_quic_dcid elkarrekin jarduten dira paketerik galdu gabe berrabiarazte beroa lortzeko:

- Kernel-mailerako trafikoa banatzea eta TCP migrazioa: langile-nukleo bakoitzak SO_REUSEPORT bidez entzuten du atarian; Linuxean, KernelRouterrek mapa partekatua sortzen du eta BpfProg bat (BPF_PROG_TYPE_SK_REUSEPORT) gehitzen du. Instancia berria prest dagoenean, active_gen belaunaldia aldatzen da konexio berriak prozesu berrira bideratzeko, eta net.ipv4.tcp_migrate_req-ek accept-ek oraindik jaso ez dituen eskukada-konexioak migratzen ditu.
- DCID oinarriko QUIC bideratzea: QUIC zerbitzariak bertsio magikoa, belaunaldi-zenbakia eta langile-nukleoaren IDa helmugako konexio-identifikatzailean, DcidRoute-n, kodetzen ditu. Goikoaldian, eBPF programak kabesera luzeetako eskukada-paketeak belaunaldi berriera bideratzen ditu, eta kabesera laburreko datu-paketeak —belaunaldi zaharra daramatenak— prozesu zaharraren dagokion nukleora itzultzen ditu; nukleo horrek, berriz, HTTP/3 GOAWAY agindua emanez lankidetzan jarduten du bezeroaren migrazioa gidatzeko.
- systemd koordinazio-fluxua: zerbitzu-unitateak Type=notify modua erabiltzen du; SdNotify-ek Ready, Reloading eta Stopping egoerak jakinarazten dizkio systemd-i, eta BPF maparen fitxategi-deskriptorea Unix domeinuko soket baten bidez ematen dio, prozesu zaharrak husteari jakinarazi aurretik.
- Garapen-makina eta ingurune mugatuetarako atzeraegitea: macOS-n edo CAP_BPF / CAP_NET_ADMIN pribilegioak ez dituzten inguruneetan, sistemak automatikoki maila jaisten du entzuteko fitxategi-deskriptorea Unix domeinuko soket baten bidezko SCM_RIGHTS-ekin (handoff_listener) ematera, eta konexioen huste-lana GOAWAY-rekin batera osatzen du.

## Lan-espazio hau eraikitzea

Krateek runtimeari `path` behar baten bidez atxikitzen diote, erregistroko `version` baten ondoan; beraz, [hio](https://atomgit.com/net3/hio) biltegiaren kopia bat biltegi honen ondoan egon behar du. `cargo publish`-ek `path` kendu eta `version` beharra mantentzen du, beraz, tokiko antolamenduak ez du argitalpena aldatzen.
