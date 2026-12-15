# hio_api

'n Geïntegreerde raamwerk vir HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamiese sertifikaatberging en stromende batchverwerking, gebou op die hio-draadlokale asinkronetiedrywer en die [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kolomgewyse binêre kodeerder.

Alle RPC-versoeke gebruik eenvormig PUT; invoer, uitvoer en sakefoute word almal met icode gekodeer. 'n Enkele versoek ondersteun gemultiplexeerde gelyktydige aanroepe en stromende stoot aan die bedienerkant, en 'n inkrementele enum en 'n blaaierkant-roepmoduul word outomaties gegenereer deur suiwer konvensiegebaseerde, nulmakroskandering.

## Ontwerpdoeleindes

- Geïntegreerde multi-protokolbediener: HTTP/1.1 word standaard voorsien, terwyl TLS, HTTP/2 (volledig in-huis QUIC) en HTTP/3 op aanvraag via funksies ingeskakel word en 'n konsekwente roete- en stroomantwoordabstraksie bekendstel.
- Draadlokale slotvrye argitektuur: Erf hio se eksklusiewe gebeurtenislusmodel per kern; warm paaie lei geen kruiskernslotte, atomiese operasies of dinamiese-ontplooiingsbokse nie in nie, en die middelwareketting word tydens kompilasie gemonomorfiseer.
- Gegroepeerde batchverwerking en gemultiplexeerde stroming: Ondersteun die aanheg van onafhanklike middelware aan roetes. Gelyktydige aanroepe na dieselfde roete word in 'n enkele PUT saamgepakk; die bediener voer hulle gelyktydig uit en skryf hulle in voltooiingsvolgorde terug deur eksplisiete raamgedelineerde stroming, en ondersteun ook deurlopende stoot aan die bedienerkant vir 'n enkele aanroep.
- Skrifkop-barrièremeganisme: Die kodegenerator skandeer koppelvlakhandtekeninge tydens kompilasie vir SetCookie of SetHeader en genereer RpcHandler::writes_head. Die bediener stel die vloeien van antwoordkoppe uit totdat alle skrifkopaanroepe voltooi is, waarna die koppe saamgevoeg en die stroomuitvoer hervat word.
- Enkelkern-slotvrye dinamiese sertifikaatkas: Laai op aanvraag volgens SNI en voeg gelyktydige versoeke saam; ondersteun wildkaartdeling en vervalterugroepe. Dieselfde kasinstansie lewer onderskeidelik TCP- en QUIC-bedienerkonfigurasies op grond van ALPN.
- Suiwer konvensiegebaseerde, nulmakrokodegenerering: Gebruik Rust-sintaksisontleding om die konvensiërgids en openbare asinkrone funksies te skandeer, handhaaf inkrementeel 'n funksie-enumerasie met nooit-hergebruikte ID's en 'n aflewerder, en genereer op aanvraag boomafskakelbare JS-modules en volledige tipeverklarings wat ooreenstem met [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Naatlose outomatiese batchverwerking en CAPTCHA-herprobeer: Die blaaier-tydloop batch mikro-take outomaties per roete; bedienerkant-stroomaanroepe word onafhanklik gestuur en ondersteun kansellasie. Wanneer ’n CAPTCHA-statuskode geaktiveer word, word opduikvensters nie saamgevoeg nie—elke aanroep word afsonderlik herprobeer, met geloofsbriewe wat via versoekkoppe terugbesorg word.
- Herbegin sonder onderbreking en grasieuse afsluiting: integreer ’n ShutdownFlag-sein vir uitdreineer, en bied ’n warmherbeginvloei met zero-pakketverlies op Linux in samewerking met systemd, wat TCP-migrasie en kernelvlak-QUIC-roetering gebaseer op DCID-kodering dek.

## Moduluitleg

Hierdie werkruimte bevat slegs die hoërvlak-RPC-pakket:

- core (hio_api_core): Die icode-gebaseerde stroom-batchverwerkingskern, wat eksplisiete responsraamwerk, State-statuskodes, Ctx-versoekkonteks en eienskapstoegang, per-batch-ekstrakteurkasberging, die RpcHandler::writes_head-skryfkop-versperring en StreamTx definieer.
- cookie (hio_api_cookie): Toestelkoekie-middelware en DeviceId-ekstrakteur; ’n enkele i-koekie dra ’n vaste-lengte-identifiseerder en uitreikdatum.
- captcha (hio_api_captcha): CAPTCHA-herprobeer-geloofsbrief-ekstrakteur, wat die ongevulde base64url in die c-kop dekodeer.
- gen (hio_api_gen / hio-api-gen): ’n Rust-sintaksie-ondersoek- en kodegenererings-CLI-hulpmiddel wat argumente via clap_args ontleed en ’n inkrementeel stabiele Func-enum, ’n bedienerkant-verspreider, vooraansig-kodekmodules en tipeverklarings produseer.
- js: die blaaierkant-looptyd _.js, wat ’n mikro-taak-gebaseerde outomaties-saamvoegende batchry, stroomraam-ontleding, onafhanklike CAPTCHA-herprobeer en statuskode-hake bied.

## Agterkant-ergonomie

### Suiwer-konvensie-, nul-makro-koppelvlakdefinisie

Volgens die gidskonvensies van [hpc](https://github.com/i18n-site/hpc) word openbare submodules onder die wortel geskandeer en stem hulle ooreen met roetegroepe; openbare async-funksies binne ’n submodule word direk as koppelvlakke blootgestel sonder dat prosedurele-makro-annotasies op sakefunksies vereis word.

Byvoorbeeld, die gidskartering is soos volg:

- Die pub mod pub_api in api/mod.rs word as die roetemodule gen::pub_api blootgestel
- pub async fn signin in api/auth.rs word as ’n koppelvlak onder daardie groep blootgestel.

Parameters word outomaties volgens tipe geklassifiseer tydens sintaksie-ontleding:

- Raamwerkprimitiewe en handvatsels, insluitend &Ctx, SetCookie, SetHeader en StreamTx, word nie in die vooraansig-parameterlys ingesluit nie.
- Ekstrakteurs word eenvormig via Ext verklaar, bv. Ext(user): Ext<AuthUser>; besigheidstipes gebruik volledige paaie, bv. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, outomaties onttrek deur die bedienerkant-konteks.
- Alle oorblywende parameters word in die verklaringvolgorde na front-end-oproepargumente toegewys, met die volledige lading as icode oorgedra.

Voorbeeld van 'n besigheidsfunksie:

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

// Unêre oproep: laat die tweede generiese parameter weg wanneer geen pasgemaakte fouttipe nodig is nie.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Pasgemaakte ekstrakteurs en sterkgetipeerde besigheidsfoute.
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

// Skryf-kop-voorsiening: word as waar gemerk in die gegenereerde writes_head wanneer die handtekening SetCookie of SetHeader insluit
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Gee 'n CAPTCHA-statuskode met 'n opsionele uitdagingslading terug.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Besigheidsfoute word outomaties via ? na sterkgetipeerde foutrame omskep.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Bedienerkant-stroomuitstoot: gee voortdurend inskrywings uit via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Wanneer die kliënt ontkoppel, gee send 'n fout terug; verlaat onmiddellik en vry die opstroomtaak.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstrakteurs en binne-batskasering

Gelyktydige oproepe in dieselfde bat deel die versoekkonteks Ctx. Sodra 'n pasgemaakte ekstrakteur Extract implementeer, word dit deur TypeId in die draadlokale konteks binne daardie bat gekas, wat keer dat verskeie gelyktydige suboproepe herhaaldelik die aan

```rust
gebruik hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract vir AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    die toestel = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Breek die huidige subaanroep direk af met 'n raamwerkstatuskode.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Skryf-kop-barrière en gelyktydige uitvoering

HTTP-antwoordkoppe moet gestuur word voordat die eerste liggaamsblok gestuur word; anders kan die bediener nie meer Set-Cookie uitstuur nie.

Die kodegenerator produseer RpcHandler::writes_head(&self, func_id: u32) -> bool op grond van sakefunksie-handtekenings; die bediener skakel tussen uitvoermodusse afhangend daarvan of die groep skryf-kop-aanroepe bevat:

- Vir 'n gewone groep sonder skryf-kop-interfaces vloed die buitenste middleware HTTP-antwoordkoppe onmiddellik na die skryf daarvan; subaanroepe word gelyktydig uitgevoer en skryf rame terug in voltooiingsvolgorde.
- Wanneer die groep skryf-kop-interfaces bevat, word alle subaanroepe steeds gelyktydig begin, maar die vloed van HTTP-antwoordkoppe word uitgestel totdat elke skryf-kop-aanroep voltooi is; rame van vroeër voltooide gewone aanroepe word in 'n geheuebuffer geplaas. Wanneer die laaste skryf-kop-aanroep voltooi of voortydig beëindig word, word die antwoordkoppe saamgevoeg en onmiddellik gestuur, die buffer word geleeg, en regstreekse stroomuitvoer word hervat.

### Roetes, Middleware en Opstart

Roeteverwysing gebruik kettinggebaseerde generiese assemblage en ondersteun die koëksistensie van gewone HTTP-roetes en gegroepeerde groepverwerkingsroetes; alle roetes en middleware word tydens kompilering gemonomorfiseer sonder enige dinamiese dispatch-oorhead. Lae word van binne na buite in registrasievolgorde toegedraai; laer-geregistreerde lae lê aan die buitekant en ontvang versoeke eerste.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Openbare groep: koppel die toestel-identifiseerder-Cookie-middleware
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Outentikasi-groep: koppel opsioneel onafhanklike middleware voor saamvoeging met die hoofroete
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Gewone HTTP-roete.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Gedeelde buitenste middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Kruis-herkoms-toestelkoekies vereis dat kredensiasies eksplisiet geaktiveer word
        .with_credential(true)
        // Die captcha-herpogingskop vereis eksplisiete toelatingslyste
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

Die onderliggende hio_srv::Server verskaf bestuurder-eksplisiet ingangspunte Server::on(core, addr) en Server::with_listener(listener); wanneer die h3-funksie geaktiveer word, laat with_alt_svc en serve_h3(app, h3_cfg) toe om HTTP/1.1, HTTP/2 en HTTP/3 gelyktydlik op dieselfde poort te bedien, met gedeelde roete-bepaling, middleware en sluit-vlag.

### Middleware en Versoek-Hulpmiddels

Geëkstraheer uit [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) en [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) na draadlokale middleware en ekstrateure. Toestelkoekies word verskaf deur `hio_api_cookie`, algemene HTTP-middleware deur `hio_srv_mw`, en captcha-kredensiasies deur `hio_api_captcha`:

- CookieI: gebruik 'n enkele i-koekie waarvan die waarde 'n sestien-byte-toestelidentifikasie is saam met 'n vaste vier-karakters-uitgifte-datum; indien afwesig of ongeldig, word willekeurige byte gegenereer en base64url-gekodeer verskaf, met die attributte HttpOnly, Secure, Path=/, Partitioned en 'n maksimum verbydatum van vierhonderd dae.
- Outo-verlenging: wanneer die uitgifte-datum die verstelde ~12-dae-verlengingstempo oorskry of in die toekoms val, word dieselfde i heruitgegee met 'n bygewerkte uitgifte-datum; geen reaksiekop word geskryf nie vir versoeke binne die tempo. Randa-prokse gebruik die eerste 22 karakters as 'n stabiele roetesleutel.
- Domeinbeleid: verstel by verstek na CookieDomain::AUTO_TLD, wat die agtergeleë openbare-agtervoegsel-etiket uit die versoek-Host onttrek (aanpasbaar via with_tld_level); CookieDomain::fixed vir 'n gespesifiseerde vaste domein en CookieDomain::HOST_ONLY vir begrensing na die huidige Host word ook ondersteun.
- RealIp: proksiekoppe word nie by verstek vertrou nie; na die aanroep van .trusted() word die kliënt se werklike adres opgelos in die prioriteitsvolgorde CF-Connecting-IP, X-Real-IP, X-Forwarded-For, met terugval na die peer-konneksieadres indien geen kop ooreenstem nie of vertroue nie geaktiveer is nie.
- CaptchaToken: lees die base64url-captchakredensiasie uit die herpogingskop c en inspuit dit in die konteks vir API-verifikasie.
- Cors: ondersteun CorsOrigin::Any, CorsOrigin::Echo en CorsOrigin::Fixed; onderskep outomaties OPTIONS-voorversoeke en gee 204 terug; standaard word slegs content-type toegelaat, en die captcha-kop word bygevoeg via allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: valideer die bytelengtelimiet van die versoekliggaam op die middleware-stadium en gee 413 Payload Too Large terug wanneer dit oorskry word.
- TraceLog: wanneer die ooreenstemmende Info-logdoel ingeskakel is, teken dit elke versoek se metode, pad, statuskode, peer-adres en duur in mikrosekondes.

## Draadprotokol en statuskodes

### Versoek- en responsinkadering

Die versoekmetode is vasgestel op PUT; die liggaam is 'n enkele icode-gekodeerde CallLi:

- id_li: 'n lys van oproepvolgordenummers; volgordenummers is binne dieselfde batch uniek.
- func_li: Lys van funksie-enum-ordinales
- arg_li: Lys van icode-gekodeerde bytelaaie vir die ooreenstemmende argumente

Die respons gee HTTP 200 terug en gebruik eksplisiete lengtegebaseerde inkadering binne HTTP/1.1 se Transfer-Encoding: chunked of die DATA-stroom van HTTP/2 en HTTP/3; ontleding is onafhanklik van segmentasiegrense op die vervoerlaag:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Binne dieselfde batch word verskillende call_id's in die werklike voltooiingsvolgorde teruggestuur; 'n stroom-eindpunt aan die bedienerkant gee verskeie opeenvolgende StreamItem-rame vir dieselfde call_id uit, gevolg deur 'n StreamEnd- of foutraam. Wanneer call_id 0 is, dui dit op 'n batchvlak-inkaderingsfout soos ontkoderingsversaking, tellingsoorloop of 'n oorskredenheid van die groottebeperking.

### Definisië van statuskodes

Die onderliggende voorstelling gebruik u8 vir individuele oproepstatusse; die raamwerk behou die volgende semantiek:

- Ok: Unêre oproep het suksesvol voltooi; die lading is die icode-byte van die terugwaarde
- StreamItem: Enkele stroomdata-item; die lading is die icode-byte van die itemtipe
- StreamEnd: Strooming is normaal voltooi; die lading is leeg
- Err: 'n Besigheidslaagfout is teruggegee; die lading is die icode-byte van die eindpuntfouttipe
- Captcha: Menslike verifikasie is vereis; die lading is opsionele captcha-uitdagingsdata
- NeedSignin: Nie aangemeld nie of sessie het verval
- NoPermission: Onvoldoende toestemmings
- RateLimit: Tempo-limiet is geaktiveer
- MissFunc: Funksie-ordinal is nie gevind nie of is uit diens gestel
- ArgsInvalid: versaking om die versoekliggaam, invoerargumente of die captcha-versoekkop te ontkodeer.
- BatchLimit: Die aantal oproepe of die ladinggrootte per batch het die limiet oorskry
- Internal: Onverwagte interne bedienerfout
- MiddlewareErr: Middleware het die versoek verwerp of kon dit nie uitvoer nie

### Captcha-herhalingsmeganisme

Wanneer verskeie gelyktydige subaanroepe gelyktydig Captcha aktiveer, voeg die voorkant nie die captcha-aansporings saam nie; in plaas daarvan roep dit vir elke call_id onafhanklik die gebruiker se aangeregistreerde asynchrone captcha-funksie aan en stuur daarna 'n enkele PUT-versoek wat die base64url-geloofsbriewe in die HTTP-versoekkop `c` direk na die bediener stuur.

## Kodegenerering en inkrementele ontwikkeling

### Skandering en CLI-argumente

Die CLI-hulpmiddel ontleed argumente via clap_args en skandeer openbare modules en funksies binne 'n gespesifiseerde bronkatalogus:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Posisionele argument: die pad na die Rust-API-bronkatalogus (wat mod.rs of lib.rs bevat).
- --rs: Die uitvoerkatalogus vir gegenereerde Rust-opgelyste tipes, roetebindings en die dispatcher
- --js: Die uitvoerkatalogus vir gegenereerde voorkant-kodeks, eindpuntfunksies en tipeverklaarings
- --runtime: Die invoegpad vir die voorkant-tydraamwerk in die gegenereerde kode; verstek: ./_.js
- --icode-pkg: die invoegpakketnaam vir die icode-basis-tydraamwerk in die gegenereerde kode; verstek: @i18n.site/icode.
- --bigint-type: koppel 'n gespesifiseerde tipe-alias aan 'n BigInt-kodeks (u64n of i64n); ondersteun komma-geskeide waardes of herhaalde vlags.

### Inkrementeel stabiele opgelyste tipes en argumentstruktuurgenerering

Elke skandering lees eers die bestaande gegenereerde lêers en belyk die nommering volgens die funksie se volledige naam; nuwe funksies ontvang die volgende opeenvolgende nommer, uitgevee funksies behou hul nommer as 'n kommentaarmaakmerk wat nooit weer gebruik word nie, en 'n herstelde funksie met dieselfde naam gebruik steeds sy oorspronklike nommer, wat protokolversoenbaarheid tussen weergawes tydens grysvrystellings en vinnige herstarts verseker:

```rust
// MOENIE REDIGER NIE, GEGENEREER DEUR hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Vir sakefunksie-argumente (met uitsondering van raamwerkparameters) word die volgende reëls outomaties toegepas:

- Nul sakeargumente: stuur 'n leë lading direk; geen struktuur word gegenereer nie.
- 'n Enkele sakeargument wat reeds 'n pasgemaakte struktuur is: hergebruik daardie struktuur direk.
- Enkelvoudige skalêre, hou- of opgelyste-tipe-invoerparameters, asook funksies met verskeie parameters, sintetiseer outomaties 'n versteekte invoerstruktuur in die gegenereerde lêer om icode-meta-data en agterannotasies te dra, wat dit maklik maak om later opsionele parameters aan die einde toe te voeg sonder om versoenbaarheid met ou kliënte te verbreek.
- As 'n sakfunksie argumente as &str of &[u8] aanvaar, dra die gegenereerde argumentstrutuur outomaties lewensduurparameters en leen van die versoekbuffer met nul-kopie-ontkoding; agtereenvolgende Option-parameters word outomaties met icode standaardwaarde-markers aangedui.

### Volgin van Tipebereikbareheid en Validering

Die skanner begin by die wortelinterfasietipes wat deur elke roete blootgestel word en volg afwaarts deur argumente, terugkeerpunties, StreamTx-items en sakfoute om aangepaste strukture, enums en tipaliasse wat oor module en die werkruimte verwys word, te spoor:

- Slegs die tipes wat werklik bereikbaar is vanaf die interfasie, word gegenereer; interne privaat datastrukture word nie aan die voorkant blootgestel nie.
- Generiese strukture word monomorfiseer per interfasietipe-argument; tipaliasse word deursigtig opgelos.
- Veldvlak skip- en const-standaardwaarde-attributte word sinkronies geag; as 'n standaardwaarde 'n komplekse uitdrukking bevat wat nie aan die statiese kant geëvalueer kan word nie, word 'n skantyd-fout gerapporteer.
- Vir heelgetal-tipes wat volle ses-en-sestigbit-akkuraatheid vereis, karter --bigint-type 'n gespesifiseerde alias na 'n BigInt-kodek om presisieverlies van blaaiker dubbel-akkuraatheid-kommagettels te vermy.
- Indien 'n bereikbare aangepaste tipe nie die icode Encode- of Decode-derive het nie, rapporteer die skandeerfase 'n fout met die presiese lêerpaa.

### JS-Artefakstruktuur en Komment-deuregaans

Volgens die statiese kompilasiestyl van [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), word frontend-kodegenerasie in suiwer Rust geïmplementeer sonder enige afhanklikheid van 'n gasheer Node- of Bun-tydraamwerk:

- Struks en tuples behou hul kompakte posisionele-lysvorstelling; by kompilasietyd word herhaaldelik gebruikte inheems kombinasies uitgetrek in gedeelde _e.js en _d.js; tipes met dieselfde draad-onderteken word outomaties hergeëksporteer vir hergebruik, wat boom-skakeling deur die bundelaar op vraag toelaat.
- 'n Veld-indeks-konstante-objek word in sinchronisasie met elke struk gegenereer, wat beide lys-ontbinding en naambaseerde veldtoegang via indeks-konstantes ondersteun, met nul objek-omhulsel-oorkoppe.
- Payload-vrye enum's genereer benoemde heelgetal-konstante-objekte; payload-dragende enum's genereer gedifferensieerde tuple-unies; bedryfsfout-enum's en struks word outomaties aan die foutdekoder van die ooreenstemgende aanroep gekoppel.
- Elke koppelvlaklêer import die basiese aanroepprimitiewe uit ./_.js en koppel outomaties die funksie-ID, invoekoder, uitvoerdekoder en foutdekoder.
- Daarbenewens word sinchronies volledige .d.ts-verklaringslêers gegenereer, waarin TypeScript-genaamde tuple gebruik word om alle veldname, veldindeks-konstantetipes en enumvariantdefinies te behou.
- Extraheer dokumentasiëkommentaar uit Rust-bron en stuur dit outomaties deur na funksies, parameters, strukture, velde en enumvariantte in die gegenereerde .js- en .d.ts-lêers.

## Voorkant-ergonomie

### Tydlooptoepassingskonfigurasie

Die voorkant-tydlooptoepassing ./_.js voer State, StatusError en die volgende omgewingskonfigurasiehaakpunte uit:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Stel die API-grondadres of roetevoorvoegsel in
setBase('/api')

// Opsioneel: pas die batchlimiet aan (standaard: tot 64 items en 256 KiB per batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registreer asynchrone CAPTCHA-pop-uplogika; elke ontsteking roep dit afsonderlik aan sonder om saam te voeg
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registreer 'n globale statuskodehaakpunt; die teruggawe kan gebruik word om af te teken.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Sakeaanroepe en outomatiese batchverwerking

Gegenereerde voorkantfunksies gedra hulle identies aan gewone asynchrone funksies; die tydlooptoepassing handhaaf 'n waglyn per roete en ondersteun die deurgawe van signale en koppe via 'n opsionele agterste parameter:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Aanroepe na dieselfde roete binne dieselfde gebeurtenislus word outomaties in 'n enkele PUT saamgevoeg deur mikrotaakwerk
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Velde kan deur dekonstruksie of struktuurindekskonstantes toeganklik gemaak word, sonder bykomende omhulselobjekte
const [uid, name] = user
console.log(uid, name, user[User.name])

// Sterk getipeerde sakefoute word outomaties ontsleutel en dan gooi
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Verkeerde wagwoord')
  }
}

// Bedienerkant-stroomverskuiwings gee 'n AsyncIterable terug en ondersteun aktiewe kansellasie deur AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hallo', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Batch- en regstreekse-stuurreëls:

- Unêre aanroepe op dieselfde roete word in die waglyn geplaas, en 'n mikrotaak word op die eerste item ingeplan om die waglyn in bulk te laat vloei; wanneer die aantal waglynitems of die gekodeerde greepaantal die limiet bereik, word die batch onmiddellik gestuur.
- Heroprobeeroproep wat die captcha-kop c dra, oormaat ladinge wat die enkel-stapel-byte-drempel oorskry, en bedienerkant-stroomoproep omseil outomaties die stapelry en stel onafhanklike PUT-aanvrae uit, sodat 'n voorskakelaanskansellasie van 'n stroomaanvraag nie per ongeluk kort oproepe in dieselfde stapel afkort nie.

## Dinamiese Sertifikatelaaskassie

Vir multi-domein TLS- en QUIC-senarios bied dit 'n sertifikatelaas-ooreenkoms en 'n enkelkern-kassie sonder sperre:

- Ontkoppelde stoor-aanpassing: hio_cert_trait::CertLoader vereis nie 'n Send-bindel nie, sodat die onderliggende laag 'n draadlokale verbindingstoepool direk kan hou; load aanvaar 'n opsionele SNI (retourneer CertScope::Default wanneer SNI afwees is) en ondersteun Exact- en Wildcard-reikwyses.
- Gelyktydige samevoeging en onttrekking: hio_cert::CertStore word per-kern via 'n Rc gedeel; gelyktydige koue laaides vir dieselfde domein word in 'n enkele stroomophaal met tydvertragingskontrole saamgevoeg; ondersteun S3-FIFO- en LRU-onttrekkingsbeleid, negatiewe kassie vir leë resultate en foute, en agtergrond-riedelike skoonmaakwerk.
- Verstrykingveilige verwydering: wanneer 'n verstrekte sertifikaat ontdek word, word 'n ExpiredCert wat die blaassertifikaat se SHA-256-vingerafdruk bevat, na CertLoader::remove oorgedra, wat voorkom dat 'n onlangs uitgereikte sertifikaat per ongeluk onder gelyktydige vernuweing verwyder word.
- Kruisprotokol-hergebruik: dieselfde CertStore genereer en kassie TCP- en QUIC-bedienerskonfigurasies via resolve_tcp en resolve_quic volgens die gekonfigureerde ALPN-lyste, en implementeer die SniResolve-koppelvlak vir direkte integrasie met die TLS-handdruk.

## Gemoedlike afsluiting en herbeginning sonder onderbreking

### Afsluitingsignale en verbinding-uitleiding

Die bediener monitor onderbrekings- en beëindigingssignale via hio_signal::ShutdownFlag (Server::with_shutdown_flag of die fašade Server::with_ctrl_c):

- By ontvangs van die signaal stop onmiddellik om nuwe verbindings aan tevaar, wakker inaktiewe lang-lewensduur verbindings op en sluit hulle; stegelyk word GOAWAY-raamwerkies na aktiewe HTTP/2- en HTTP/3-verbindings gestuur om kliënte te kennis te gee om te migreer.
- Wag vir in-vlug-aanvrae en aktiewe stromes om natuurlik binne die drain_timeout-venster te voltooi, herwin dan die oorblywende verbindings gemoedlik en beëindig die proses op tydverstryking.

### Linux-hot-herbeginning en systemd-integrasie

Gerig op 'n Linux per-kern onafhanklike gevalslusargitektuur, werk hio_restart en hio_quic_dcid saam om 'n nul-pakketverlies-hot-herbeginning te bereik:

- Vervalging van verkeer op kernvlak en TCP-migrasie: elke werkerkern luister na die poort via SO_REUSEPORT; op Linux skep KernelRouter ’n gedeelde kaart en koppel ’n BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) daaraan. Sodra die nuwe instansie gereed is, word die active_gen-generasie oorgeskakel om nuwe verbindings na die nuwe proses te roeteer, terwyl net.ipv4.tcp_migrate_req handskakelverbindings wat nog nie deur accept opgehaal is nie, migreer.
- DCID-gebaseerde QUIC-roetering: die QUIC-bediener kodeer die magiese weergawe, generasienommer en werkerkern-ID in die bestemmingsverbindingsidentifiseerder DcidRoute. Tydens die opgraderingsvenster roeteer die eBPF-program langkop-handskakelpakke na die nuwe generasie en kortkop-datapakke wat die ou generasie dra, terug na die ooreenstemmende kern van die ou proses, wat saamwerk deur HTTP/3 GOAWAY uit te reik om kliëntemigrasie te rig.
- systemd-koördineringsvloei: die dienseenheid gebruik Type=notify-modus; SdNotify rapporteer Ready-, Reloading- en Stopping-toestande aan systemd en dra die BPF-kaart se lêerbeskrywer via ’n Unix-domeinsoket oor voordat dit die ou instansie in kennis stel om af te dreineer.
- Terugval vir ontwikkelingsmasjiene en beperkte omgewings: op macOS of in omgewings sonder CAP_BPF- / CAP_NET_ADMIN-privileges, skakel die stelsel outomaties oor na die oordrag van die luisterlêerbeskrywer via ’n Unix-domeinsoket se SCM_RIGHTS (handoff_listener) en voltooi die afdreinering van verbindings in samewerking met GOAWAY.

## Hierdie werkruimte bou

Die crates is deur middel van ’n `path`-vereiste langs ’n register-`version` aan die runtime gekoppel, dus moet ’n uitgeskakelde weergawe van [hio](https://atomgit.com/net3/hio) langs hierdie argief geleë wees. `cargo publish` verwyder die pad en behou die weergawevereiste, sodat die plaaslike uitleg die vrystelling nie verander nie.
