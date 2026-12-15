# hio_api

Një kuadër i unifikuar për HTTP (HTTP/1.1, HTTP/2, HTTP/3), ruajtje dinamike në keshë të certifikatave dhe përpunim me rrjedhë në grupe, i ndërtuar mbi rrethin runtime-asinkron me kontekst lokal të fijeve hio dhe koduesin binar kolonar [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Të gjitha kërkesat RPC përdorin në mënyrë të njëtrajtshme metodën PUT; të dhënat hyrëse, dalëse dhe gabimet e biznesit kodohen të gjitha me icode. Një kërkesë e vetme mbështet thirrje të shumëzuara dhe njëkohësish si edhe shtysa me rrjedhë nga serveri, ndërsa një numërim incremental dhe një modul thirrjesh në anën e shfletuesit gjenerohen automatikisht përmes skanimit të bazuar vetëm në konventa, pa makro.

## Objektivat e projektimit

- Server i unifikuar me protokolle të shumëfishta: HTTP/1.1 ofrohet si parazgjedhje, ndërsa TLS, HTTP/2 (me QUIC të zhvilluar plotësisht brenda) dhe HTTP/3 aktivizohen sipas kërkesës përmes veçorive, duke ofruar një abstraksion të njëtrajtshëm për rrugëtimin dhe përgjigjet me rrjedhë.
- Arkitekturë pa kyçje me kontekst lokal të fijeve: Trashëgon modelin hio të cikleve të ngjarjeve ekskluzive për çdo bërthamë; rrugët e përdorura shpesh nuk futin kyçje ndërbërthamore, operacione atomike apo paketim me dispatch dinamik, ndërsa zinxhiri i middleware-ut monomorfizohet gjatë kompilimit.
- Përpunim në grupe dhe rrjedhë e shumëzuar: Mbështet montimin e middleware-ut të pavarur në rrugë. Thirrjet njëkohësish drejt së njëjtës rrugë paketohen në një PUT të vetëm; serveri i ekzekuton ato njëkohësisht dhe i dërgon përgjigjet sipas rendit të përfundimit përmes rrjedhës së kufizuar qartësisht me kuadra, si edhe mbështet shtysat e vazhdueshme nga serveri për një thirrje të vetme.
- Mekanizmi i barrierës së kokës së shkrimit: gjeneratori i kodit skanon në kohën e kompilimit nënshkrimet e ndërfaqeve për SetCookie ose SetHeader dhe gjeneron RpcHandler::writes_head. Serveri shton derdhjen e kokave të përgjigjes derisa të përfundojnë të gjitha thirrjet e kokës së shkrimit, pastaj i bashkon kokat dhe vazhdon daljen me rrjedhë.
- Keshë dinamike e certifikatave, pa kyçje dhe për një bërthamë të vetme: ngarkohet sipas kërkesës bazuar në SNI dhe bashkon kërkesat njëkohësish; mbështet ndarjen e certifikatave me emra të përgjithshëm dhe thirrjet e kthimit për skadencën. I njëjti instancë keshë prodhon konfigurime serveri për TCP dhe QUIC, sipas ALPN.
- Gjenerim kodi bazuar vetëm në konventa, pa makro: Përdor analizimin e sintaksës së Rust-it për të skanuar direktorinë e konventave dhe funksionet publike asinkrone, duke mirëmbajtur incrementalisht një numërim funksionesh me ID që nuk ripërdoren kurrë, si edhe një dispaçer; gjeneron sipas kërkesës module JS që mund të thahen dhe deklarime të plota të tipave, në përputhje me [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Grupim automatik pa ndërprerje dhe ripërpjekje CAPTCHA: runtime-i i shfletuesit grupon automatikisht mikrodetyrat sipas rrugës; thirrjet me transmetim në anën e serverit dërgohen në mënyrë të pavarur dhe mbështesin anulimin. Kur aktivizohet një kod statusi CAPTCHA, dritaret pop-up nuk bashkohen—çdo thirrje ripërpjeket individualisht, me kredencialet e kthyera përmes header-ëve të kërkesës.
- Rinisje pa ndërprerje dhe mbyllje e rrjedhshme: integron sinjalin ShutdownFlag për tërheqjen, dhe ofron një rrjedhë rinisjeje të nxehtë pa humbje paketimesh në Linux, në koordinim me systemd, që mbulon migrimin TCP dhe rrugëtimin QUIC në nivel kerneli bazuar në kodimin DCID.

## Rregullimi i moduleve

Ky hapësirë pune përmban vetëm paketën RPC të nivelit të lartë:

- core (hio_api_core): Bërthama e përpunimit me batch në transmetim, e bazuar në icode, e cila përcakton kornizimin e qartë të përgjigjeve, kodet e statusit State, kontekstin e kërkesës Ctx dhe qasjen në veti, ruajtjen në cache të ekstraktorëve për çdo batch, barrierën write-head të RpcHandler::writes_head dhe StreamTx.
- cookie (hio_api_cookie): Middleware për Cookie-t e pajisjes dhe ekstraktor i DeviceId; një Cookie i vetëm i tipit i mbart një identifikues me gjatësi të fiksuar dhe datën e lëshimit.
- captcha (hio_api_captcha): Ekstraktor i kredencialeve për ripërpjekjen e Captcha-së, i cili dekodon base64url-in pa mbushje në header-in c.
- gen (hio_api_gen / hio-api-gen): një mjet CLI për skanimin e sintaksës së Rust-it dhe gjenerimin e kodit, i cili analizon argumentet përmes clap_args dhe prodhon një enum Func me qëndrueshmëri inkrementale, një dispeçer në anën e serverit, module ko-dekimi për frontend-in dhe deklarime llojesh.
- js: runtime-i në anën e shfletuesit _.js, i cili ofron një radhë batch me bashkim automatik të bazuar në mikrodetyra, analizimin e kornizave të transmetimit, ripërpjekje të pavarur të Captcha-së dhe hook-e për kodet e statusit.

## Ergonomia e backend-it

### Përkufizim i interfejsit bazuar vetëm në konventa, pa makro

Në përputhje me konventat e direktorive të [hpc](https://github.com/i18n-site/hpc), nënmodulet publike nën rrënjë skanohen dhe u përgjigjen grupeve të rrugëve; funksionet publike async brenda një nënmoduli ekspozohen drejtpërdrejt si interfejsa, pa kërkuar shënime makro-procedurale mbi funksionet e biznesit.

Për shembull, hartimi i direktorive është si më poshtë:

- pub mod pub_api në api/mod.rs ekspozohet si moduli i rrugëtimit gen::pub_api
- pub async fn signin në api/auth.rs ekspozohet si një interfejs nën atë grup.

Parametrat klasifikohen automatikisht sipas llojit gjatë analizimit të sintaksës:

- Primitivet dhe dorezuesit e framework-ut, duke përfshirë &Ctx, SetCookie, SetHeader dhe StreamTx, nuk përfshihen në listën e parametrave të frontend-it.
- Ekstraktorët shpallen në mënyrë uniforme përmes Ext, p.sh. Ext(user): Ext<AuthUser>; llojet biznesore përdorin shtigje të plota, p.sh. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, dhe nxirren automatikisht nga konteksti në anën e serverit.
- Të gjithë parametrat e mbetur hartohen në argumentet e thirrjes së front-end-it sipas rendit të shpalljes, ndërsa i gjithë ngarkesa transmetohet si icode.

Shembull i funksionit biznesor:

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

// Thirrje unare: lironi parametrin e dytë gjenerik kur nuk nevojitet një lloj i personalizuar i gabimeve.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Ekstraktorë të personalizuar dhe gabime biznesore me tipa të fortë.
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

// Ndërfaqja e shkrimit të kryes: shënohet si e vërtetë në writes_head të gjeneruar kur nënshkrimi përfshin SetCookie ose SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Kthen një kod statusi CAPTCHA me një ngarkesë opsionale sfidë.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Gabimet e biznesit shndërrohen automatikisht në kuadra gabimesh me tipa të fortë përmes ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Shtysje rrjedhëse në anën e serverit: emeton vazhdimisht hyrje përmes StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Kur klienti shkëputet, send kthen një gabim; dilni menjëherë dhe çlironi detyrën e sipërme.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorët dhe Ruajtja në Keshë brenda Grumbullit

Thirrjet paralele në të njëjtin grumbull ndajnë kontekstin e kërkesës Ctx. Pasi një ekstraktor i personalizuar zbaton Extract, ai ruhet në keshë sipas TypeId në kontekstin lokal të fijeve brenda atij grumbulli, duke parandaluar që shumë nën-thirrje paralele të kërkojnë në mënyrë të panevojshme gjendjen e hyrjes ose bazën e të dhënave.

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
      // Anuloni thirrjen nënvajzore aktuale drejtpërdrejt me një kod statusi të kuadrit.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barriera e Kryevisjeve të Shkrimit dhe Ekzekutimi Paralel

Kryevisjet e përgjigjes HTTP duhet të dërgohen përpara fragmentit të parë të trupit; përndryshe serveri nuk mund më të dërgojë Set-Cookie.

Gjeneratori i kodit prodhon RpcHandler::writes_head(&self, func_id: u32) -> bool bazuar në nënshkrimet e funksioneve të biznesit; serveri ndërron mënyrën e daljes në varësi të asaj nëse grupi përmban thirrje writes_head:

- Për një grup normal pa ndërfaqe writes_head, middleware-i më i jashtëm i spërkall kryevisjet e përgjigjes HTTP menjëherë pas shkrimit të tyre; thirrjet nënvajzore ekzekutohen paralelisht dhe i kthejnë kornizat në rendin e përfundimit.
- Kur grupi përmban ndërfaqe writes_head, të gjitha thirrjet nënvajzore ende nisen paralelisht, por spërkallja e kryevisjeve të përgjigjes HTTP shtyhet derisa të përfundojë çdo thirrje writes_head; kornizat nga thirrjet normale të përfunduara më herët ruhen në një tamis memorie. Kur thirrja e fundit writes_head përfundon ose del herët, kryevisjet e përgjigjes bashkohen dhe dërgohen menjëherë, tamisi zbrazet dhe dalja e drejtpërdrejtë në rrjedhë rifillon.

### Rrugëtimi, Middleware-i dhe Nisja

Rrugëtimi përdor montim të përgjithshëm bazë në zinxhir, duke mbështetur bashkëjetesën e rrugëve të thjeshta HTTP dhe rrugëve të grupuara për përpunim në grupe; të gjitha rrugët dhe middleware-ët monomorfizohen gjatë kohës së kompozimit pa kosto shtesë nga dispatch-i dinamik. Shtresët mbështjellin nga e brendshme drejt së jashtme sipas rendit të regjistrimit; shtresët e regjistruara më vonë ndodhen në anën e jashtme dhe i marrin kërkesat të parat.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grupi publik: ngarkoni middleware-in e Cookie-së për identifikuesin e pajisjes
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new

  // Grupi i autentikimit: bashkëngjitni opsionalisht middleware të pavarur përpara bashkimit me rrugën kryesore
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Rrugë e zakonshme HTTP.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware i jashtëm i përbashkët.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Cookie-t e pajisjes me origjinë të ndryshme kërkojnë që kredencialet të aktivizohen shprehimisht
        .with_credential(true)
        // Kryefjala e ripërpjekjes së captcha-s kërkon përfshirje shprehimisht në listën e lejuar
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

Serveri bazë hio_srv::Server ofron pikat hyrëse të qarta për driver-in Server::on(core, addr) dhe Server::with_listener(listener); kur veçoria h3 është e aktivizuar, with_alt_svc dhe serve_h3(app, h3_cfg) mundësojnë shërbimin e HTTP/1.1, HTTP/2 dhe HTTP/3 njëkohësisht në të njëjtën portë, duke ndarë të njëjtën rrugëtim, middleware dhe flamur mbylljeje.

### Middleware dhe mjete për kërkesat

Të përmbledhura nga [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) dhe [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) në middleware dhe ekstraktorë lokalë për telashin. Cookie-t e pajisjes ofrohen nga `hio_api_cookie`, middleware-i i përgjithshëm HTTP nga `hio_srv_mw` dhe kredencialet e captcha-s nga `hio_api_captcha`:

- CookieI: përdor një cookie të vetme i, vlera e së cilës është një identifikues pajisjeje gjashtëmbëdhjetë-bajtësh plus një datë lëshimi katërshifrore e fiksuar; kur mungon ose është e keqformuar, gjenerohen baitë të rastësishëm dhe dërgohen të koduara në base64url, me atributet HttpOnly, Secure, Path=/, Partitioned dhe një skadencë maksimale prej katërqind ditësh.
- Rinovimi automatik: kur data e lëshimit e kalon intervalin e parazgjedhur prej rreth 12 ditësh për rinovim ose është në të ardhmen, i njëjta i rilëshohet me një datë të përditësuar lëshimi; për kërkesat brenda intervalit nuk shkruhet asnjë kryefjalë përgjigjeje. Proksitë skajore përdorin 22 karakteret e para si një çelës të qëndrueshëm rrugëtimi.
- Politika e domenit: parazgjedh CookieDomain::AUTO_TLD, i cili nxjerr etiketën e fundit të mbiemrit publik nga Host-i i kërkesës (mund të rregullohet me with_tld_level); mbështeten gjithashtu CookieDomain::fixed për një domen të fiksuar të specifikuar dhe CookieDomain::HOST_ONLY për ta kufizuar në Host-in aktual.
- RealIp: kryefjalët e proksisë nuk besohen parazgjedhur; pasi të thirret .trusted(), adresa reale e klientit përcaktohet sipas rendit të përparësisë CF-Connecting-IP, X-Real-IP, X-Forwarded-For, duke u kthyer në adresën e lidhjes peer kur asnjë kryefjalë nuk përputhet ose besimi nuk është aktivizuar.
- CaptchaToken: lexon kredencialet e captcha-s të koduara në base64url nga kryefjala e ripërpjekjes c dhe i injekton në kontekst për verifikimin e API-së.
- Cors: mbështet CorsOrigin::Any, CorsOrigin::Echo dhe CorsOrigin::Fixed; ndërhyn automatikisht në kërkesat paraprake OPTIONS dhe kthen 204; si parazgjedhje lejohet vetëm content-type, ndërsa kryefjala e captcha-s shtohet përmes allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: verifikon kufirin e gjatësisë në baitë të trupit të kërkesës gjatë fazës së middleware-t dhe kthen 413 Payload Too Large kur tejkalohet.
- TraceLog: kur aktivizohet objektivi përkatës i regjistrimit Info, regjistron metodën, rrugën, kodin e statusit, adresën e peer-it dhe kohëzgjatjen në mikrosekonda të çdo kërkesë.

## Protokoli Wire dhe Kodet e Statusit

### Kornizimi i Kërkesave dhe Përgjigjeve

Metoda e kërkesës është e fiksuar në PUT; trupi është një CallLi i vetëm i koduar me icode:

- id_li: një listë numrash sekuencialë të thirrjeve; numrat sekuencialë janë unikë brenda të njëjtit batch.
- func_li: Listë e ordinalëve të enumeve të funksioneve
- arg_li: Listë e ngarkesave në baitë të koduara me icode për argumentet përkatëse

Përgjigjja kthen HTTP 200, duke përdorur kornizim të qartë bazuar në gjatësi brenda HTTP/1.1 Transfer-Encoding: chunked ose rrjedhës DATA të HTTP/2 dhe HTTP/3; analizimi është i pavarur nga kufijtë e segmentimit të shtresës së transportit:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Brenda të njëjtit batch, call_id-të e ndryshme shkruhen përsëri sipas rendit real të përfundimit; një skaj i rrjedhës në server nxjerr disa kuadra StreamItem radhazi për të njëjtin call_id, të ndjekur nga një kuadër StreamEnd ose gabimi. Kur call_id është 0, kjo tregon një gabim kornizimi në nivel batch, si dështim i dekodimit, mbipopullim i numrit ose tejkalim i kufirit të madhësisë.

### Përkufizimet e Kodëve të Statusit

Përfaqësimi bazë përdor u8 për statusin e secilës thirrje; framework-u rezervon semantikën e mëposhtme:

- Ok: Thirrja unare doli me sukses; ngarkesa përmban baitët icode të vlerës së kthyer
- StreamItem: Një element i vetëm i të dhënave në rrjedhë; ngarkesa përmban baitët icode të tipit të elementit
- StreamEnd: Rrjedha u përfundua normalisht; ngarkesa është bosh
- Err: U kthye një gabim i shtresës së biznesit; ngarkesa përmban baitët icode të tipit të gabimit të skajit
- Captcha: Kërkohet verifikim nga njeriu; ngarkesa përmban të dhëna opsionale të sfidës së captcha-s
- NeedSignin: Nuk është kryer hyrja ose sesioni ka skaduar
- NoPermission: Leje të pamjaftueshme
- RateLimit: U aktivizua kufiri i shpejtësisë
- MissFunc: Ordinali i funksionit nuk u gjet ose është çaktivizuar
- ArgsInvalid: Dështim në dekodimin e trupit të kërkesës, argumenteve hyrëse ose kryefjalës së kërkesës së captcha-s.
- BatchLimit: Numri i thirrjeve ose madhësia e ngarkesës për batch e tejkaloi kufirin
- Internal: Gabim i papritur i brendshëm i serverit
- MiddlewareErr: Middleware-i e refuzoi ose dështoi në ekzekutim

### Mekanizmi i riprovimit të Captcha-së

Kur disa nën-thirrje njëkohësishe e aktivizojnë Captcha-n, interfacja nuk i bashkon kërkesat për Captcha; në vend të kësaj, ajo thërret në mënyrë të pavarur funksionin asinkron të Captcha-së të regjistruar nga përdoruesi për çdo call_id, pastaj dërgon sërish një kërkesë të vetme PUT, duke përcjellë kredencialet base64url në kokën e kërkesës HTTP `c` drejtpërdrejt te serveri.

## Gjenerimi i kodit dhe evolucioni incremental

### Skanimi dhe argumentet e CLI-së

Mjeti CLI i analizon argumentet përmes clap_args dhe skanon modulet dhe funksionet publike brenda një direktorie burimore të specifikuar:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argumenti pozicional: rruga drejt direktorisë burimore të API-së së Rust-it (që përmban mod.rs ose lib.rs).
- --rs: Direktoria e daljes për enum-et e gjeneruara të Rust-it, lidhjet e rrugëve dhe dispeçerinë
- --js: Direktoria e daljes për dekoduesit e gjeneruar të front-end-it, funksionet e pikave të fundit dhe deklaratat e llojeve
- --runtime: Rruga e importit për runtime-in e front-end-it në kodin e gjeneruar; vlera parazgjedhuse është ./_.js
- --icode-pkg: Emri i paketës së importit për runtime-in bazë icode në kodin e gjeneruar; vlera parazgjedhuse është @i18n.site/icode.
- --bigint-type: Mapon një alias lloji të specifikuar me dekoduesin e BigInt-it (u64n ose i64n); mbështet vlera të ndara me presje ose shenja të përsëritura.

### Gjenerimi i enum-eve incrementalisht të qëndrueshme dhe i strukturave të argumenteve

Çdo skanim i lexon fillimisht skedarët e gjeneruar ekzistues dhe i rreshton numërimet sipas emrit të plotë të funksionit; funksionet e reja marrin numrin e radhës, funksionet e fshira ruajnë numrin e tyre si një vendmbajtës komenti që nuk ripërdoret kurrë, ndërsa një funksion i rikthyer me të njëjtin emër vazhdon të përdorë numrin e tij fillestar, duke garantuar përputhshmërinë e protokollit ndërmjet versioneve gjatë publikimeve gri dhe rindërrimeve të shpejta:

```rust
// MOS E REDAKTO, E GJENERUAR NGA hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Për argumentet e funksioneve të biznesit (përjashtuar parametrat e framework-it), zbatohen automatikisht rregullat e mëposhtme:

- Zero argumente të biznesit: dërgoni drejtpërdrejt një ngarkesë boshe; nuk gjenerohet asnjë strukturë.
- Një argument i vetëm i biznesit që është tashmë një strukturë e personalizuar: ripërdorni drejtpërdrejt atë strukturë.
- Parametrat hyrës të vetëm skalarë, të kontejnerëve ose enum-eve, si edhe funksionet me shumë parametra, sintezojnë automatikisht një strukturë të fshehtë hyrëse në skedarin e gjeneruar për të mbajtur anotacionet pasuese të metadatave icode, duke lehtësuar shtimin e mëvonshëm të parametrave opsionalë në fund pa prishur përputhshmërinë me klientët e vjetër.
- Nëse një funksion biznesi pranon argumente si &str ose &[u8], struktura e argumenteve e gjeneruar mbart automatikisht parametra jetësie dhe huazon nga tamponi i kërkesës me dekodim pa kopjim; parametrat Option më pasues në fund shënohen automatikisht me shenjat e vlerës-parazgjedhur icode.

### Ndjekja dhe vërtetimi i arritshmërisë së llojeve

Skeneri nis nga llojet e ndërfaqes rrënjë të ekspozuara nga çdo rrugë dhe i ndjek poshtë përmes argumenteve, vlerave të kthyera, elementeve StreamTx dhe gabimeve të biznesit, për të ndjekur strukturat e përcaktuara, enumeracionet dhe pseudonimet e llojeve të referuara ndërmjet moduleve dhe hapësirës së punës:

- Gjenerohen vetëm llojet që janë vërtet të arritshme nga ndërfaqja; strukturat e brendshme private të të dhënave nuk i ekspozohen front-end-it.
- Strukturat e përgjithshme monomorfizohen sipas argumenteve të llojeve të ndërfaqes; pseudonimet e llojeve zgjidhen në mënyrë transparente.
- Atributet për anashkalim në nivel fushë dhe vlera-parazgjedhur konstante sinkronizohen; nëse një vlerë-parazgjedhur përmban një shprehje të ndërlikuar që nuk mund të vlerësohet në anën statike, raportohet një gabim gjatë skanimit.
- Për llojet e numrave të plotë që kërkojnë saktësi të plotë gjashtëdhjetë e katër bitëshe, --bigint-type i mapon pseudonimet e përcaktuara te kodi i kodimit BigInt, për të shmangur humbjen e saktësisë nga numrat me presje të dyfishtë të shfletuesit.
- Nëse një lloj i përcaktuar i arritshëm nuk përmban nxjerrjen icode Encode ose Decode, faza e skanimit raporton një gabim me rrugën e saktë të skedarit.

### Struktura e artefakteve JS dhe përcjellja e komenteve

Nga stili i kompilimit statik të [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), gjenerimi i kodit të front-end-it zbatohet në Rust të pastër, pa asnjë varësi nga një rreth i punës Node ose Bun:

- Strukturat dhe tuplat ruajnë përfaqësimin e tyre kompakt si vektorë sipas pozicionit; gjatë kompilimit, kombinatorët vendorë që përdoren shpesh nxirren në skedarët e përbashkët _e.js dhe _d.js; llojet me nënshkrim të njëjtë kabllo ri-eksportohen automatikisht për ripërdorim, duke mundësuar heqjen e kodit të panevojshëm nga bundleri sipas kërkesës.
- Për çdo strukturë gjenerohet një objekt konstante me indekse fushash në sinkron, që mbështet si shpërbërjen në vektorë, ashtu edhe qasjen në fusha me emër përmes konstanteve të indekseve, pa asnjë barrë shtesë nga mbështjellja në objekt.
- Enumeracionet pa ngarkesë gjenerojnë objekte konstante me emra dhe numra të plotë; enumeracionet me ngarkesë gjenerojnë bashkime të diferencuara me tupla; enumeracionet dhe strukturat e gabimeve të biznesit lidhen automatikisht me dekoduesin e gabimeve të thirrjes përkatëse.
- Çdo skedar ndërfaqe importon primetivat bazë të thirrjes nga ./_.js, duke lidhur automatikisht ID-në e funksionit, koduesin e hyrjes, dekoduesin e daljes dhe dekoduesin e gabimeve.
- Gjithashtu gjeneron në mënyrë sinkrone skedarë të plotë deklarimi .d.ts, duke përdorur tupla të emërtuara të TypeScript-it për të ruajtur të gjitha emrat e fushave, llojet konstante të indekseve të fushave dhe përkufizimet e varianteve të enumeratave.
- Njek komentet dokumentuese nga kodi burimor i Rust-it dhe i përcjell automatikisht te funksionet, parametrat, strukturat, fushat dhe variantet e enumeratave në skedarët e gjeneruar .js dhe .d.ts.

## Ergonomia e frontend-it

### Konfigurimi i runtime-it

Runtime-i i frontend-it ./_.js eksporton State, StatusError dhe haket e mëposhtme të konfigurimit të mjedisit:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Caktoni adresën bazë të API-së ose parashtesën e rrugës
setBase('/api')

// Opsion: rregulloni kufirin e batch-it (parazgjedhur: deri në 64 elemente dhe 256 KiB për batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Regjistro logjikën asinkrone të dritares pop-up të CAPTCHA-së; çdo nxitje e thërret veçmas pa bashkuar thirrjet
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Regjistro një hak global për kodet e statusit; vlera e kthyer mund të përdoret për të anuluar dëgjimin.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Thirrjet biznesi dhe batch-im automatik

Funksionet e gjeneruara të frontend-it sillen identikisht me funksionet e rregullta asinkrone; runtime-i mban një radhë të pezulluar për çdo rrugë dhe mbështet përcjelljen e sinjalit dhe të kokeve përmes një parametri opsional përfundimtar:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Thirrjet drejt së njëjtës rrugë brenda të njëjtit cikël eventesh bashkohen automatikisht në një PUT të vetëm përmes mikrodetyrave
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Fushat mund të aksesohen përmes shpërbërjes ose konstanteve të indekseve të strukturës, pa objekte shtesë mbështjellëse
const [uid, name] = user
console.log(uid, name, user[User.name])

// Gabimet e biznesit me tipizim të fortë dekodohen automatikisht dhe më pas hidhen
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Push-et e rrjedhjes nga ana e serverit kthejnë një AsyncIterable dhe mbështesin anulimin aktiv përmes AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Rregullat e batch-im dhe dërgimit të drejtpërdrejtë:

- Thirrjet unare në të njëjtën rrugë radhiten dhe një mikrodetyrë programohet mbi elementin e parë për ta zbrazur radhën në masë; kur numri i elementeve të radhës ose numri i biteve të koduara arrin kufirin, batch-i dërgohet menjëherë.
- Thirrjet e riprovimit që mbartin kryefjalën e captcha-së c, ngarkesa tepër të mëdha që e tejkalojnë pragun e byte-ve për një grupim të vetëm dhe thirrjet e transmetimit nga ana e serverit anashkalojnë automatikisht radhën e grupimeve dhe lëshojnë kërkesa PUT të pavarura, duke parandaluar që anulimi i një kërkese transmetimi nga ana e frontend-it të prerë rastësisht thirrjet e shkurtra në të njëjtin grupim.

## Keshë dinamike certifikatash

Për skenarë TLS dhe QUIC me shumë domene, ofron një kontratë për ngarkimin e certifikatave dhe një keshë pa kyçje me një bërthamë të vetme:

- Adaptim i shkëputur i ruajtjes: hio_cert_trait::CertLoader nuk kërkon kufizimin Send, kështu që shtresa bazë mund të mbajë drejtpërdrejt një grup lidhjesh të lokalizuara sipas fijeve; load pranon një SNI opsional (kthen CertScope::Default kur SNI mungon) dhe mbështet fushat Exact dhe Wildcard.
- Shkrirje dhe eliminim konkurrent: hio_cert::CertStore ndahet përmes një Rc për bërthamë; ngarkimet e ftohta konkurrente për të njëjtin domen bashkohen në një tërheqje të vetme nga burimi i sipërm, me kontroll të kohëzgjatjes; mbështet politikat e eliminimit S3-FIFO dhe LRU, keshën negative për rezultate boshe dhe gabime, si dhe pastrimin periodik në sfond.
- Heqje e sigurt nga skadimi: kur zbulohet një certifikatë e skaduar, një ExpiredCert që përmban gjurmën SHA-256 të certifikatës gjetore i përcillet CertLoader::remove, duke parandaluar fshirjen aksidentale të një certifikate të sapo lëshuar gjatë rinovimit konkurrent.
- Ripërdorim ndërmjet protokolleve: i njëjti CertStore gjeneron dhe keshon konfigurimet e serverit TCP dhe QUIC përmes resolve_tcp dhe resolve_quic, sipas listave ALPN të konfiguruar, dhe zbaton ndërfaqen SniResolve për integrim të drejtpërdrejtë me procesin e dorëzimit TLS.

## Mbyllje graduale dhe rindarje pa ndërprerje

### Sinjalet e mbylljes dhe shkarkimi i lidhjeve

Serveri monitoron sinjalet e ndërprerjes dhe të përfundimit përmes hio_signal::ShutdownFlag (Server::with_shutdown_flag ose fasadën Server::with_ctrl_c):

- Me marrjen e sinjalit, ndalon menjëherë pranimin e lidhjeve të reja, zgjon dhe mbyll lidhjet e paaktivizuara afatgjata; njëkohësisht dërgon kuadrot GOAWAY në lidhjet aktive HTTP/2 dhe HTTP/3 për t'i njoftuar klientët të migrin.
- Prit që kërkesat në proces dhe rrjedhat aktive të përfundojnë natyrshëm brenda intervalit drain_timeout, pastaj rimerr me kujdes lidhjet e mbetura dhe e përfundon procesin kur skadon koha.

### Rindarje e nxehtë në Linux dhe integrim me systemd

Duke synuar një arkitekturë Linux me cikle eventesh të pavarura për çdo bërthamë, hio_restart dhe hio_quic_dcid bashkëpunojnë për të arritur rindarje të nxehtë pa humbje paketash:

- Ndarja e trafikut në nivel kerneli dhe migrimi TCP: çdo bërthamë punëtore dëgjon në port përmes SO_REUSEPORT; në Linux, KernelRouter krijon një hartë të përbashkët dhe lidh një BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Pasi instanca e re të jetë gati, gjenerata active_gen ndërrohet për të drejtuar lidhjet e reja te procesi i ri, ndërsa net.ipv4.tcp_migrate_req migron lidhjet e dorëzimit që ende nuk janë marrë nga accept.
- Drejtimi QUIC bazuar në DCID: serveri QUIC kodon versionin magjik, numrin e gjeneratës dhe ID-në e bërthamës punëtore në identifikuesin e lidhjes destinacion DcidRoute. Gjatë dritares së ngritjes, programi eBPF drejton paketat e dorëzimit me kokëzë të gjatë te gjenerata e re dhe paketat e të dhënave me kokëzë të shkurtër që mbartin gjeneratën e vjetër te bërthama përkatëse e procesit të vjetër, i cili bashkëpunojë duke lëshuar HTTP/3 GOAWAY për të udhëzuar migrimin e klientit.
- Fluksi i bashkërendimit systemd: njësi e shërbimit përdor modalitetin Type=notify; SdNotify raporton gjendjet Ready, Reloading dhe Stopping te systemd dhe ia dorëzon deskriptorin e skedarit të hartës BPF përmes një soketi Unix domain para se t'i njoftojë instancën e vjetër për t'i punuar.
- Zgjidhje rezervë për makinën e zhvillimit dhe mjediset e kufizuara: në macOS ose në mjedise pa privilegjet CAP_BPF / CAP_NET_ADMIN, sistemi kalon automatikisht te dorëzimi i deskriptorit të skedarit të dëgjimit përmes soketit Unix domain SCM_RIGHTS (handoff_listener) dhe përfundon punimin e lidhjeve bashkërisht me GOAWAY.

## Ndërtimi i kësaj Hapësire Pune

Krate-t varen nga runtime-i përmes një kërkesë `path` pranë një `version`-i të regjistrit, prandaj një kopje e [hio](https://atomgit.com/net3/hio) duhet të jetë pranë këtij repozitori. `cargo publish` heq path-in dhe ruan kërkesën e versionit, prandaj organizimi lokal nuk ndryshon publikimin.
