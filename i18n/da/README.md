# hio_api

Et samlet rammeværk til HTTP (HTTP/1.1, HTTP/2, HTTP/3), dynamisk certifikatcaching og streamingbaseret batchbehandling, bygget på hio's trådlokale asynkrone runtime og [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kolonnebaseret binær kodek.

Alle RPC-anmodninger bruger PUT ensartet; input, output og forretningsfejl kodes alle med icode. En enkelt anmodning understøtter multipleksede samtidige kald og server-side streaming-push, og en inkrementel enum samt en browser-side kaldemodul auto-genereres via ren konventionsbaseret scanning uden makroer.

## Designmål

- Enhedlig multi-protokol-server: HTTP/1.1 leveres som standard, mens TLS, HTTP/2 (fuldt egenudviklet QUIC) og HTTP/3 aktiveres efter behov via features og eksponerer en ensartet abstraktion for routing og streaming-respons.
- Trådlokal låsefri arkitektur: Arver hio's model med eksklusiv event-loop pr. kerne; hot paths introducerer ingen låse på tværs af kerner, atomare operationer eller dynamisk dispatch-boxing, og middleware-kæden monomorfiseres ved kompilering.
- Grupperet batchbehandling og multiplekseret streaming: Understøtter montering af uafhængig middleware på ruter. Samtidige kald til samme rute pakkes i én PUT; serveren udfører dem samtidigt og skriver tilbage i færdiggørelsesrækkefølge via eksplicit rammeafgrænset streaming, mens den også understøtter kontinuerlige server-side pushes for et enkelt kald.
- Write-head-barrieremekanisme: Kodegeneratoren scanner interfacesignaturer ved kompilering for SetCookie eller SetHeader og genererer RpcHandler::writes_head. Serveren udskyder flush af responsheaders, indtil alle write-head-kald er fuldført, hvorefter den sammenfører headers og genoptager streaming-output.
- Låsefri dynamisk certifikatcache på én kerne: indlæser efter behov via SNI og samler samtidige anmodninger, understøtter wildcard-deling og callbacks ved udløb. Samme cacheinstans udsteder henholdsvis TCP- og QUIC-serverkonfigurationer baseret på ALPN.
- Ren konventionsbaseret kodegenerering uden makroer: Bruger Rust-syntaksanalyse til at scanne konventionskataloget og offentlige async-funktioner, vedligeholder inkrementelt en funktionsenum med ID'er, der aldrig genbruges, samt en dispatcher, og genererer efter behov træshakebare JS-moduler og fulde typeerklæringer, der stemmer overens med [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Problemfri automatisk batchbehandling og CAPTCHA-genforsøg: Browser-runtime'en samler automatisk mikroopgaver pr. rute; server-side streamingkald sendes uafhængigt og understøtter annullering. Når en CAPTCHA-statuskode udløses, slås pop-ups ikke sammen—hvert kald genforsøges individuelt med legitimationsoplysninger returneret via forespørgselsoverskrifter.
- Nul-afbrydelsesgenstart og elegant nedlukning: integrerer et ShutdownFlag-signal til dræning og leverer en hot-restart-strøm uden pakketab på Linux i samspil med systemd, som dækker TCP-migrering og QUIC-routning på kernalniveau baseret på DCID-kodning.

## Modulstruktur

Dette arbejdsmiljø indeholder kun RPC-suiten på overordnet niveau:

- core (hio_api_core): Den icode-baserede kerne til streaming-batchbehandling, som definerer eksplicit responsindramning, State-statuskoder, Ctx-forespørgselssammenhæng og egenskabsadgang, ekstraktor-cache pr. batch, RpcHandler::writes_head-skrivebarrieren samt StreamTx.
- cookie (hio_api_cookie): Middleware til enhedscookies og DeviceId-ekstraktor; en enkelt i Cookie bærer en identifikator med fast længde samt udstedelsesdato.
- captcha (hio_api_captcha): Ekstraktor til legitimationsoplysninger ved CAPTCHA-genforsøg, som afkoder den ubeskyttede base64url i c-overskriften.
- gen (hio_api_gen / hio-api-gen): et CLI-værktøj til scanning af Rust-syntaks og kodegenerering, der analyserer argumenter via clap_args og producerer en inkrementelt stabil Func-enum, en server-side-dispatcher, frontend-codec-moduler samt typeerklæringer.
- js: Browser-side-runtime'en _.js, som leverer en mikroopgavebaseret automatisk sammenflettende batchkø, streaming-frameanalyse, uafhængige CAPTCHA-genforsøg samt statuskodehooks.

## Backend-ergonomi

### Ren konvention, grænsefladedefinition uden makroer

I overensstemmelse med mappekonventionerne i [hpc](https://github.com/i18n-site/hpc) scannes offentlige undermoduler under roden, og de svarer til rutegrupper; offentlige async-funktioner i et undermodul eksponeres direkte som grænseflader uden behov for procedurale makroannoteringer på forretningsfunktioner.

Eksempelvis ser mappestrukturen således ud:

- pub mod pub_api i api/mod.rs eksponeres som routingmodulet gen::pub_api
- pub async fn signin i api/auth.rs eksponeres som en grænseflade under den gruppe.

Parametre klassificeres automatisk efter type under syntaksanalysen:

- Frameworks grundelementer og håndtag, herunder &Ctx, SetCookie, SetHeader og StreamTx, medtages ikke i frontend-parameterlisten.
- Ekstraktorer deklareres ensartet via Ext, f.eks. Ext(user): Ext<AuthUser>; forretningstyper anvender fulde stier, f.eks. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, som automatisk ekstraheres af serverkonteksten.
- Alle resterende parametre kortlægges til frontend-anropets argumenter i deklarationsorden, og hele nyttelasten overføres som icode.

Eksempel på en forretningsfunktion:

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

// Unært anrop: udelad den anden generiske parameter, når der ikke kræves en brugerdefineret fejltype.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Brugerdefinerede ekstraktorer og stærkt typede forretningsfejl.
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

// Skriv-overskriftsgrænseflade: markeres som true i de genererede writes_head, når signaturen omfatter SetCookie eller SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Returnerer en CAPTCHA-statuskode med en valgfri udfordringsnyttelast.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Forretningsfejl konverteres automatisk til stærkt typede fejlrammer via ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server-side streaming-push: udsend kontinuerligt poster via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Når klienten afbryder forbindelsen, returnerer send en fejl; afslut straks og frigiv den overordnede opgave.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorer og indersats-cache

Samtidige anrop i samme batch deler anropskonteksten Ctx. Når en brugerdefineret ekstraktor implementerer Extract, cachés den via TypeId i den trådlokale kontekst inden for den batch, hvilket forhindrer flere samtidige underanrop i unødigt at forespørge loginstatus eller databasen.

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
      // Afbryd det aktuelle underkald direkte med en rammestatuskode.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Skrive-overskriftsbarriere og samtidig udførelse

HTTP-svaroverskrifter skal sendes før den første kropspakke; ellers kan serveren ikke længere udsende Set-Cookie.

Kodegeneratoren producerer RpcHandler::writes_head(&self, func_id: u32) -> bool baseret på forretningsfunktioners signaturer; serveren skifter udskrivningsmodus afhængigt af, om batchen indeholder skrive-overskriftskald:

- For en normal batch uden skrive-overskriftsgrænseflader tømmer det yderste middleware HTTP-svaroverskrifterne umiddelbart efter at have skrevet dem; underkald udføres samtidigt og skriver rammer tilbage i færdiggørelsesorden.
- Når batchen indeholder skrive-overskriftsgrænseflader startes alle underkald stadig samtidigt, men tømning af HTTP-svaroverskrifter udsættes, indtil alle skrive-overskriftskald er afsluttet; rammer fra tidligere afsluttede normale kald placeres i en hukommelsesbuffer. Når det sidste skrive-overskriftskald afsluttes eller afbrydes tidligt, slås svaroverskrifterne sammen og sendes straks, bufferten tømmes, og direkte streamingudskrivning genoptages.

### Ruteafvikling, middleware og opstart

Ruteafviklingen bruger kædebaseret generisk samling, som understøtter sameksistens af almindelige HTTP-ruter og grupperede batchbehandlingsruter; alle ruter og middleware monomorfiseres ved kompilering uden dynamisk dispatch-overhead. Lagene pakkes fra indre til ydre i registreringsrækkefølge; senere registrerede lag befinder sig på ydersiden og modtager anmodninger først.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Offentlig gruppe: monter enhedsidentifikator-Cookie-middleware
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Godkendelsesgruppe: tilføj eventuelt uafhængigt middleware før sammensmeltning med hovedruten
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Almindelig HTTP-rute.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Fælles ydre middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Cross-origin enhedscookies kræver, at legitimationsoplysninger explicit er aktiveret
        .with_credential(true)
        // Captcha-forsøgs-hovedet kræver eksplicit tilladelseliste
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

Den underliggende hio_srv::Server tilbyder driver-eksplicitte indgangspunkter Server::on(core, addr) og Server::with_listener(listener); når h3-funktionen er aktiveret, tillader with_alt_svc og serve_h3(app, h3_cfg) samtidig betjening af HTTP/1.1, HTTP/2 og HTTP/3 på samme port, idet de deler samme routing, middleware og nedlukningsflag.

### Middleware og forespørgselshjælpemidler

Destilleret fra [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) og [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) til trådlokale middleware og ekstraktører. Device Cookies leveres af `hio_api_cookie`, generelle HTTP-middleware af `hio_srv_mw`, og captcha-legitimationsoplysninger af `hio_api_captcha`:

- CookieI: anvender én enkelt i-cookie, hvis værdi er et seksten-byte enhedsidentifikator plus en fast firetegnets udstedelsesdato; hvis den mangler eller er ugyldigt formateret, genereres tilfældige bytes og leveres base64url-kodet med attributterne HttpOnly, Secure, Path=/, Partitioned og en maksimal udløbsdato på fire hundrede dage.
- Auto-fornyelse: når udstedelsesdatoen overstiger det standardmæssige fornyelsesinterval på ca. 12 dage eller ligger i fremtiden, udstedes den samme i på ny med en opdateret udstedelsesdato; der skrives intet svarhoved for forespørgsler inden for intervallet. Edge-proxyer anvender de første 22 tegn som en stabil routingnøgle.
- Domejneretning: standardværdien er CookieDomain::AUTO_TLD, som udtrækker den efterfølgende offentlige suffiksetiket fra forespørgselens Host (justerbar via with_tld_level); CookieDomain::fixed for et angivet fast domæne og CookieDomain::HOST_ONLY for at begrænse til den aktuelle Host understøttes også.
- RealIp: Proxyhoveder tillidsregnes ikke som standard; efter at have kaldt .trusted() bestemmes klientens reelle adresse i prioriteringsrækkefølgen CF-Connecting-IP, X-Real-IP, X-Forwarded-For, med fald tilbage til peer-forbindelsesadressen, hvis intet hoved matcher eller tillid ikke er aktiveret.
- CaptchaToken: læser den base64url-kodede captcha-legitimationsoplysning fra retry-hovedet c og injicerer den i konteksten til API-verifikation.
- Cors: understøtter CorsOrigin::Any, CorsOrigin::Echo og CorsOrigin::Fixed; fanger automatisk OPTIONS-preflight-anmodninger op og returnerer 204; som standard tillades kun content-type, og captcha-headeren føjes via allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: validerer grænsen for anmodningens body i antal bytes på middleware-niveau og returnerer 413 Payload Too Large, når grænsen overskrides.
- TraceLog: når den tilhørende Info-logtarget er aktiveret, registreres hver anmodnings metode, sti, statuskode, peer-adresse og varighed i mikrosekunder.

## Wire-protokol og statuskoder

### Indramning af anmodninger og svar

Anmodningsmetoden er fastsat til PUT; body'en er en enkelt icode-kodet CallLi:

- id_li: en liste over sekvensnumre for kald; sekvensnumrene er unikke inden for den samme batch.
- func_li: Liste over funktionsenumordinaler
- arg_li: Liste over icode-kodede byte-payloads for de tilhørende argumenter

Svaret returnerer HTTP 200 ved hjælp af eksplicit længdebaseret indramning i HTTP/1.1 Transfer-Encoding: chunked eller DATA-streamen i HTTP/2 og HTTP/3; parsningen er uafhængig af transportlagets segmenteringsgrænser:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Inden for den samme batch skrives forskellige call_ids tilbage i faktisk færdiggørelsesorden; en server-side streaming-endpoint udsender flere efterfølgende StreamItem-rammer for det samme call_id, efterfulgt af en StreamEnd- eller fejlramme. Når call_id er 0, angiver det en fejl på batchniveau såsom fejl under afkodning, tælleroverløb eller overskridelse af størrelsesgrænsen.

### Definitioner af statuskoder

Den underliggende repræsentation bruger u8 til individuelle kaldstatusser; frameworket reserverer følgende semantik:

- Ok: Unært kald lykkedes; payload er icode-byterne for returværdien
- StreamItem: Et enkelt streamingdataelement; payload er icode-byterne for elementtypen
- StreamEnd: Streaming afsluttet normalt; payload er tom
- Err: Fejl på forretningsniveau returneres; payload er icode-byterne for endpoint-fejltypen
- Captcha: Menneskelig verifikation kræves; payload er valgfri captcha-udfordringsdata
- NeedSignin: Ikke logget ind eller sessionen er udløbet
- NoPermission: Utilstrækkelige rettigheder
- RateLimit: Ratebegrænsning udløst
- MissFunc: Funktionsordinal ikke fundet eller taget ud af drift
- ArgsInvalid: fejl under afkodning af anmodningens body, inputargumenter eller captcha-anmodningsheader.
- BatchLimit: Antallet af kald eller payload-størrelsen pr. batch har overskredet grænsen
- Internal: Uventet intern serverfejl
- MiddlewareErr: Middleware afviste eller mislykkedes under udførelse

### Captcha-retry-mekanisme

Når flere samtidige underkaldninger udløser Captcha samtidig, samler frontenden ikke captcha-opkaldene; i stedet kalder den uafhængigt den brugerregistrerede asynkrone captcha-funktion for hver call_id og sender derefter igen en enkelt PUT-anmodning med base64url-godkendelsesoplysninger i HTTP-anmodningshovedet `c` direkte til serveren.

## Kodegenerering og inkrementel udvikling

### Scanning og CLI-argumenter

CLI-værktøjet analyserer argumenter via clap_args og scanner offentlige moduler og funktioner i en angivet kilde-mappe:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Positionsargument: sti til Rust-API kilde-mappen (indeholder mod.rs eller lib.rs).
- --rs: Uddatamappe for genererede Rust-enumme, rutebindinger og dispatcheren
- --js: Uddatamappe for genererede frontend-codecs, endpointfunktioner og typeerklæringer
- --runtime: Importsti til frontend-runtime i den genererede kode; standardværdi: ./_.js
- --icode-pkg: import-pakkenavnet for icode-baseruntime i den genererede kode; standardværdi: @i18n.site/icode.
- --bigint-type: kortlægger en angivet typealias til BigInt-codec (u64n eller i64n); understøtter kommaadskilte værdier eller gentagne flag.

### Inkrementelt stabile enumme og generering af argumentstrukturer

Hver scanning læser først de eksisterende genererede filer og justerer nummereringen efter funktionens fulde navn; nye funktioner modtager det næste sekventielle nummer, slettede funktioner bevarer deres nummer som en kommentar-pladsholder, der aldrig genbruges, og en genoprettet funktion med samme navn fortsætter med at bruge sit oprindelige nummer, hvilket sikrer protokolkompatibilitet tværs gennem versioner under gråudrulninger og hurtige genstarter:

```rust
// IKKE REDIGÉR, GENERET AF hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

For forretningsfunktionsargumenter (undtagen frameworkparametre) gælder følgende regler automatisk:

- Nul forretningsargumenter: send et tomt payload direkte; der genereres ingen struktur.
- Et enkelt forretningsargument, der allerede er en brugerdefineret struktur: genbrug strukturen direkte.
- Enkelte skalar-, container- eller enum-inputparametre samt funktioner med flere parametre syntetiserer automatisk en skjult inputstruktur i den genererede fil for at bære icode-metadata og sluttende annoteringer, hvilket gør det nemt senere at tilføje valgfrie parametre i slutningen uden at bryde kompatibiliteten med ældre klienter.
- Hvis en forretningsfunktion accepterer argumenter som &str eller &[u8], bærer den genererede argumentstruktur automatisk livstidsparametre og låner fra forespørgselsbufferen med nul-kopi-dekodning; efterfølgende sammenhængende Option-parametre annoteres automatisk med icode-standardværdimarkører.

### Sporing og validering af type-nåbarhed

Scanneren starter fra de rodgrænsefladetyper, som hver rute eksponerer, og sporer nedad gennem argumenter, returværdier, StreamTx-elementer og forretningsfejl for at spore brugerdefinerede strukturer, enum'er og typepseudonymer, der refereres på tværs af moduler og arbejdsområdet:

- Kun typer, der faktisk er nåbare fra grænsefladen, genereres; interne private datastrukturer eksponeres ikke for frontend.
- Generiske strukturer monomorfiseres pr. grænsefladetypeargumenter; typepseudonymer opløses gennemsigtigt.
- Feltlevel-spring-over og konstante standardværdi-attributter synkroniseres; hvis en standardværdi indeholder et komplekst udtryk, der ikke kan evalueres på den statiske side, rapporteres en scan-tidspunkt-fejl.
- For heltalstyper, der kræver fuld 64-bit-præcision, kortlægger --bigint-type et angivet pseudonym til BigInt-kodeken for at undgå præcisionstab fra browsers dobbeltpræcisionsfloats.
- Hvis en nåbar brugerdefineret type mangler icode Encode- eller Decode-afledningen, rapporterer scanfasen en fejl med den præcise filsti.

### JS-artefaktstruktur og kommentargennemførsel

I overensstemmelse med den statiske kompileringstilgang i [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) implementeres frontend-kodegenerering i ren Rust uden afhængighed af en værtende Node- eller Bun-runtime:

- Strukturer og tupler bevarer deres kompakte positionbaserede arrayrepræsentation; ved kompilering ekstraheres gentagne gange anvendte native kombinatorer til fælles _e.js og _d.js; typer med samme wire-signatur reeksporteres automatisk til genbrug, hvilket muliggør træskrækning af bundleren efter behov.
- Et konstant feltindeksobjekt genereres synkront med hver struktur, hvilket understøtter både arraydestrukturing og navnebaseret feltadgang via indekskonstanter uden omkostninger ved objektpakning.
- Enum'er uden payload genererer navngivne heltalskonstantobjekter; enum'er med payload genererer diskriminerede tupleunioner; forretningsfejl-enum'er og -strukturer binderes automatisk til fejldekoderen for det tilsvarende kald.
- Hver grænsefladefil importerer de grundlæggende indkaldelsesprimitiver fra ./_.js og binder automatisk funktions-ID, inputkodning, outputafkodning og fejlafkodning.
- Den genererer også synkront komplette .d.ts-deklarationsfiler ved hjælp af TypeScript-navngivne tupler for at bevare alle feltnavne, konstanttyper for feltindekser samt definitioner af enum-varianter.
- Ekstraherer dokumentationskommentarer fra Rust-kildekode og videresender dem automatisk til funktioner, parametre, strukturer, felter og enum-varianter i de genererede .js- og .d.ts-filer.

## Ergonomi for frontend

### Kørtidskonfiguration

Frontend-kørtiden ./_.js eksporterer State, StatusError og følgende hookfunktioner til miljøkonfiguration:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Angiv API'ets baseadresse eller rutepræfiks
setBase('/api')

// Valgfrit: justér batchgrænsen (standard: op til 64 elementer og 256 KiB pr. batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registrér asynkron logik til visning af CAPTCHA-popup; hver udløsning aktiverer den separat uden sammenlægning
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registrér et globalt hook for statuskoder; returværdien kan bruges til at framelde sig.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Forretningskald og automatisk batchning

Genererede frontend-funktioner fungerer identisk med almindelige asynkrone funktioner; kørtiden opretholder en ventende kø pr. rute og understøtter overførsel af signal og headers via en valgfri efterfølgende parameter:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Kald til samme rute inden for samme event loop sammenlægges automatisk til ét enkelt PUT-kald via mikroopgaver
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Felter kan tilgås via destrukturering eller strukturspecifikke indekskonstanter uden yderligere indpakningsobjekter
const [uid, name] = user
console.log(uid, name, user[User.name])

// Stærkt typede forretningsfejl afkodes automatisk og kastes derefter
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Forkert adgangskode')
  }
}

// Server-side streaming-pushes returnerer en AsyncIterable og understøtter aktiv annullering via AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Regler for batchning og direkte afsendelse:

- Unære kald til samme rute køes op, og en mikroopgave planlægges for det første element for at tømme køen samlet; når antallet af køelementer eller antal kodede bytes når grænsen, afsendes batchen straks.
- Genkaldelser, der medbringer captcha-headeren c, overdimensionerede nyttelaster, der overskrider bytegrænsen for en enkeltbatch, samt server-side streamingkald omgår automatisk batchkøen og udsteder uafhængige PUT-anmodninger, hvilket forhindrer, at en frontend-afbrydelse af et streamingkald utilsigtet afbryder korte kald i samme batch.

## Dynamisk certifikatcache

Til TLS- og QUIC-scenarier med flere domæner leveres en kontrakt til indlæsning af certifikater samt en single-core, låsfri cache:

- Frakoblet lageradaptering: hio_cert_trait::CertLoader kræver ikke en Send-begrænsning, så det underliggende lag kan direkte holde en trådlokal forbindelsespool; load accepterer en valgfri SNI (returnerer CertScope::Default, når SNI mangler) og understøtter Exact- og Wildcard-områder.
- Samtidig sammenfletning og udsættelse: hio_cert::CertStore deles via en per-core Rc; samtidige koldloads for samme domæne sammenflettes til én enkelt upstream-hentning med timeoutstyring; understøtter S3-FIFO- og LRU-udsættelsespolitikker, negativ caching for tomme resultater og fejl samt periodisk oprydning i baggrunden.
- Udløbsikker fjernelse: Når et udløbet certifikat registreres, overføres et ExpiredCert, der indeholder SHA-256-fingeraftrykket for bladcertifikatet, til CertLoader::remove, hvilket forhindrer utilsigtet sletning af et nyligt udstedt certifikat under samtidig fornyelse.
- Genbrug på tværs af protokoller: Samme CertStore genererer og cachelagrer TCP- og QUIC-serverkonfigurationer via resolve_tcp og resolve_quic i henhold til de konfigurerede ALPN-lister, og implementerer SniResolve-grænsefladen til direkte integration med TLS-håndtrykket.

## Skånsom nedlukning og nulinterruptionsgenstarter

### Nedlukningssignaler og forbindelsesafstrømning

Serveren overvåger afbrydelses- og termineringssignaler via hio_signal::ShutdownFlag (Server::with_shutdown_flag eller facaden Server::with_ctrl_c):

- Ved modtagelse af signalet stoppes umiddelbart modtagelsen af nye forbindelser, og inaktive langvarige forbindelser vækkes og lukkes; samtidig sendes GOAWAY-rammer til aktive HTTP/2- og HTTP/3-forbindelser for at meddele klienterne, at de skal migrere.
- Vent, til igangværende anmodninger og aktive strømme afsluttes naturligt inden for drain_timeout-vinduet, og genvind derefter skånsomt de resterende forbindelser, og afslut processen ved timeout.

### Linux-hotstart og systemd-integration

Med fokus på en Linux-arkitektur med per-core uafhængige event-loop arbejder hio_restart og hio_quic_dcid sammen om at opnå hotstart uden tab af pakker:

- Kernelniveau-trafikdeling og TCP-migrering: hver arbejdskerne lytter på porten via SO_REUSEPORT; på Linux opretter KernelRouter et delt kort og knytter et BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Når den nye instans er klar, skiftes generationen active_gen for at dirigere nye forbindelser til den nye proces, mens net.ipv4.tcp_migrate_req migrerer håndskyningsforbindelser, der endnu ikke er hentet via accept.
- DCID-baseret QUIC-routing: QUIC-serveren indkoder den magiske version, generationsnummeret og arbejdskernens ID i destinationsforbindelsesidentifikatoren DcidRoute. Under opgraderingsvinduet dirigerer eBPF-programmet håndskyningspakker med lang header til den nye generation og datapakker med kort header, der bærer den gamle generation, tilbage til den tilsvarende kerne i den gamle proces, som samarbejder ved at udstede HTTP/3 GOAWAY for at vejlede klientmigreringen.
- systemd-koordineringsforløb: tjenesteenheden bruger Type=notify-tilstand; SdNotify rapporterer Ready-, Reloading- og Stopping-tilstandene til systemd og overdrager BPF-kortets filbeskriver via en Unix-domænesokkel, før den meddeler den gamle instans at dræne forbindelserne.
- Fallback for udviklingsmaskine og begrænsede miljøer: på macOS eller i miljøer uden CAP_BPF-/CAP_NET_ADMIN-privilegier nedgraderer systemet automatisk til at overdrage den lyttende filbeskriver via en Unix-domænesokkel med SCM_RIGHTS (handoff_listener) og fuldfører dræning af forbindelser i samspil med GOAWAY.

## Bygning af dette arbejdsmiljø

Crates'ene afhænger af runtime-miljøet gennem et `path`-krav ved siden af et registry-`version`-krav, så en checkout af [hio](https://atomgit.com/net3/hio) skal ligge ved siden af dette repository. `cargo publish` fjerner stien og beholder versionskravet, så den lokale struktur ændrer ikke udgaven.
