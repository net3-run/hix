# hio_api

Et enhetlig rammeverk for HTTP (HTTP/1.1, HTTP/2, HTTP/3), dynamisk sertifikat-cache og strømmende batch-behandling, bygd på hios trådlokale asynkrone kjøremiljø og [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kolonnebasert binærkodek.

Alle RPC-forespørsler bruker PUT konsekvent; inndata, utdata og forretningsfeil kodes alle med icode. Én forespørsel støtter multiplekserte samtidige anrop og strømmende push fra serveren, mens en inkrementell enum og en kallingsmodul for nettleseren genereres automatisk via ren konvensjonsbasert, makrofri skanning.

## Designmål

- Enhetlig server for flere protokoller: HTTP/1.1 leveres som standard, mens TLS, HTTP/2 (med fullt egenutviklet QUIC) og HTTP/3 aktiveres ved behov via funksjonsflagg, og tilbyr en konsistent abstraksjon for routing og strømmende respons.
- Trådlokal, låsfri arkitektur: Arver hios modell med eksklusive hendelsesløkker per kjerne; kritiske kodeveier inneholder ingen låser mellom kjerner, atomære operasjoner eller dynamisk dispatch-boxing, og middleware-kjeden monomorfiseres ved kompilering.
- Gruppestabil batchbehandling og multipleksert strømming: Støtter montering av uavhengig middleware på ruter. Samtidige anrop til samme rute pakkes i én enkelt PUT; serveren utfører dem parallelt og skriver resultatene tilbake i ferdigstillelsesrekkefølge via eksplisitt rammeavgrenset strømming, samtidig som den støtter kontinuerlige strømmende push fra serveren for et enkelt anrop.
- Sperringsmekanisme for skrivehode: Kodegeneratoren skanner grensesnittsignaturer ved kompilering etter SetCookie eller SetHeader og genererer RpcHandler::writes_head. Serveren utsetter utskrivning av responsheaders til alle skrivehodeanrop er fullført, slår deretter sammen headerne og gjenopptar strømming av utdata.
- Låsfri dynamisk sertifikat-cache for én kjerne: Lases ved behov basert på SNI og slår sammen samtidige forespørsler, støtter deling av jokertegn og tilbakekall ved utløp. Den samme cache-instansen genererer henholdsvis TCP- og QUIC-serverkonfigurasjoner basert på ALPN.
- Konvensjonsbasert, makrofri kodegenerering: Bruker Rusts syntaksparsing til å skanne konvensjonskatalogen og offentlige asynkrone funksjoner, opprettholder inkrementelt en funksjonsenum med ID-er som aldri gjenbrukes samt en dispatcher, og genererer ved behov tree-shakable JS-moduler og fullstendige typeerklæringer i samsvar med [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Problemfri automatisk batchbehandling og CAPTCHA-omforsøk: Nettleser-runtime-en batcher mikrooppgaver automatisk per rute; server-side strømmeanrop sendes uavhengig og støtter avbrytelse. Når en CAPTCHA-statuskode utløses, slås ikke popup-vinduer sammen – hvert anrop prøves på nytt individuelt med legitimasjon som returneres via forespørselshoder.
- Null avbrudd ved omstart og elegant nedstengning: integrerer et ShutdownFlag-signal for avvikling og tilbyr en omstartsprosess med null pakketap på Linux i samordning med systemd, som dekker TCP-migrering og QUIC-ruting på kjernenivå basert på DCID-koding.

## Moduloppsett

Denne arbeidsomområdet inneholder bare RPC-suitten på øverste nivå:

- core (hio_api_core): Kjernen for strømmende batchbehandling basert på icode, som definerer eksplisitt responsramming, State-statuskoder, Ctx-forespørselskontekst og egenskapsadgang, ekstraktor-caching per batch, RpcHandler::writes_head-skrivehodereservasjonen og StreamTx.
- cookie (hio_api_cookie): Middleware for enhetsinformasjonskapsler og ekstraktor for DeviceId; én i-Cookie inneholder en identifikator med fast lengde og utstedelsesdato.
- captcha (hio_api_captcha): Ekstraktor for legitimasjon ved CAPTCHA-omforsøk, som avkoder den upadde base64url-kodingen i c-hodet.
- gen (hio_api_gen / hio-api-gen): et kommandolinjeverktøy for skanning av Rust-syntaks og kodegenerering som analyserer argumenter via clap_args og produserer en inkrementelt stabil Func-enum, en server-side-dispatcher, frontend-kodek-moduler og typeerklæringer.
- js: runtime-en på nettlesersiden, _.js, som tilbyr en mikrooppgavebasert, automatisk sammenføyd batchkø, analyse av strømmende rammeverk, uavhengig CAPTCHA-omforsøk og statuskodehaker.

## Ergonomi for backend

### Rent konvensjonsbasert grensesnittsdefinisjon uten makroer

I tråd med katalogkonvensjonene til [hpc](https://github.com/i18n-site/hpc) skannes offentlige undermoduler under roten og svarer til rutegrupper; offentlige async-funksjoner i en undermodul eksponeres direkte som grensesnitt uten at forretningsfunksjonene krever prosedyremakro-annotasjoner.

Eksempelvis er katalogkartleggingen som følger:

- pub mod pub_api i api/mod.rs eksponeres som rute-modulen gen::pub_api
- pub async fn signin i api/auth.rs eksponeres som et grensesnitt under den gruppen.

Parametere klassifiseres automatisk etter type under syntaksanalysen:

- Rammeverkprimitiver og håndtak, inkludert &Ctx, SetCookie, SetHeader og StreamTx, inngår ikke i frontend-parameterlisten.
- Ekstraktorer deklareres enhetlig via Ext, f.eks. Ext(user): Ext<AuthUser>; forretningsstyper bruker fullstendige stier, f.eks. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, som automatisk ekstraheres av serverkonteksten.
- Alle gjenværende parametere mappes til frontend-anropsargumenter i deklarasjonsrekkefølge, og hele nyttelasten overføres som icode.

Eksempel på forretningsfunksjon:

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

// Unært anrop: utelat den andre generiske parameteren når ingen egendefinert feiltype er nødvendig.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Egendefinerte ekstraktorer og sterkt typede forretningsfeil.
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

// Skrivehodegrensesnitt: markeres som sant i den genererte writes_head når signaturen inneholder SetCookie eller SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Returnerer en CAPTCHA-statuskode med en valgfri utfordringsnyttelast.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Forretningsfeil konverteres automatisk til sterkt typede feilrammer via ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server-side strømming: sender kontinuerlig poster via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Når klienten kobles fra, returnerer send en feil; avslutt umiddelbart og frigjør oppstrømsoppgaven.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorer og intra-batch-hurtigbuffer

Samtidige anrop i samme batch deler forespørselskonteksten Ctx. Når en egendefinert ekstraktor implementerer Extract, lagres den i hurtigbufferen etter TypeId i den trådlagrede konteksten innenfor den batchen, slik at flere samtidige underanrop unngår å hente innloggingsstatus eller databasen unødvendig.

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
      // Avbryt det aktuelle underkallet direkte med en statuskode fra rammeverket.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Skrive-headerbarriere og samtidig kjøring

HTTP-responshodene må sendes før den første kroppsbolken; ellers kan serveren ikke lenger sende Set-Cookie.

Kodegeneratoren produserer RpcHandler::writes_head(&self, func_id: u32) -> bool basert på signaturene til forretningsfunksjonene; serveren bytter utdatamodus avhengig av om batchen inneholder write-head-kall:

- For en vanlig batch uten write-head-grensesnitt tømmer det ytterste mellomvaret HTTP-responshodene umiddelbart etter at de er skrevet; underkallene kjøres samtidig og skriver rammer tilbake i fullføringsrekkefølge.
- Når batchen inneholder write-head-grensesnitt, startes alle underkallene fortsatt samtidig, men tømmingen av HTTP-responshodene utsettes til alle write-head-kallene er fullført; rammer fra tidligere fullførte normale kall mellomlagres i en minnebuffer. Når det siste write-head-kallet fullføres eller avsluttes tidlig, slås responshodene sammen og sendes umiddelbart, bufferen tømmes, og direkte strømming av utdata gjenopptas.

### Ruting, mellomvare og oppstart

Ruting bruker kjedebasert generisk sammensetting og støtter sameksistens av vanlige HTTP-ruter og grupperte batchbehandlingsruter; alle ruter og mellomvarer monomorfiseres ved kompilering uten overhead fra dynamisk dispatch. Lagene pakkes fra innerst til ytterst i registreringsrekkefølge; lag som registreres senere, ligger ytterst og mottar forespørsler først.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Offentlig gruppe: monter mellomvaren for enhetsidentifikasjons-Cookie
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Autentiseringsgruppe: legg eventuelt til uavhengig mellomvare før sammenslåing med hovedruten
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Vanlig HTTP-rute.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Felles ytre mellomvare.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Informasjonskapsler for enheter fra andre opphavskilder krever at legitimasjon uttrykkelig aktiveres
        .with_credential(true)
        // Hodefeltet for gjenforsøk av captcha krever uttrykkelig tillatelse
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

Den underliggende hio_srv::Server gir drivereksplisitte inngangspunkter Server::on(core, addr) og Server::with_listener(listener); når h3-funksjonen er aktivert, lar with_alt_svc og serve_h3(app, h3_cfg) levere HTTP/1.1, HTTP/2 og HTTP/3 på samme port samtidig, med samme ruting, mellomvare og nedstengningsflagg.

### Mellomvare og nyttige funksjoner for forespørsler

Destillert fra [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) og [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) til trådlokal mellomvare og ekstraktorer. Informasjonskapsler for enheter leveres av `hio_api_cookie`, generell HTTP-mellomvare av `hio_srv_mw`, og captcha-legitimasjon av `hio_api_captcha`:

- CookieI: bruker én enkelt i-informasjonskapsel der verdien er et sekstenbytes enhetsidentifikator pluss en fast firetegners utstedelsesdato; når den mangler eller er feilformet, genereres tilfeldige byte og leveres base64url-kodet, med attributtene HttpOnly, Secure, Path=/, Partitioned og en maksimal utløpstid på fire hundredager.
- Automatisk fornyelse: når utstedelsesdatoen overstiger standardfornyelsesintervallet på ~12 dager eller ligger i fremtiden, utstedes den samme i-kapselen på nytt med en oppdatert utstedelsesdato; det skrives ikke noe responshodefelt for forespørsler innenfor intervallet. Edge-proxyer bruker de første 22 tegnene som en stabil rutenøkkel.
- Domeneregel: standardverdien er CookieDomain::AUTO_TLD, som trekker ut det avsluttende offentlige suffikset fra forespørselens Host (kan justeres med with_tld_level); CookieDomain::fixed for et spesifisert fast domene og CookieDomain::HOST_ONLY for å begrense til gjeldende Host støttes også.
- RealIp: proxyhodefelt stoles ikke på som standard; etter at .trusted() er kalt, bestemmes klientens virkelige adresse i prioritetsrekkefølgen CF-Connecting-IP, X-Real-IP, X-Forwarded-For, med fall tilbake til peerens tilkoblingsadresse dersom ingen hodefelt matcher eller tillit ikke er aktivert.
- CaptchaToken: leser base64url-kodet captcha-legitimasjon fra gjenforsøkshodefeltet c og injiserer den i konteksten for API-verifisering.
- Cors: støtter CorsOrigin::Any, CorsOrigin::Echo og CorsOrigin::Fixed; fanger automatisk opp OPTIONS-preflight-forespørsler og returnerer 204; som standard tillates bare content-type, og captcha-headeren legges til via allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: validerer grensen for antall byte i forespørselsinnholdet på middleware-nivå og returnerer 413 Payload Too Large når grensen overskrides.
- TraceLog: når det tilhørende Info-loggformålet er aktivert, registreres metoden, banen, statuskoden, pekeradressen og varigheten i mikrosekunder for hver forespørsel.

## Wire-protokoll og statuskoder

### Innramming av forespørsler og svar

Forespørselsmetoden er fastsatt til PUT; innholdet er en enkelt icode-kodet CallLi:

- id_li: en liste over sekvensnumre for anrop; sekvensnumrene er unike innenfor samme batch.
- func_li: Liste over funksjonsenummer
- arg_li: Liste over icode-kodede byteinnhold for de tilhørende argumentene

Svaret returnerer HTTP 200 og bruker eksplisitt lengdebasert innramming i HTTP/1.1 Transfer-Encoding: chunked eller DATA-strømmen i HTTP/2 og HTTP/3; paringen er uavhengig av segmenteringsgrenser på transportlaget:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Innenfor samme batch skrivs ulike call_id-er tilbake i faktisk ferdigstillingsrekkefølge; et server-side strømmingsendepunkt sender flere påfølgende StreamItem-rammer for samme call_id, etterfulgt av en StreamEnd- eller feilramme. Når call_id er 0, indikerer det en feil på batchnivå, som feil ved dekoding, telleroverflyt eller overskridelse av størrelsesgrensen.

### Definisjoner av statuskoder

Den underliggende representasjonen bruker u8 for status for hvert enkelt anrop; rammeverket reserverer følgende semantikk:

- Ok: Unært anrop lyktes; innholdet er icode-byteene for returverdien
- StreamItem: Ett enkelt strømmingsdataelement; innholdet er icode-byteene for elementtypen
- StreamEnd: Strømmingen er fullført normalt; innholdet er tomt
- Err: Feil på forretningsnivå returneres; innholdet er icode-byteene for feiltypen ved endepunktet
- Captcha: Menneskelig verifisering kreves; innholdet er valgfrie captcha-utfordringsdata
- NeedSignin: Ikke logget inn eller økten har utløpt
- NoPermission: Utilstrekkelige tillatelser
- RateLimit: Hastighetsbegrensning utløst
- MissFunc: Funksjonsnummeret ble ikke funnet eller er tatt ut av drift
- ArgsInvalid: feil ved dekoding av forespørselsinnholdet, inndataargumentene eller captcha-forespørselsheaderen.
- BatchLimit: Antall anrop eller størrelsen på innholdet per batch overskred grensen
- Internal: Uventet intern serverfeil
- MiddlewareErr: Middleware avviste eller klarte ikke å utføre oppgaven

### Captcha-omforsøksmekanisme

Når flere samtidige underanrop utløser Captcha samtidig, slår frontenden ikke sammen Captcha-forespurslingene. I stedet anroper den den av brukeren registrerte asynkrone Captcha-funksjonen uavhengig for hver call_id, og sender deretter på nytt ett enkelt PUT-krav med base64url-legitimasjonen i HTTP-overskriften `c` direkte til serveren.

## Kodegenerering og inkrementell utvikling

### Skanning og kommandolinjeargumenter

Kommandolinjeverktøyet analyserer argumenter via clap_args og skanner offentlige moduler og funksjoner under en angitt kildekatalog:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Posisjonelt argument: sti til Rust-API-kildekatalogen (som inneholder mod.rs eller lib.rs).
- --rs: Utdatakatalog for genererte Rust-enumer, rutebindinger og dispatcheren
- --js: Utdatakatalog for genererte frontend-kodekser, endepunktfunksjoner og typeerklæringer
- --runtime: Importsti til frontend-runtimen i den genererte koden; standardverdi er ./_.js
- --icode-pkg: Importpakkenavnet for icode-basert runtime i den genererte koden; standardverdi er @i18n.site/icode.
- --bigint-type: Knyter en angitt typealias til BigInt-kodekset (u64n eller i64n); støtter kommaadskilte verdier eller gjentatte flagg.

### Inkrementelt stabile enumer og generering av argumentstrukturer

Hver skanning leser først de eksisterende genererte filene og justerer nummereringen etter funksjonens fullstendige navn. Nye funksjoner får neste sekvensielle nummer, slettede funksjoner beholder nummeret som en kommentarholder som aldri gjenbrukes, og en gjenopprettet funksjon med samme navn fortsetter å bruke sitt opprinnelige nummer. Dette sikrer protokollkompatibilitet mellom versjoner under gråutgivelser og hurtigstarter:

```rust
// IKKE ENDRE, GENERERT AV hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

For forretningsfunksjonsargumenter (med unntak av rammeverkparametere) gjelder følgende regler automatisk:

- Ingen forretningsargumenter: Send en tom nyttelast direkte; ingen struktur genereres.
- Et enkelt forretningsargument som allerede er en egendefinert struktur: Gjenbruk strukturen direkte.
- Enkelt skalarte, beholder- eller enum-inngangsparametre, samt funksjoner med flere parametere, syntetiserer automatisk en skjult inngangsstruktur i den genererte filen for å bære icode-metadata med avsluttende annotasjoner, noe som gjør det enkelt å legge til valgfrie parametere på slutten senere uten å bryte kompatibiliteten med eldre klienter
- Hvis en forretningsfunksjon godtar argumenter som &str eller &[u8], bærer den genererte argumentstrukturen automatisk levetidsparametere og låner fra forespørselsbufferen med nullkopi-dekoding; avsluttende konsekutive Option-parametere merkes automatisk med icode-markører for standardverdier.

### Sporing og validering av type-tilgjengelighet

Skanneren starter fra rotgrensesnitttypene som er eksponert av hver rute, og sporer nedover gjennom argumenter, returverdier, StreamTx-elementer og forretningsfeil for å spore brukerd definerte strukturer, enumerasjoner og typealiaser som refereres på tvers av moduler og arbeidsområdet:

- Kun typer som faktisk er tilgjengelige fra grensesnittet genereres; interne private datastrukturer eksponeres ikke for frontenden.
- Generiske strukturer monomorfiseres per grensesnitttypeargumenter; typealiaser løses transparent.
- Attributter for felt-nivå hopping og const-standardverdier synkroniseres; hvis en standardverdi inneholder et komplekst uttrykk som ikke kan evalueres på den statiske siden, rapporteres en feil ved skanning.
- For heltallstyper som krever full 64-biters presisjon, mapper --bigint-type en spesifisert alias til BigInt-kodek for å unngå presisjonstap fra nettleserens flyttall med dobbel presisjon.
- Hvis en tilgjengelig brukerdefinert type mangler icode Encode- eller Decode-derive, rapporterer skanningsfasen en feil med den nøyaktige filstien.

### JS-artefaktstruktur og pass-through av kommentarer

I tråd med den statiske kompileringstilen til [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) implementeres frontendkodegenerering i ren Rust uten avhengighet av en vertsnode- eller Bun-runtime:

- Strukturer og tupler beholder sin kompakte posisjonbaserte arrayrepresentasjon; ved kompileringstid ekstraheres gjentatte native kombinatorer til delte _e.js og _d.js; typer med samme wire-signatur eksporteres automatisk på nytt for gjenbruk, noe som gjør det mulig for pakkebehandleren å utføre tree-shaking ved behov.
- Et konstantobjekt for feltindekser genereres i takt med hver struktur, og støtter både array-destrukturering og felttilgang basert på navn via indekskonstanter, uten overhead fra objektkapsling.
- Enumerasjoner uten nyttelast genererer navngitte konstantobjekter for heltall; enumerasjoner med nyttelast genererer diskriminerte tupleforeninger; forretningsfeil- enumerasjoner og -strukturer knyttes automatisk til feildekoderen for tilsvarende kall.
- Hver grensesnittfil importerer de grunnleggende anropsprimitivene fra ./_.js, og knytter automatisk funksjons-ID, inndata-encoder, utdata-dekoder og feil-dekoder.
- Den genererer også synkront komplette .d.ts-deklarasjonsfiler ved hjelp av TypeScript-navngitte tupler for å bevare alle feltnavn, konstante typer for feltindekser og definisjoner av enum-varianter.
- Henter dokumentasjonskommentarer fra Rust-kildekoden og sender dem automatisk videre til funksjoner, parametere, strukturer, felt og enum-varianter i de genererte .js- og .d.ts-filene.

## Frontend-ergonomi

### Kjøretidskonfigurasjon

Frontend-kjøretiden ./_.js eksporterer State, StatusError og følgende miljøkonfigurasjonshooker:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Angi API-basisadressen eller ruteprefikset
setBase('/api')

// Valgfritt: juster batchgrensen (standard: opptil 64 elementer og 256 KiB per batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registrer asynkron CAPTCHA-pop-up-logikk; hver utløser anropes separat uten sammenslåing
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registrer en global statuskodehook; returverdien kan brukes til å avregistrere den.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Forretningsanrop og automatisk batchbehandling

Genererte frontend-funksjoner oppfører seg identisk med vanlige asynkrone funksjoner; kjøretiden opprettholder en ventende kø per rute og støtter overføring av signal og headerer via en valgfri etterfølgende parameter:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Anrop til samme rute innenfor samme event loop slås automatisk sammen til ett enkelt PUT via mikrooppdrag
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Feltene kan nås via destrukturering eller struktur-indekskonstanter, uten ekstra innpakningsobjekter
const [uid, name] = user
console.log(uid, name, user[User.name])

// Sterkt typede forretningsfeil dekodes automatisk og kastes deretter
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Feil passord')
  }
}

// Server-side-streaming-pushes returnerer en AsyncIterable og støtter aktiv avbrytelse via AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Regler for batchbehandling og direkte sending:

- Unære anrop på samme rute legges i kø, og et mikrooppdrag planlegges for det første elementet for å tømme køen i bulk; når antallet elementer i køen eller antallet kodede byte når grensen, sendes batchen umiddelbart.
- Oppfølgingsanrop som inneholder captcha-headeren c, overdimensjonerte nyttelaster som overskrider bytegrensen for enkeltbatcher, samt server-side streaminganrop omgår automatisk batchkøen og sender uavhengige PUT-forespørsler, noe som hindrer at en avbryting av et streaminganrop fra frontend utilsiktet avbryter korte anrop i samme batch.

## Dynamisk sertifikatkache

For TLS- og QUIC-scenarier med flere domener, tilbyr den en kontrakt for lasting av sertifikater og en enkeltkjernebasert, låsefri kache:

- Ukoblet lagringstilpasning: hio_cert_trait::CertLoader krever ikke en Send-bund, slik at det underliggende laget direkte kan holde en trådlokal tilkoblingspool. load godtar en valgfri SNI (returnerer CertScope::Default når SNI mangler) og støtter Exact- og Wildcard-områder.
- Samtidig sammenføyning og utstøting: hio_cert::CertStore deles via en Rc per kjerne. Samtidige kaldlastinger for samme domene sammenføyes til én enkelt opphenting oppstrøms med tidsavbruddskontroll. Støtter S3-FIFO- og LRU-utstøtingspolicyer, negativ kaching for tomme resultater og feil, samt periodisk opprydding i bakgrunnen.
- Sikker fjerning ved utløp: Når et utløpt sertifikat oppdages, sendes en ExpiredCert som inneholder bladsertifikatets SHA-256-fingeravtrykk til CertLoader::remove, noe som hindrer utilsiktet sletting av et nylig utstedt sertifikat ved samtidig fornyelse.
- Gjenbruk på tvers av protokoller: Den samme CertStore genererer og kasherer TCP- og QUIC-serverkonfigurasjoner via resolve_tcp og resolve_quic i henhold til de konfigurerte ALPN-listene, og implementerer SniResolve-grensesnittet for direkte integrasjon med TLS-håndtrykket.

## Skånsom nedstenging og avbruddsfrie omstarter

### Nedstengingssignaler og tilkoblingsavledning

Serveren overvåker avbrudds- og avslutningssignaler via hio_signal::ShutdownFlag (Server::with_shutdown_flag eller fasaden Server::with_ctrl_c):

- Ved mottak av signalet stanses aksept av nye tilkoblinger umiddelbart, og inaktive langvarige tilkoblinger vekkes og lukkes. Samtidig sendes GOAWAY-rammer til aktive HTTP/2- og HTTP/3-tilkoblinger for å varsle klientene om å migrere.
- Vent til at pågående forespørsler og aktive strømmer fullføres naturlig innenfor drain_timeout-vinduet, deretter gjenvinnes de gjenværende tilkoblingene skånsomt, og prosessen avsluttes ved tidsavbrudd.

### Varmomstart på Linux og systemd-integrasjon

Rettet mot en Linux-arkitektur med uavhengige event-loop-er per kjerne, samarbeider hio_restart og hio_quic_dcid om å oppnå varmomstart med null pakkeltap:

- Kjernenivådeling av trafikk og TCP-migrering: hver arbeidskjerne lytter på porten via SO_REUSEPORT; på Linux oppretter KernelRouter et delt kart og knytter et BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Når den nye instansen er klar, byttes active_gen-generasjonen for å dirigere nye forbindelser til den nye prosessen, mens net.ipv4.tcp_migrate_req migrerer håndskakeforbindelser som ennå ikke er hentet med accept.
- DCID-basert QUIC-ruting: QUIC-serveren koder den magiske versjonen, generasjonsnummeret og arbeidskjern-IDen i destinasjonskoblingsidentifikatoren DcidRoute. I oppgraderingsvinduet dirigerer eBPF-programmet håndskakepakker med lang header til den nye generasjonen, mens datapakker med kort header som bærer den gamle generasjonen sendes tilbake til den tilhørende kjernen i den gamle prosessen, som samarbeider ved å sende ut HTTP/3 GOAWAY for å veilede klientmigreringen.
- systemd-koordineringsflyt: tjenesteenheten bruker Type=notify-modus; SdNotify rapporterer Ready-, Reloading- og Stopping-tilstander til systemd, og overleverer BPF-kartets filbeskrivelse via en Unix-domènesokkel før den gamle instansen varsles om å tømme.
- Fallback for utviklingsmaskin og begrensede miljøer: på macOS eller i miljøer som mangler CAP_BPF / CAP_NET_ADMIN-privilegier, nedgraderer systemet automatisk til å overlevere den lyttende filbeskrivelsen via en Unix-domènesokkel med SCM_RIGHTS (handoff_listener) og fullfører tømming av forbindelser i samspill med GOAWAY.

## Bygging av dette arbeidsområdet

Crates-avhengighetene er knyttet til kjernen gjennom et `path`-krav ved siden av et registerbasert `version`, så en utskrift av [hio](https://atomgit.com/net3/hio) må ligge ved siden av dette arkivet. `cargo publish` fjerner stien og beholder versjonskravet, slik at den lokale strukturen ikke endrer utgivelsen.
