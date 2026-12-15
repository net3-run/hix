# hio_api

Eit samla rammeverk for HTTP (HTTP/1.1, HTTP/2, HTTP/3), dynamisk certifikatcache og strøymande batchhandsaming, bygd på den trådlokale asynkrone køyremiljøen hio og den kolonnebaserte binære kodeken [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Alle RPC-forespurnader brukar uniformt PUT; inndata, utdata og forretningsfeil koderast alle med icode. Éin enkelt forespurnad støttar multipleksa samtidige anrop og strøymande push på serversida, og ein inkrementell enum og ein anropsmodul for nettlesarsida blir automatsgenerert gjennom rein konvensjonsbasert skanning utan makroar.

## Designmål

- Samla fleirprotokoll-tenar: HTTP/1.1 tilsegnast som standard, medan TLS, HTTP/2 (heilt eigenimplementert QUIC) og HTTP/3 aktiviserast ved behov gjennom funksjonsflagg, og det leggast fram ein konsekvent abstraksjon for ruting og strøymande svar.
- Trådlokal låslaus arkitektur: Arvar hio si eksklusive event-loop-modell per kjerne; dei mest brukte kodevegane innfører ingen lås mellom kjernar, atomære operasjonar eller boksing for dynamisk dispatch, og middleware-kjeda blir monomorfisert ved kompilering.
- Gruppa batchhandsaming og multipleksa strøyming: Støttar montering av uavhengig middleware på ruter. Samtidige anrop til same rute blir pakka i éin enkelt PUT; tenaren køyrer dei samstundes og skriv dei tilbake i ferdigstillingsrekkjefølgje ved hjelp av eksplisitt rammegrensa strøyming, og støttar òg kontinuerleg push på serversida for eitt enkelt anrop.
- Sperringsmekanisme for skrivehovud: Kodegeneratoren skannar grensesnittsignaturar ved kompilering etter SetCookie eller SetHeader og genererer RpcHandler::writes_head. Tenaren utset sendinga av svarhovud til alle skrivehovud-anrop er ferdige, slå deretter saman hovuda og held fram med strøyminga av utdata.
- Dynamisk certifikatcache utan lås på éin kjerne: Ladar certifikat ved behov basert på SNI og slår saman samtidige forespurnader, støttar deling av wildcard og callbackar for utløp. Same cache-instans utgjev høvesvis TCP- og QUIC-tenarkonfigurasjonar basert på ALPN.
- Kodegenerering basert reint på konvensjonar, utan makroar: Brukar Rust-syntaksparsing til å skanne konvensjonskatalogen og offentlege asynkrone funksjonar, held inkrementelt ved lag ei funksjonsnumarering med ID-ar som aldri blir brukte på nytt og ein dispatcher, og genererer ved behov tre-ryddbare JS-modular og fullstendige typeerklæringar i samsvar med [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Problemfri automatisk batchdanning og CAPTCHA-omprøving: Nettlesarkjøretidspakka batchar mikrooppgåver automatisk per rute; strøymingssamtalar på serversida blir sende uavhengig og støttar kansellering. Når ein CAPTCHA-statuskode blir utløyst, blir popupar ikkje samla – kvar samtale blir prøvd på nytt individuelt, med legitimasjonar som blir returnerte via forespurningshovud.
- Omstart utan avbrot og grasiøs nedstenging: integrerer eit ShutdownFlag-signal for gradvis uttøming, og tilbyr ein varm omstartsprosess utan pakketap på Linux i samordning med systemd, som dekkjer TCP-migrering og QUIC-ruting på kjernenivå basert på DCID-koding.

## Moduloppsett

Dette arbeidsområdet inneheld berre RPC-pakka på øvste nivå:

- core (hio_api_core): Kjernen for strøymingsbasert batchhandsaming basert på icode, som definerer eksplisitt responsinnramming, State-statuskodar, Ctx-forespurningskontekst og eigenskapstilgang, ekstraktormellomlagra per batch, RpcHandler::writes_head-skrivehodesperren og StreamTx.
- cookie (hio_api_cookie): Midlware for einingskaker og DeviceId-ekstraktor; éi i Cookie bur med ein identifikator med fast lengd og utferdingsdato.
- captcha (hio_api_captcha): Ekstraktor for legitimasjon ved CAPTCHA-omprøving, som dekodar den upadda base64url-en i c-hovudet.
- gen (hio_api_gen / hio-api-gen): eit kommandolinjeverktøy for skanning av Rust-syntaks og kodegenerering som analyserer argument via clap_args og produserer ein inkrementelt stabil Func-ennum, ein dispatcher på serversida, frontend-kodemodular og typeerklæringer.
- js: kjøretidspakka på nettlesarsida _.js, som tilbyr ein mikrooppgavebasert, automatisk samanføynande batchkø, strøymingsbasert rammeparsing, uavhengig CAPTCHA-omprøving og statuskodekrokar.

## Ergonomi for backend

### Grensesnittsdefinisjon med rein konvensjon, utan makroar

I tråd med katalogkonvensjonane i [hpc](https://github.com/i18n-site/hpc) blir offentlege undermodular under roten skanna og svarar til rutegrupper; offentlege async-funksjonar i ein undermodul blir eksponerte direkte som grensesnitt utan at forretningsfunksjonane treng prosedyremakro-annotasjonar.

Til dømes ser katalogmappane slik ut:

- pub mod pub_api i api/mod.rs er eksponert som ruteringsmodulen gen::pub_api
- pub async fn signin i api/auth.rs er eksponert som eit grensesnitt under den gruppa.

Parametrar blir automatisk klassifiserte etter type under syntaksanalysen:

- Rammeverkprimitivar og handtak, inkludert &Ctx, SetCookie, SetHeader og StreamTx, blir ikkje tekne med i parameterlista for frontend.
- Ekstraktorar blir konsekvent deklarerte via Ext, til dømes Ext(user): Ext<AuthUser>; forretnings typar nyttar fullstendige stiar, til dømes Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, og blir automatisk ekstraherte av konteksten på serversida.
- Alle resterande parametrar blir mappa til frontend-kallargument i deklarasjonsrekkjefølgje, medan heile nyttelasten blir overført som icode.

Døme på ein forretningsfunksjon:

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

// Eininganrop: utelat den andre generiske parameteren når det ikkje trengst ein tilpassa feiltype.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Tilpassa ekstraktorar og sterkt typa forretningsfeil.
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

// Skrivehovudgrensesnitt: merkt som sant i den genererte writes_head når signaturen omfattar SetCookie eller SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Returnerer ein CAPTCHA-statuskode med ein valfri utfordringsnyttelast.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Forretningsfeil blir automatisk konverterte til sterkt typa feilrammar via ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Kontinuerleg strøyming frå servera: send postar kontinuerleg via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Når klienten koplar frå, returnerer send ein feil; avslutt straks og slepp oppgåva oppstrøms.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorar og hurtigminne innanfor batchen

Samtidige anrop i same batch deler førespørselkonteksten Ctx. Når ein tilpassa ekstraktor implementerer Extract, blir han lagra i hurtigminnet etter TypeId i den trådlokale konteksten i batchen, noko som hindrar at fleire samtidige underanrop spør innloggingsstatusen eller databasen overflødig.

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
      // Avbryt den noverande underkallet direkte med ein statuskode frå rammeverket.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Skrive-overskriftsbarriere og samtidig køyring

HTTP-responsoverskrifter må sendast før den første kroppsdelen; elles kan tenaren ikkje lenger sende Set-Cookie.

Codegeneratoren lagar RpcHandler::writes_head(&self, func_id: u32) -> bool basert på signaturane for forretningsfunksjonane; tenaren byter utskriftsmodus avhengig av om partiet inneheld write-head-kall:

- I eit vanleg parti utan write-head-grensesnitt fluskar det ytterste mellomvarelaget HTTP-responsoverskriftene straks dei er skrivne; underkalla blir køyrde samstundes og skriv rammene tilbake i ferdigstillingsrekkjefølgje.
- Når partiet inneheld write-head-grensesnitt, blir alle underkalla framleis starta samstundes, men flushinga av HTTP-responsoverskriftene blir utsett til alle write-head-kalla er ferdige; rammene frå vanlege kall som vart ferdige tidlegare, blir lagde i ei minnebuffer. Når det siste write-head-kallet er ferdig eller avsluttast tidleg, blir responsoverskriftene slått saman og sende med ein gong, bufferten blir tømd, og direkte strøyming av utdata blir teken opp att.

### Ruting, mellomvare og oppstart

Rutinga nyttar generisk samansetjing basert på kjeder og støttar samexistens mellom vanlege HTTP-ruter og grupperte rutar for batchhandsaming; alle rutar og mellomvarelag blir monomorfiserte ved kompilering utan overhead frå dynamisk dispatch. Laga blir vikla frå det innerste til det ytre i registreringsrekkjefølgje; lag som blir registrerte seinare, sit på yttersida og tek imot førespurnader først.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Offentleg gruppe: monter mellomvarelaget for einingsidentifikator-Cookie
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Autentiseringsgruppe: fest valfritt eit uavhengig mellomvarelag før samanslåing med hovudruta
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Vanleg HTTP-rute.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Felles ytre mellomvare.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Informasjonskapslar for einingar frå andre opphav krev at legitimasjon er uttrykkeleg aktivert
        .with_credential(true)
        // Hovudet for captcha-gjenforsøk krev uttrykkeleg oppføring på tillatelista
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

Den underliggjande hio_srv::Server gjev dei drivaruttrykkelege inngangspunkta Server::on(core, addr) og Server::with_listener(listener); når h3-funksjonen er aktivert, gjer with_alt_svc og serve_h3(app, h3_cfg) det mogleg å teneste HTTP/1.1, HTTP/2 og HTTP/3 samstundes på same port, med deling av same ruting, mellomvare og avsluttingsflagg.

### Mellomvare og verktøy for førespurnader

Destillert frå [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) og [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) til trådlokal mellomvare og ekstraktorar. Informasjonskapslar for einingar blir stilte til rådvelde av `hio_api_cookie`, allmenne HTTP-mellomvare av `hio_srv_mw` og captcha-legitimasjonar av `hio_api_captcha`:

- CookieI: nyttar éi i-informasjonskapsel der verdien er eit sekstenbyte einingsidentifikator pluss ein fast fireteikns utferdingsdato; ved manglande eller feilforma verdi blir tilfeldige byte generert og sendt base64url-koda, med attributta HttpOnly, Secure, Path=/, Partitioned og maksimal utløpsperiode på fire hundre dagar.
- Automatisk fornying: når utferdingsdatoen overstig det standardiserte fornyingsintervallet på om lag 12 dagar eller ligg i framtida, blir den same i-identifikatoren utferda på nytt med oppdatert utferdingsdato; det blir ikkje skrive noko svarhovud for førespurnader innanfor intervallet. Kantproksyar nyttar dei første 22 teikna som stabil rutenøkkel.
- Domeineregel: standardverdien er CookieDomain::AUTO_TLD, som trekkjer ut det avsluttande offentlege suffikset frå Host-verdien i førespurnaden (justerbar med with_tld_level); CookieDomain::fixed for eit spesifisert fast domene og CookieDomain::HOST_ONLY for avgrensing til gjeldande Host er òg støtta.
- RealIp: proksyhovud blir ikkje tillit på som standard; etter å ha kalla .trusted() blir den faktiske adressa til klienten fastsett i prioriteringsrekkjefølgja CF-Connecting-IP, X-Real-IP, X-Forwarded-For, med peer-tilkoblingsadressa som fallback dersom inget hovud samsvarar eller tillit ikkje er aktivert.
- CaptchaToken: les den base64url-koda captcha-legitimasjonen frå gjenforsøkshovudet c og injiserer han i konteksten for API-verifisering.
- Cors: støttar CorsOrigin::Any, CorsOrigin::Echo og CorsOrigin::Fixed; fangar automatisk opp OPTIONS-preflight-forespurnader og svarar med 204; som standard er berre content-type tillaten, og captcha-overskrifta blir lagd til via allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: validerer grensa for bytelengda på forespørselsinnhaldet på middleware-stadiet og svarar med 413 Payload Too Large når grensa er overskriden.
- TraceLog: når det tilhøyrande Info-loggmålet er aktivert, registrerer metodan, stien, statuskoden, motpartens adresse og varigheita i mikrosekund for kvar forespørsel.

## Kabelprotokoll og statuskodar

### Innramming av forespørsler og svar

Forespørselsmetoden er fastsett til PUT; innhaldet er éin enkelt icode-koda CallLi:

- id_li: ei liste over sekvensnummer for kallingane; sekvensnummera er unike innanfor den same batchen.
- func_li: Liste over funksjonsenum-ordinaltal
- arg_li: Liste over icode-koda byteinnhald for dei tilhøyrande argumenta

Svaret returnerer HTTP 200 og nyttar eksplisitt lengdebasert innramming innanfor HTTP/1.1 Transfer-Encoding: chunked eller DATA-strøyma i HTTP/2 og HTTP/3; paringa er uavhengig av segmenteringsgrensene på transportlaget:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Innanfor den same batchen blir ulike call_id-ar skrive tilbake i faktisk ferdigstillingsrekkjefølgje; eit strøymingsendepunkt på tenarsida sender fleire påfølgjande StreamItem-rammer for same call_id, etterfølgde av ei StreamEnd-ramme eller ei feilramme. Når call_id er 0, tyder det ei feil på batch-nivå, til dømes feil under dekoding, taloverflyt eller overskriden storleiksgrense.

### Definisjonar av statuskodar

Den underliggjande representasjonen nyttar u8 for statusen til kvar enkelt kalling; rammeverket reserverer følgjande semantikk:

- Ok: Unær kalling lukkast; innhaldet er icode-bytea for returverdien
- StreamItem: Eit enkelt strøymingsdataelement; innhaldet er icode-bytea for elementtypen
- StreamEnd: Strøyminga er fullført på normal måte; innhaldet er tomt
- Err: Feil på forretningslaget er returnert; innhaldet er icode-bytea for feiltypen ved endepunktet
- Captcha: Menneskeleg verifisering er påkravd; innhaldet er valfrie captcha-utfordringsdata
- NeedSignin: Ikkje innlogga eller økta har gått ut
- NoPermission: Utilstrekkelege løyve
- RateLimit: Fartsgrensa er utløyst
- MissFunc: Funksjonsordinaltalet er ikkje funne eller er fasa ut
- ArgsInvalid: feil under dekoding av forespørselsinnhaldet, inndataargumenta eller captcha-overskrifta i forespørselen.
- BatchLimit: Talet på kallingar eller storleiken på innhaldet per batch har overskriden grensa
- Internal: Uventa intern tenarfeil
- MiddlewareErr: Middleware har avvist eller ikkje klart å utføre førespurnaden

### Captcha-nysendingsmekanisme

Når fleire samtidige delkall utløyser Captcha på same tid, slår ikkje fronten saman Captcha-meldingane; i staden kallar ho uavhengig den asynkrone Captcha-funksjonen som brukaren har registrert, for kvar call_id, og sender deretter éin enkelt PUT-forespurnad med base64url-legitimasjonen i HTTP-forespørselshovudet `c` direkte til tenaren.

## Kodegenerering og inkrementell utvikling

### Skanning og kommandolinjeargument

Kommandolinjeverktøyet tolkar argumenta via clap_args og skannar offentlege modular og funksjonar i ei spesifisert kjeldekatalog:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Posisjonelt argument: stien til Rust-API-kjeldekatalogen (som inneheld mod.rs eller lib.rs).
- --rs: Utdatakatalog for genererte Rust-enumar, rutebindingar og dispatcheren
- --js: Utdatakatalog for genererte frontend-kodekar, endepunktsfunksjonar og typeerklæringar
- --runtime: Importsti for frontend-runtime i generert kode; standardverdi er ./_.js
- --icode-pkg: importpakkenamnet for icode-basert runtime i generert kode; standardverdi er @i18n.site/icode.
- --bigint-type: knyt ei spesifisert typealias til BigInt-kodekar (u64n eller i64n); støttar kommaavskilde verdiar eller gjentekne flagg.

### Inkrementelt stabile enumar og generering av argumentstrukturar

Kvar skanning les først dei eksisterande genererte filene og justerer numreringa etter det fulle funksjonsnamnet; nye funksjonar får neste påfølgjande nummer, sletta funksjonar beheld nummeret sitt som ein kommentar-merkeplass som aldri blir brukt att, og ein gjenoppretta funksjon med same namn held fram med å bruke det opphavlege nummeret, noko som sikrar protokollkompatibilitet mellom versjonar under gråutrullingar og raske omstartar:

```rust
// IKKJE ENDRE, GENERERT AV hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

For forretningsfunksjonsargument (med unntak av rammeverkparametrar) gjeld følgjande reglar automatisk:

- Nul forretningsargument: send ei tom nyttelast direkte; ingen struct blir generert.
- Eitt enkelt forretningsargument som allereie er ein eiga struct: bruk structen direkte.
- Einskilde skalar-, container- eller enum-inndata, samt funksjonar med fleire parametrar, syntetiserer automatisk ein skjult inndatastruct i den genererte fila for å bere icode-metadata og etterfølgjande annotasjonar, noko som gjer det enkelt å leggje til valfrie parametrar på slutten seinare utan å bryte kompatibiliteten med gamle klientar.
- Om ein forretningsfunksjon tek imot argument som &str eller &[u8], bær den genererte argumentstrukturen automatisk livstidsparametrar og lånar frå forespørselspuffen med nullkopieringsavkoding; påfølgjande Option-parametrar på slutten vert automatisk merkte med icode-standardverdimarkørar.

### Sporings og validering av typenårbarheit

Skannaren startar frå rota-grensesnitttypane som vert oppgått av kvar ruting og sporar nedover gjennom argument, returverdiar, StreamTx-element og forretningsfeil for å spora egendefinerte strukturear, enumar og typalikningar som er refererte over modular og arbeidsområdet:

- Berre typar som faktisk er nåbare frå grensesnittet vert genererte; interne private datastrukturar vert ikkje oppgåtte for fronten.
- Generiske strukturear vert monomorfiserte per grensesnitttype-argument; typalikningar vert løyste gjennomsiktande.
- Feltbaserte hopp- og konstantstandardattributt vert synkroniserte; om ein standardverdi inneheld eit komplekst uttrykk som ikkje kan evaluerast statisk, vert ein feil ved skanning rapportert.
- For heiltalstypar som krev full 64-bits presisjon, kartlegg --bigint-type ein spesifisert alias til BigInt-kodek for å unngå presisjons tap frå dobbelt presisjonskomma i nettlesaren.
- Om ein nåbar egendefinert type manglar icode Encode- eller Decode-derive, rapporterar skannefasen ein feil med den eksakte filstien.

### JS-arkitektur og kommentargjennomføring

I samsvar med den statiske kompileringstilnærminga til [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), er frontkodelgenerering implementert i rein Rust utan avhengigheit av eit vert Node- eller Bun-kjøringsmiljø:

- Strukturear og tuplar behalde sin kompakte posisjonbaserte arrayrepresentasjon; ved kompiling vert gjentekne brukte innebygde kombinatorar uttekne til delte _e.js og _d.js; typar med same overføringssignatur vert automatisk omeksporterte for gjenbruk, noko som gjer at pakkeknuten kan tre-skjære etter behov.
- Eit konstant objekt med feltindeks vert generert i samstemming med kvar struktur, og støttar både arrayavpakking og namnbasert felttilgang via indekskonstantar, utan nokon objektinnpakkingsoverhead.
- Enumar utan last genererer namngitte heiltalskonstantobjekt; enumar med last genererer diskriminerte tupleunions; forretningsfeil-enumar og -strukturar vert automatisk bundne til feilavkoderen for det tilsvarende oppropet.
- Kvar grensesnittsfil importerer grunnleggjande opressprimitivar frå ./_.js og bind automatisk funksjons-ID, inngangskodek, utgangsavkoder og feilavkoder.
- Det genererer òg synkront komplette .d.ts-deklarasjonsfilar, og brukar namngjevne tuplar i TypeScript for å bevare alle feltname, konstanttypar for feltindeksar og definisjonar av enumvarianter.
- Hentar dokumentasjonskommentarar frå Rust-kjeldetekst og sender dei automatisk vidare til funksjonar, parametrar, strukturar, felt og enumvarianter i dei genererte .js- og .d.ts-filane.

## Frontend-ergonomi

### Køyretidskonfigurasjon

Frontend-køyretida ./_.js eksporterer State, StatusError og følgjande miljøkonfigurasjonshookar:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Still inn API-basadressa eller routeprefikset
setBase('/api')

// Valfritt: juster batchgrensa (standard: opptil 64 element og 256 KiB per batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registrer asynkron CAPTCHA-pop-up-logikk; kvar utløysing kallar han separat utan å slå saman
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registrer ein global statuskodehook; returverdien kan brukast til å avregistrere.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Forretningskall og automatisk batching

Genererte frontendfunksjonar oppfører seg identisk som vanlege asynkrone funksjonar; køyretida held orden på ein ventekø for kvar rute og støttar overføring av signal og headers via ein valfri etterfølgjande parameter:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Kall til same rute innanfor same event loop blir automatisk slåtte saman til éin PUT via mikrooppgåver
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Felt kan tilgjast via destrukturering eller strukturindeks-konstantar, utan ekstra innpakningsobjekt
const [uid, name] = user
console.log(uid, name, user[User.name])

// Sterkt typa forretningsfeil blir automatisk dekoda og deretter kasta
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Feil passord')
  }
}

// Serverstyrd strøymingssending gir tilbake ein AsyncIterable og støttar aktiv avbryting via AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Reglar for batching og direkte sending:

- Unære kall til same rute blir lagde i kø, og det blir planlagt ei mikrooppgåve for det første elementet for å tømme køen i ein samla operasjon; når talet på element i køen eller talet på kodade byte når grensa, blir batchen sendt med ein gong.
- Oppføringskall med captcha-overskrifta c, overdimensjonerte nyttelastar som overskrid bytegrensa for éin batch, og strøymekall på serversida går automatisk forbi batchkøen og sender uavhengige PUT-førespurnader, noko som hindrar at ei kansellering av eit strøymekall frå frontend avbryter ved eit uhell korte kall i same batch.

## Dynamisk sertifikatkø

For TLS- og QUIC-scenario med fleire domener, tilbyr han ein kontrakt for sertifikatlading og ein kjernevis, låsfri kø:

- Utkopla lagringstilpassing: hio_cert_trait::CertLoader krev ikkje ein Send-grense, så det underliggjande laget kan halde direkte på ein trådlokal tilkoblingspool; load tek imot ein valfri SNI (returnerer CertScope::Default når SNI manglar) og støttar omfanget Exact og Wildcard.
- Samtidig samling og fjerning: hio_cert::CertStore blir delt via ein per-kjerne Rc; samtidige kaldladingar for same domene blir samla til éin oppstrøms henting med tidsavgrensa kontroll; støttar S3-FIFO- og LRU-fjerningsreglar, negativ caching for tomme resultat og feil, samt periodisk opprydding i bakgrunnen.
- Utgåingstrygg fjerning: Når eit utgått sertifikat blir oppdaga, blir ein ExpiredCert som inneheld SHA-256-fingeravtrykket til bladsertifikatet send til CertLoader::remove, noko som hindrar at eit nyleg utferda sertifikat blir sletta ved eit uhell under samtidige fornyingar.
- Gjenbruk på tvers av protokollar: Same CertStore genererer og lagrar TCP- og QUIC-serverkonfigurasjonar via resolve_tcp og resolve_quic i samsvar med dei konfigurerte ALPN-listene, og implementerer SniResolve-grensesnittet for direkte integrasjon med TLS-handshaken.

## Grasiøs nedstenging og nullavbrot ved omstart

### Nedstengingssignal og tømming av tilkoblingar

Serveren overvaker avbrot- og avslutningssignal via hio_signal::ShutdownFlag (Server::with_shutdown_flag eller fasaden Server::with_ctrl_c):

- Ved mottak av signalet, stopp straks mottakinga av nye tilkoblingar, vekk og lukk inaktive, langvarige tilkoblingar; send samstundes GOAWAY-rammer til aktive HTTP/2- og HTTP/3-tilkoblingar for å varsle klientane om å migrere.
- Vent til pågående førespurnader og aktive straumar er ferdige på naturleg vis innanfor drain_timeout-vindauget, før du grasiøst tek att dei attverande tilkoblingane og avsluttar prosessen ved tidsavslutning.

### Varm omstart på Linux og integrasjon med systemd

Målretta mot ein Linux-arkitektur med uavhengige hendingsslynger per kjerne, samarbeider hio_restart og hio_quic_dcid om å oppnå varm omstart utan pakketap:

- Kernekjernenivå for trafikkdeling og TCP-migrering: kvar arbeidskjerne lyttar på porten via SO_REUSEPORT; på Linux opprettar KernelRouter eit delt kart og knýt til eit BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Når den nye instansen er klar, blir generasjonen active_gen bytt for å dirigere nye tilkoplingar til den nye prosessen, medan net.ipv4.tcp_migrate_req migrerer handsakingstilkoplingar som enno ikkje er henta med accept.
- DCID-basert QUIC-rutering: QUIC-tenaren kodar magisk versjon, generasjonsnummer og ID for arbeidskjerna inn i destinasjonsidentifikatoren for tilkoplinga, DcidRoute. I oppgraderingsvindauet dirigerer eBPF-programmet handsakingstilkoplingspakkar med lang hovud til den nye generasjonen, og datapakkar med kort hovud som ber den gamle generasjonen, tilbake til den tilhøyrande kjerna i den gamle prosessen. Denne samarbeider ved å sende HTTP/3 GOAWAY for å leie klientmigreringa.
- systemd-koordineringsflyt: teneeininga nyttar Type=notify-modus; SdNotify rapporterer statusane Ready, Reloading og Stopping til systemd, og overfører filskildaren til BPF-kartet via ein Unix-domene sokkel før den gamle instansen blir varsla om å tømje.
- Utviklingsmaskin og fallback for avgrensa miljø: på macOS eller i miljø som manglar CAP_BPF / CAP_NET_ADMIN-privilegia, går systemet automatisk over til å overføre den lyttande filskildaren via ein Unix-domene sokkel med SCM_RIGHTS (handoff_listener) og fullfører tøminga av tilkoplingane i samspel med GOAWAY.

## Bygge dette arbeidsområdet

Crates-avhengheitene nyttar runtime-en gjennom eit `path`-krav ved sida av eit register `version`-krav, så ein utskrift av [hio](https://atomgit.com/net3/hio) må liggje ved sida av dette arkivet. `cargo publish` fjernar stien og held fast ved versjonskravet, så den lokale oppsetjinga endrar ikkje utgjevinga.
