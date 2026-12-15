# hio_api

Vienots HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamiskās sertifikātu kešatmiņas un straumjošo partiju apstrādes ietvads, kas balstīts uz hio pavedienam lokālo asinhrono izpildlaiku un [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kolonnas bināro kodeksu.

Visi RPC pieprasījumi vienmērīgi izmanto PUT; ievades, izvades un biznesa kļūdas tiek kodētas ar icode. Viens pieprasījums atbalsta multiplexētus vienlaicīgus izsaukumus un servera puses straumjošo virzīšanu, savukārt inkrementāla enum un pārlūkprogrammas puses izsaukuma modulis tiek automātiski ģenerēti, izmantojot tīri konvencijām balstītu, bez makro skenēšanu.

## Izstrādes mērķi

- Vienots vairāku protokolu serveris: HTTP/1.1 tiek nodrošināts pēc noklusējuma, savukārt TLS, HTTP/2 (pilnībā iekšējā QUIC) un HTTP/3 tiek iespējoti pēc pieprasījuma, izmantojot funkcijas, atklājot konsekventu maršrutēšanas un straumjošo atbilžu abstrakciju.
- Pavedienam lokālā arhitektūra bez slēdzēm: pārņem hio ikkoda ekskluzīvo notikumu cilpas modeli; karstajos ceļos netiek ieviestas starpkodu slēdzes, atomārās operācijas vai dinamiskās dispečēšanas kastes, un starpslāņu ķēde tiek monomorfizēta kompilācijas laikā.
- Sagrupētā partiju apstrāde un multiplexētā straumjošana: atbalsta neatkarīgu starpslāņu komponentu pievienošanu maršrutiem. Vienlaicīgi izsaukumi uz vienu un to pašu maršrutu tiek pakojami vienā PUT; serveris tos izpilda vienlaikus un atgriež pabeigšanas secībā, izmantojot skaidri ierāmotu straumjošanu, vienlaikus atbalstot nepārtrauktas servera puses virzīšanas vienam izsaukumam.
- Rakstīšanas galvas barjeras mehānisms: koda ģenerators kompilācijas laikā skenē saskarnes parakstus, meklējot SetCookie vai SetHeader, un ģenerē RpcHandler::writes_head. Serveris atliek atbilžu galviņu iztīrīšanu, līdz visas rakstīšanas galvas izsaukumi ir pabeigti, pēc tam apvieno galvenes un atjauno straumjošo izeju.
- Vienkoda bezslēdžu dinamiskā sertifikātu kešatmiņa: ielādē pēc pieprasījuma pēc SNI un apvieno vienlaicīgus pieprasījumus, atbalsta mežģīņu koplietošanu un beigšanās atgriešanās funkcijas. Tā pati kešatmiņas instance izdod atsevišķi TCP un QUIC servera konfigurācijas, balstoties uz ALPN.
- Tīri konvencijām balstīta, bez makro koda ģenerēšana: izmanto Rust sintakses analīzi, lai skenētu konvenciju direktoriju un publiskās asinhronās funkcijas, pakāpeniski uzturot funkciju sarakstu ar nekad neatkārtotiem ID un dispečeru, kā arī ģenerē pēc pieprasījuma kokā noņemamus JS moduļus un pilnīgas tipu deklarācijas, kas saskaņotas ar [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Bezšuvju automātiskā grupēšana un CAPTCHA atkārtota izpilde: pārlūka izpildvide automātiski grupē mikrouzdevumus katram maršrutam; servera pusē esošie strīma izsaukumi tiek nosūtīti neatkarīgi un atbalsta atcelšanu. Kad tiek aktivizēts CAPTCHA statusa kods, uzsprāgušie logi nav apvienoti — katrs izsaukums tiek atkārtots atsevišķi, un akreditācijas dati tiek atgriežami pieprasījuma galvenes.
- Bez pārtraukuma restarts un gluda izslēgšana: ietver ShutdownFlag signālu iztukšošanai un nodrošina karsto restartu bez pakotņu zuduma sistēmā Linux, sadarbojoties ar systemd, aptverot TCP migrāciju un kodola līmeņa QUIC maršrutēšanu, kas balstīta uz DCID kodēšanu.

## Moduļu izkārtojums

Šī darba telpa satur tikai augstākā līmeņa RPC komplektu:

- core (hio_api_core): icode balstītais strīma grupēšanas kodols, kas definē skaidru atbildes ietvaru, stāvokļa statusa kodus, pieprasījuma kontekstu Ctx un piekļuvi īpašībām, katras partijas ekstraktora kešatmiņu, RpcHandler::writes_head rakstīšanas galvas barjeru un StreamTx.
- cookie (hio_api_cookie): ierīces sīkdatņu starpniecība un DeviceId ekstraktors; viena i Cookie nes fiksēta garuma identifikatoru un izdošanas datumu.
- captcha (hio_api_captcha): CAPTCHA atkārtotas izpildes akreditācijas datu ekstraktors, kas dekodē neapstrādātu base64url c galvenē.
- gen (hio_api_gen / hio-api-gen): Rust sintakses skenēšanas un koda ģenerēšanas CLI rīks, kas parsē argumentus ar clap_args un rada pakāpeniski stabilu Func enum, servera pusē esošu dispečeru, frontenda kodeka moduļus un veidu deklarācijas.
- js: pārlūka pusē esošā izpildvide _.js, kas nodrošina mikrouzdevumu balstītu automātiski apvienojošu partiju rindu, strīma kadru parsēšanu, neatkarīgu CAPTCHA atkārtotu izpildi un statusa kodu pieslēgumus.

## Backenda ergonomika

### Tīra konvencija, bez makro saskarnes definīcija

Ievērojot [hpc](https://github.com/i18n-site/hpc) direktoriju konvencijas, publiskie apakšmoduļi zem saknes tiek skenēti un atbilst maršrutu grupām; publiskās async funkcijas apakšmodulī tiek tiešām atklātas kā saskarnes, neprasot procedurālās makro anotācijas uz biznesa funkcijām.

Piemēram, direktoriju atbilstība ir šāda:

- pub mod pub_api api/mod.rs ir atklāts kā maršrutēšanas modulis gen::pub_api
- pub async fn signin api/auth.rs ir atklāts kā saskarne šajā grupā.

Parametri tiek automātiski klasificēti pēc veida sintakses parsēšanas laikā:

- Rāmja primitīvie elementi un rokturi, tostarp &Ctx, SetCookie, SetHeader un StreamTx, nav iekļauti frontenda parametru sarakstā.
- Ekstraktori tiek vienveidīgi deklarēti ar Ext, piem., Ext(user): Ext<AuthUser>; biznesa tipi izmanto pilnus ceļus, piem., Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, kurus servera puses konteksts automātiski ekstrahē.
- Visi pārējie parametri tiek kartēti uz front-end izsaukuma argumentiem deklarācijas secībā, un visi dati tiek pārsūtīti kā icode.

Piemēra biznesa funkcija:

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

// Unārs izsaukums: izlaist otro ģenerisko parametru, ja nav nepieciešams pielāgots kļūdu tips.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Pielāgoti ekstraktori un stingri tipizēti biznesa kļūdas.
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

// Rakstīšanas galvas saskarne: atzīmēta kā true ģenerētajā writes_head, ja parakstā ir SetCookie vai SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Atgriež CAPTCHA statusa kodu ar opcionālu izaicinājuma slodzi.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Biznesa kļūdas tiek automātiski pārveidotas par stingri tipizētām kļūdu rāmjiem ar ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Servera puses straumes izspiediens: nepārtraukti izspiež ierakstus, izmantojot StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Ja klients atvienojas, send atgriež kļūdu; iziet uzreiz un atbrīvot augšupējo uzdevumu.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktori un iekšējās partijas kešatmiņa

Vienlaicīgi izsaukumi tajā pašā partijā koplieto pieprasījuma kontekstu Ctx. Kad pielāgots ekstraktors īsteno Extract, tas tiek kešatmiņā glabāts pēc TypeId vietējā kontekstā šajā partijā, novēršot vairāku vienlaicīgu apakšizsaukumu atkārtotu pieteikšanos pieteikšanās stāvoklim vai datubāzei.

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
      // Pārtrauciet pašlaik esošo apakšzvanu tieši ar ietvara statusa kodu.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Galvenes rakstīšanas barjers un vienlaicīga izpilde

HTTP atbildes galvenes ir jānosūta pirms pirmā ķermeņa fragmenta; citādi serveris vairs nevar izlaist Set-Cookie.

Koda ģenerators veido RpcHandler::writes_head(&self, func_id: u32) -> bool, balstoties uz biznesa funkciju parakstiem; serveris pārslēdz izvades režīmu atkarībā no tā, vai partijā ir galvenes rakstīšanas izsaukumi:

- Parastā partijā bez galvenes rakstīšanas saskarnēm ārējais starpnieks iztukšo HTTP atbildes galvenes tūlīt pēc to uzrakstīšanas; apakšizsaukumi izpildās vienlaikus un raksta kadrus atpakaļ pabeigšanas secībā.
- Ja partijā ir galvenes rakstīšanas saskarnes, visi apakšizsaukumi joprojām tiek uzsākti vienlaikus, taču HTTP atbildes galvenu iztukšošanu atliek līdz ikviens galvenes rakstīšanas izsaukums ir pabeigts; kadrus no iepriekš pabeigtajiem parastajiem izsaukumiem uzkrāj atmiņas buferī. Kad pēdējais galvenes rakstīšanas izsaukums pabeidzas vai iziet pirms laika, atbildes galvenes tiek sapulcētas un nekavēoties nosūtītas, buferis tiek iztukšots, un tiešā straumes izvade atsākās.

### Maršrutēšana, starpnieki un palaišana

Maršrutēšana izmanto ķēdes balstītu ģenerisko salikšanu, atbalstot parasto HTTP maršrutu un grupēto partiju apstrādes maršrutu līdzāspastāvēšanu; visi maršruti un starpnieki tiek monomorfizēti kompilācijas laikā bez dinamiskās izplatīšanas pārliekās slodzes. Slāņi ietin no iekšpuses uz āru reģistrācijas secībā; vēlāk reģistrētie slāņi atrodas ārpusē un pieņem pieprasījumus pirmie.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Publiskā grupa: piesaistiet ierīces identifikatora Cookie starpnieku
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Autentifikācijas grupa: pēc izvēles piesaistiet neatkarīgus starpniekus pirms apvienošanas ar galveno maršrutu
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Parasts HTTP maršruts.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Kopīgs ārējais starpnieks.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Starpsistēmu ierīču sīkdatnei ir nepieciešams, lai pilnvaras būtu skaidri ieslēgtas
        .with_credential(true)
        // Atkārtota CAPTCHA pieprasījuma galveniķim ir jābūt skaidri pieļautam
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

Pamata līmeņa hio_srv::Server nodrošina vadītāja skaidri noteiktus ieejas punktus Server::on(core, addr) un Server::with_listener(listener); kad ir iespējota h3 iespēja, ar with_alt_svc un serve_h3(app, h3_cfg) ir iespējams vienlaicīgi apkalpot HTTP/1.1, HTTP/2 un HTTP/3 uz tā paša porta, koplietojot to pašu maršrutēšanu, starpnīkus un izslēgšanas karogu.

### Starpnīki un pieprasījumu utilītas

Iztīrīti no [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) un [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) par vītnes lokālajiem starpnīkiem un ekstraktoriem. Ierīču sīkdatnes nodrošina `hio_api_cookie`, vispārīgo HTTP starpnīku nodrošina `hio_srv_mw`, un CAPTCHA pilnvaras nodrošina `hio_api_captcha`:

- CookieI: izmanto vienu i sīkdatni, kuras vērtība ir sešpadsmit okteto ierīces identifikators kopā ar fiksētu četru rakstzīmju izsniegšanas datumu; ja tā nav atrasta vai ir nepareiza, tiek ģenerēti nejauši okteti un piegādāti base64url-kodētā formā, ar atribūtiem HttpOnly, Secure, Path=/, Partitioned un maksimālu četrsimt dienu derīguma laiku.
- Automātiskā atjaunošana: ja izsniegšanas datums pārsniedz noklusējuma ~12 dienu atjaunošanas intervālu vai ir nākotnē, tā pati i tiek pārisniegta ar atjaunotu izsniegšanas datumu; pieprasījumiem intervāla laikā atbilmes galveniķis netiek rakstīts. Malu proksi izmanto pirmos 22 rakstzīmes kā stabilu maršrutēšanas atslēgu.
- Domēnu politika: noklusētā ir CookieDomain::AUTO_TLD, kas izņem galīgo publiskā sufiksa apzīmējumu no pieprasījuma Host (pielāgojams ar with_tld_level); tiek atbalstīts arī CookieDomain::fixed norādītam fiksētam domēnam un CookieDomain::HOST_ONLY, lai ierobežotu ar pašreizējo Host.
- RealIp: proksi galveniķi noklusēti netic uzticēti; pēc .trusted() izsaukšanas klientsa reālā adrese tiek noteikta prioritātes secībā CF-Connecting-IP, X-Real-IP, X-Forwarded-For, ar atpakaļejošu saucienu uz otram galam pieslēguma adresi, ja neviens galveniķis neatbilst vai uzticība nav iespējota.
- CaptchaToken: lasa base64url CAPTCHA pilnvaru no atkārtota pieprasījuma galveniķa c un ievieto to kontekstā API verifikācijai.
- Cors: atbalsta CorsOrigin::Any, CorsOrigin::Echo un CorsOrigin::Fixed; automātiski pārtver OPTIONS priekšpārbaudes pieprasījumus un atgriež 204; pēc noklusējuma ir atļauts tikai content-type, savukārt CAPTCHA galvene tiek pievienota, izmantojot allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: starpprogrammatūras posmā pārbauda pieprasījuma ķermeņa baitu garuma ierobežojumu un pārsniegšanas gadījumā atgriež 413 Pārlieku liels saturs.
- TraceLog: ja ir ieslēgts atbilstošais informācijas žurnāla mērķis, reģistrē katra pieprasījuma metodi, ceļu, statusa kodu, pretīpuses adresi un ilgumu mikrosekundēs.

## Vadu protokols un statusa kodi

### Pieprasījumu un atbildu ietvarošana

Pieprasījuma metode ir fiksēta kā PUT; ķermenis ir viens icode-kodēts CallLi:

- id_li: zvanu secības numuru saraksts; secības numuri ir unikāli vienā un tajā pašā partijā.
- func_li: Funkciju enumu secības numuru saraksts
- arg_li: icode-kodētu baitu nosūtījumu saraksts atbilstošajiem argumentiem

Atbilde atgriež HTTP 200, izmantojot skaidru garuma balstītu ietvarošanu HTTP/1.1 Transfer-Encoding: chunked vai HTTP/2 un HTTP/3 DATA straumē; parsēšana nav atkarīga no transporta slāņa segmentācijas robežām:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Vienā un tajā pašā partijā dažādi call_id tiek atgriezti faktiskajā pabeigšanas secībā; servera puses straumēšanas galapunkts izsūta vairākus secīgus StreamItem ietvarus vienam un tam pašam call_id, kam seko StreamEnd vai kļūdas ietvars. Ja call_id ir 0, tas norāda uz partijas līmeņa ietvarošanas kļūdu, piemēram, dekodēšanas neveiksmi, skaita pārpilnību vai izmēra robežas pārsniegumu.

### Statusa kodu definīcijas

Pamatā izmantotā reprezentācija atsevišķa zvana statusam izmanto u8; ietvars rezervē šādas semantikas:

- Ok: Vienkāršais zvans ir veiksmīgs; nosūtījums ir atgriešanas vērtības icode baiti
- StreamItem: Atsevišķs straumēšanas datu elements; nosūtījums ir elementa tipa icode baiti
- StreamEnd: Straumēšana ir normāli pabeigta; nosūtījums ir tukšs
- Err: Atgriezta biznesa slāņa kļūda; nosūtījums ir galapunkta kļūdas tipa icode baiti
- Captcha: Nepieciešama cilvēka pārbaude; nosūtījums ir izvēles CAPTCHA izaicinājuma dati
- NeedSignin: Nav pieteicies vai sesija ir beigusies
- NoPermission: Nepietiekamas tiesības
- RateLimit: Darbības intensitātes ierobežojums aktivizēts
- MissFunc: Funkcijas secības numurs nav atrasts vai ir izslēgts no lietošanas
- ArgsInvalid: pieprasījuma ķermeņa, ievades argumentu vai CAPTCHA pieprasījuma galvenes dekodēšanas neveiksme.
- BatchLimit: Zvanu skaits vai nosūtījuma izmērs vienā partijā pārsniedza robežu
- Internal: Negaidīta iekšēja servera kļūda
- MiddlewareErr: Starpprogrammatūra noraidīta vai neizpildāma

### Captcha atkārtotas pārbaudes mehānisms

Kad vairāki vienlaicīgi apakšzvanījumi vienlaikus izraisa Captcha, frontend neapvieno captcha paziņojumus; tā vietā tas katram call_id neatkarīgi izsauc lietotāja reģistrēto asinhrono captcha funkciju, pēc kā atkārtoti nosūta vienu PUT pieprasījumu ar base64url kredenciālu HTTP pieprasījuma galvenē `c` tieši uz serveri.

## Koda ģenerēšana un inkrementālā evolūcija

### Skenēšana un CLI argumenti

CLI rīks parsē argumentus, izmantojot clap_args, un skenē publiskos moduļus un funkcijas norādītajā avota direktorijā:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Pozicionālais arguments: ceļš uz Rust API avota direktoriju (kas satur mod.rs vai lib.rs).
- --rs: Izvades direktorija ģenerētajiem Rust enumiem, maršrutu saistībām un dispečera moduļam
- --js: Izvades direktorija ģenerētajiem frontend kodekiem, galapunktu funkcijām un tipu deklarācijām
- --runtime: Importa ceļš frontend izpildes videi ģenerētajā kodā; noklusēti ./_.js
- --icode-pkg: importācijas pakas nosaukums icode pamatizpildes videi ģenerētajā kodā; noklusēti @i18n.site/icode.
- --bigint-type: attēlo norādīto tipa aliasu uz BigInt kodeku (u64n vai i64n); atbalsta ar komatiem atdalītas vērtības vai atkārtotas karodziņus.

### Inkrementāli stabili enumi un argumentu struktūru ģenerēšana

Katra skenēšana vispirms izlasa esošos ģenerētos failus un saskaņo numurēšanu pēc funkcijas pilnā nosaukuma; jaunām funkcijām tiek piešķirts nākamais secīgs numurs, dzestām funkcijām tiek saglabāts to numurs kā komentāra aizstājējs, kas nekad netiek atkārtoti izmantots, un atjaunotai funkcijai ar tādu pašu nosaukumu tiek turpināts izmantot sākotnējais numurs, nodrošinot protokola saderību starp versijām pelēko izlaišanu un karsto restartu laikā:

```rust
// NEPIESKARIET, ĢENERĒTS AR hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Darbības funkciju argumentiem (izņemot ietvara parametrus) automātiski tiek piemēroti šādi noteikumi:

- Nulles biznesa argumenti: tieši nosūtīt tukšu apvalku; struktūra netiek ģenerēta.
- Viens biznesa arguments, kas jau ir pielāgota struktūra: tieši izmantot šo struktūru.
- Viena skalāra, konteinera vai enuma ievades parametri, kā arī daudzu parametru funkcijas, automātiski sintezē slēptu ievades struktūru ģenerētajā failā, lai nesētu icode metadatu beigās pievienotās anotācijas, padarot vieglāk pievienot neobligātos parametrus beigās vēlāk, neizjaucot saderību ar vecajiem klientiem.
- Ja uzņēmējdarbības funkcija pieņem argumentus kā &str vai &[u8], saražotā argumentu struktūra automātiski ietver dzīveslaikas parametrus un no pieprasījuma bufera aizņem datus ar nulles-kopijas dekodēšanu; beigu secīgie Option parametri automātiski tiek anotēti ar icode noklusējuma-vērtības marķieriem.

### Tipu sasniedzamības izsekošana un validācija

Skeneris sāk no saknes saskarnes tipiem, ko atklāj katrs maršruts, un izseko uz leju caur argumentiem, atgriešanas vērtībām, StreamTx vienumiem un uzņēmējdarbības kļūdām, lai izsekotu pielāgotām struktūrām, enumerācijām un tipu aliasiem, kas tiek referēti caur moduļiem un darba telpu:

- Tiek ģenerēti tikai tie tipi, kas faktiski ir sasniedzami no saskarnes; iekšējās privātās datu struktūras netiek atklātas priekšējai saskarnei.
- Vispārīgās struktūras tiek monomorfizētas atbilstoši saskarnes tipa argumentiem; tipu aliasi tiek caurspīdīgi atrisināti.
- Lauku līmeņa izlaišanas un konstantes noklusējuma atribūti tiek sinhronizēti; ja noklusējuma vērtība satur sarežģītu izteiksmi, kuru nevar novērtēt statiskajā pusē, tiek ziņots par kļūdu skenēšanas laikā.
- Veselo skaitļu tipiem, kuriem nepieciešama pilna sešdesmit četru bitu precizitāte, --bigint-type kartē norādīto aliasi uz BigInt kodeku, lai izvairītos no precizitātes zuduma, ko izraisa pārlūka dubultās precizitātes peldošo komatu skaitļi.
- Ja sasniedzamam pielāgotam tipam trūk icode Encode vai Decode atvasinājums, skenēšanas fāzē tiek ziņots par kļūdu ar precīzu faila ceļu.

### JS artefaktu struktūra un komentāru pārraide

Ievērojot [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) statiskās kompilācijas stilu, priekšējās saskarnes koda ģenerēšana ir īstenota tīrā Rust valodā, bez atkarības no saimniekprogrammas Node vai Bun izpildlaika:

- Struktūras un kārbiņas saglabā savu kompaktu pozīcijas masīvu reprezentāciju; kompilācijas laikā atkārtoti izmantotie vietējie kombinatori tiek ekstrahēti kopīgajos _e.js un _d.js; tipi ar identisku vadotnes signatūru tiek automātiski pāreksportēti atkārtotai izmantošanai, ļaujot bundlerim pēc pieprasījuma veikt koka apgriešanu.
- Kopā ar katru struktūru tiek ģenerēts lauku indeksu konstante objekts, kas atbalsta gan masīvu dekonstrukciju, gan lauku piekļuvi pēc nosaukuma, izmantojot indeksa konstantes, bez objekta ietīšanas pārslodzes.
- Enumerācijas bez datu slodzes ģenerē nosauktu veselo skaitļu konstantu objektus; enumerācijas ar datu slodzi ģenerē diferencētus kārbiņu apvienojumus; uzņēmējdarbības kļūdu enumerācijas un struktūras automātiski tiek piesaistītas atbilstošā izsaukuma kļūdu dekodētājam.
- Katrs saskarnes fails importē pamata izsaukšanas primitīvus no ./_.js, automātiski piesaistot funkcijas ID, ievades kodētāju, izvades dekodētāju un kļūdu dekodētāju.
- Tas arī sinhroni ģenerē pilnīgus .d.ts deklarāciju failus, izmantojot TypeScript nosauktos tulpus, lai saglabātu visus lauku nosaukumus, lauku indeksu konstantu tipus un enum variantu definīcijas.
- Izvelk dokumentācijas komentārus no Rust avota koda un automātiski tos nodod funkcijām, parametriem, struktūrām, laukiem un enum variantiem ģenerētajos .js un .d.ts failos.

## Frontend ergonomika

### Darbības laika konfigurācija

Frontend darbības laika vide ./_.js eksportē State, StatusError un šādus vides konfigurācijas pieslēgumus:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Iestatiet API bāzes adresi vai maršruta prefiksu
setBase('/api')

// Pēc izvēles: pielāgojiet partijas limitu (pēc noklusējuma: līdz 64 elementiem un 256 KiB uz partiju).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Reģistrējiet asinhrono CAPTCHA uznirstošā logika; katrs izraisītājs to izsauc atsevišķi, neapvienojot
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Reģistrējiet globālu statusa koda pieslēgumu; atgrieztā vērtība var tikt izmantota abonementa atcelšanai.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Biznesa izsaukumi un automātiskā partiju apstrāde

Ģenerētās frontend funkcijas darbojas identiski parastām asinhronām funkcijām; darbības laiks uztur gaidīto rindu katram maršrutam un atbalsta signāla un galviņu nodošanu ar neobligātu beigās esošo parametru:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Izsaukumi uz to pašu maršrutu tajā pašā notikumu ciklā tiek automātiski apvienoti vienā PUT pieprasījumā ar mikrouzdevumiem
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Lau
const [uid, name] = user
console.log(uid, name, user[User.name])

// Stingri tipizēti biznesa kļūdas tiek automātiski atšifrētas un pēc tam izmestas
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Nepareiza parole')
  }
}

// Serverpuses straumēšanas atgriešanas funkcijas atgriež AsyncIterable un atbalsta aktīvu pārtraukšanu, izmantojot AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Partiju un tiešās nosūtīšanas noteikumi:

- Unārie izsaukumi uz to pašu maršrutu tiek iekārtoti rindā, un pirmajam elementam tiek ieplānots mikrouzdevums, lai iztukšotu rindu masveidā; kad rindas elementu skaits vai kodēto baitu skaits sasniedz ierobežojumu, partija tiek nekavējoties nosūtīta.
- Atkārtotie izsaukumi ar captcha galvenes c, pārmērīgi lieli ielādi, kas pārsniedz vienas partijas baitu slieksni, un servera puses straumēšanas izsaukumi automātiski apiet partijas rindu un izdod neatkarīgus PUT pieprasījumus, novēršot frontaendes straumēšanas pieprasījuma atcelšanu, kas neapzināti saīsinātu īsos izsaukumus tajā pašā partijā.

## Dinamiskā sertifikātu kešatmiņa

Daudzdomēnu TLS un QUIC scenārijiem nodrošina sertifikātu ielādes saskarni un vienskodola bez bloķēšanas kešatmiņu:

- Atdalīta glabāšanas pielāgošana: hio_cert_trait::CertLoader neprasa Send saistību, tāpēc pamatā esošais slānis var tieši turēt pavedienu lokālu savienojumu pulku; load pieņem neobligu SNI (atgriež CertScope::Default, ja SNI nav) un atbalsta Exact un Wildcard apskatā.
- Vienlaicīga apvienošana un izraidīšana: hio_cert::CertStore tiek koplietota ar kodolam paredzētu Rc; vienlaicīgas aukstās ielādes vienam un tam pašam domēnam tiek apvienotas vienā augšupējā ielādē ar laika limitu kontroli; atbalsta S3-FIFO un LRU izraidīšanas politiku, negatīvo kešatmiņu tukšiem rezultātiem un kļūdām, kā arī fona periodisku tīrīšanu.
- Droša noņemšana pēc derīguma termiņa: kad tiek konstatēts derīguma termiņu pārsniedzis sertifikāts, CertLoader::remove tiek nodots ExpiredCert, kas satur lapas sertifikāta SHA-256 pirkstu nospiedumu, novēršot nejaušu jauni izsniegta sertifikāta dzēšanu vienlaicīgas atjaunināšanas laikā.
- Starpprotokolu atkārtota izmantošana: tas pats CertStore ģenerē un kešatmiņā glabā TCP un QUIC servera konfigurācijas, izmantojot resolve_tcp un resolve_quic atbilstoši konfigurētajiem ALPN sarakstiem, un īsteno SniResolve saskarni tiešai integrācijai ar TLS rokāsdošanas procesu.

## Gluda izslēgšana un atkārtota palaišana bez pārtraukumiem

### Izslēgšanas signāli un savienojumu iztukšošana

Serveris uzrauga pārtraukuma un izbeigšanas signālus, izmantojot hio_signal::ShutdownFlag (Server::with_shutdown_flag vai fasādi Server::with_ctrl_c):

- Saņemot signālu, nekavējoties pārtrauc pieņemt jaunus savienojumus, modina un aizver neaktīvus ilgstošus savienojumus; vienlaikus nosūta GOAWAY rāmjus aktīviem HTTP/2 un HTTP/3 savienojumiem, informējot klientus par pāreju uz citu savienojumu.
- Gaida, līdz izpildes laikā esošie pieprasījumi un aktīvās plūsmas dabiski pabeidzas drain_timeout logā, pēc tam gludi atgūst atlikušos savienojumus un izbeidz procesu, beidzoties laikam.

### Linux karstā atkārtota palaišana un systemd integrācija

Targetējot Linux ar kodolam neatkarīgu notikumu cilpas arhitektūru, hio_restart un hio_quic_dcid kopā nodrošina karsto atkārtoto palaišanu bez paksešu zudumiem:

- Kerņa līmeņa trafika sadalīšana un TCP migrācija: katrs darbinieku kodols klausās uz porta, izmantojot SO_REUSEPORT; Linux vidē KernelRouter izveido kopīgu karti un pievieno BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Kad jaunā instancē ir gatava, active_gen ģenerācija tiek pārslēgta, lai jaunie savienojumi tiktu maršrutēti uz jauno procesu, savukārt net.ipv4.tcp_migrate_req migrē saskaņošanas savienojumus, kurus vēl nav saņēmis accept.
- DCID balstīta QUIC maršrutēšana: QUIC serveris iekodē maģisko versiju, ģenerācijas numuru un darbinieku kodola ID mērķa savienojuma identifikatorā DCIDRoute. Pāreja periodā eBPF programma maršrutē garo galviņu saskaņošanas pakotnes uz jauno ģenerāciju, bet īso galviņu datu pakotnes, kas nes veco ģenerāciju, atpakaļ uz atbilstošo vecā procesa kodolu, kas sadarbojas, izsūtot HTTP/3 GOAWAY, lai vadītu klienta migrāciju.
- systemd koordinācijas plūsma: pakalpojuma vienība izm
- Attīstības mašīnas un ierobežotas vides rezerves risinājums: macOS vidē vai vidēs, kurās trūkst CAP_BPF / CAP_NET_ADMIN privilēģiju, sistēma automātiski pāriet uz dzirdēšanas faila desriptora nodošanu caur Unix domēna ligzdas SCM_RIGHTS (handoff_listener) un pabeidz savienojumu iztukšošanu, izmantojot GOAWAY.

## Šīs darba telpas izveide

Moduļi ir atkarīgi no izpildlaika, izmantojot `path` prasību blakus reģistra `version` prasībai, tāpēc [hio](https://atomgit.com/net3/hio) izrakstam jāatrodas blakus šai repozitorijai. Komanda `cargo publish` noņem ceļu un saglabā versijas prasību, tāpēc lokālā struktūra nemaina izlaidi.
