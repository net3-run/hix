# hio_api

Een uniform framework voor HTTP (HTTP/1.1, HTTP/2, HTTP/3), dynamische certificaatcaching en gestreamde batchverwerking, gebouwd op de thread-lokale asynchrone runtime van hio en de [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kolomvormige binaire codec.

Alle RPC-verzoeken gebruiken uniform PUT; inputs, outputs en zakelijke fouten worden allemaal met icode gecodeerd. Een enkel verzoek ondersteunt gemultiplexte gelijktijdige aanroepen en server-side streaming push, en een incrementele enum en een browser-side aanroepmodule worden automatisch gegenereerd via puur conventiegebaseerde, macro-vrije scanning.

## Ontwerpdoelen

- Uniforme multi-protocolserver: HTTP/1.1 wordt standaard aangeboden, terwijl TLS, HTTP/2 (volledig in-house QUIC) en HTTP/3 op aanvraag via features worden ingeschakeld, waardoor een consistente abstractie voor routing en streaming-responsen wordt geboden.
- Thread-lokale lock-free architectuur: Erft het per-core exclusieve event-loopmodel van hio; hot paths introduceren geen cross-core locks, atomische operaties of dynamic-dispatch boxing, en de middleware-keten wordt compile-time gemonomorfiseerd.
- Groepsbatchverwerking en gemultiplexte streaming: Ondersteunt het koppelen van onafhankelijke middleware aan routes. Gelijktijdige aanroepen naar dezelfde route worden samengevoegd in één enkele PUT; de server voert ze gelijktijdig uit en schrijft ze in voltooiingsvolgorde terug via expliciet frame-gelimiteerde streaming, terwijl ook continue server-side pushes voor een enkele aanroep worden ondersteund.
- Write-head-barrièremechanisme: de codegenerator scant interface-signaturen compile-time op SetCookie of SetHeader en genereert RpcHandler::writes_head. De server stelt het flushen van responsheaders uit totdat alle write-head-aanroepen zijn voltooid, waarna de headers worden samengevoegd en de streaming-output wordt hervat.
- Single-core lock-free dynamische certificaatcache: laadt op aanvraag via SNI en coalesceert gelijktijdige verzoeken, ondersteunt wildcard-delen en expiry-callbacks. Dezelfde cache-instantie levert respectievelijk TCP- en QUIC-serverconfiguraties op op basis van ALPN.
- Puur conventiegebaseerde, macro-vrije codegeneratie: gebruikt Rust-syntaxisparsing om de conventiedirectory en publieke async-functies te scannen, onderhoudt incrementeel een functie-enumeratie met nooit-hergebruikte ID's en een dispatcher, en genereert op aanvraag tree-shakable JS-modules en volledige typeverklaringen die zijn afgestemd op [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Naadloze automatische batchverwerking en CAPTCHA-herhaling: de browserruntime batcht microtaken automatisch per route; server-side streamingaanroepen worden onafhankelijk verzonden en ondersteunen annulering. Wanneer een CAPTCHA-statuscode wordt geactiveerd, worden pop-ups niet samengevoegd—elke aanroep wordt afzonderlijk opnieuw uitgevoerd, waarbij de inloggegevens via request-headers worden teruggegeven.
- Herstart zonder onderbreking en soepele afsluiting: integreert een ShutdownFlag-signaal voor afvoeren en biedt een hot-restartprocedure zonder pakketverlies op Linux in coördinatie met systemd, inclusief TCP-migratie en kernellevel QUIC-routering op basis van DCID-codering.

## Moduleindeling

Deze werkruimte bevat alleen de RPC-suite op hoger niveau:

- core (hio_api_core): de op icode gebaseerde kernel voor gestreamde batchverwerking, die expliciete responskadering, State-statuscodes, Ctx-verzoekcontext en eigentoegang, per-batch extractor-caching, de RpcHandler::writes_head-schrijfbarrière en StreamTx definieert.
- cookie (hio_api_cookie): middleware voor devicecookies en DeviceId-extractor; een enkele i-cookie bevat een identifier met vaste lengte en de uitgiftedatum.
- captcha (hio_api_captcha): extractor voor inloggegevens bij CAPTCHA-herhaling, die de ongepadded base64url in de c-header decodeert.
- gen (hio_api_gen / hio-api-gen): een CLI-tool voor Rust-syntaxscannen en codegeneratie die argumenten via clap_args parseert en een incrementeel stabiele Func-enum, een server-side dispatcher, frontend-codecmodules en typeverklaringen produceert.
- js: de browser-side runtime _.js, die een op microtaken gebaseerde, automatisch samenvoegende batchwachtrij, parsing van streamingframes, onafhankelijke CAPTCHA-herhaling en hooks voor statuscodes biedt.

## Backend-ergonomie

### Interfacedefinitie puur op conventies, zonder macro's

Volgens de directoryconventies van [hpc](https://github.com/i18n-site/hpc) worden openbare submodules onder de root gescand en komen ze overeen met routegroepen; openbare async-functies binnen een submodule worden rechtstreeks als interfaces blootgesteld, zonder dat procedurele macro-annotaties op bedrijfsfuncties vereist zijn.

Bijvoorbeeld is de directory-mapping als volgt:

- De pub mod pub_api in api/mod.rs wordt blootgesteld als de routingmodule gen::pub_api
- pub async fn signin in api/auth.rs wordt als interface binnen die groep blootgesteld.

Parameters worden tijdens de syntaxisanalyse automatisch op type geclassificeerd:

- Framework-primitieven en handles, waaronder &Ctx, SetCookie, SetHeader en StreamTx, worden niet opgenomen in de frontend-parameterlijst.
- Extractors worden uniform gedeclareerd via Ext, bijv. Ext(user): Ext<AuthUser>; business types gebruiken volledige paden, bijv. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, die automatisch door de server-context worden geëxtraheerd.
- Alle overige parameters worden in de volgorde van declaratie afgebeeld op front-end call-argumenten, waarbij de volledige payload als icode wordt verzonden.

Voorbeeld van een businessfunctie:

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

// Unary call: laat de tweede generieke parameter weg als er geen aangepast fouttype nodig is.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Aangepaste extractors en sterk getypeerde business-fouten.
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

// Write-head-interface: gemarkeerd als true in de gegenereerde writes_head wanneer de signatuur SetCookie of SetHeader bevat
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Geeft een CAPTCHA-statuscode terug met een optionele challenge-payload.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Business-fouten worden automatisch via ? omgezet naar sterk getypeerde foutframes.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server-side streaming push: zendt continu entries via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Wanneer de client de verbinding verbreekt, geeft send een fout terug; stop onmiddellijk en geef de upstream-taak vrij.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractors en intra-batch caching

Gelijktijdige calls

```rust
importeer hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract voor AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    const device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Beëindig de huidige subaanroep direct met een statuscode van het framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Schrijf-headerbarrière en gelijktijdige uitvoering

HTTP-responsheaders moeten vóór het eerste bodyblok worden verzonden; anders kan de server geen Set-Cookie meer uitgeven.

De codegenerator produceert RpcHandler::writes_head(&self, func_id: u32) -> bool op basis van de handtekeningen van de bedrijfsfuncties; de server schakelt de uitvoermodus afhankelijk van of de batch aanroepen voor het schrijven van headers bevat:

- Bij een normale batch zonder interfaces voor het schrijven van headers vult de buitenste middleware de HTTP-responsheaders onmiddellijk na het schrijven ervan; subaanroepen worden gelijktijdig uitgevoerd en schrijven frames terug in de volgorde waarin ze voltooid worden.
- Wanneer de batch interfaces voor het schrijven van headers bevat, worden alle subaanroepen nog steeds gelijktijdig gestart, maar wordt het vullen van de HTTP-responsheaders uitgesteld tot elke aanroep voor het schrijven van headers is voltooid; frames van eerder voltooide normale aanroepen worden in een geheugenbuffer opgeslagen. Wanneer de laatste aanroep voor het schrijven van headers eindigt of voortijdig wordt afgebroken, worden de responsheaders samengevoegd en onmiddellijk verzonden, wordt de buffer geleegd en wordt de directe streaming-output hervat.

### Routing, middleware en opstarten

Routing maakt gebruik van generieke assemblage op basis van ketens en ondersteunt het naast elkaar bestaan van gewone HTTP-routes en gegroepeerde batchverwerkingsroutes; alle routes en middleware worden tijdens het compileren gemonomorfiseerd zonder overhead van dynamische dispatch. Lagen worden van binnenuit naar buiten toe in de registratievolgorde gewikkeld; later geregistreerde lagen bevinden zich aan de buitenkant en ontvangen verzoeken als eerste.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Openbare groep: monteer de device-identifier-Cookie-middleware
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Authenticatiegroep: voeg optioneel onafhankelijke middleware toe vóór samenvoegen met de hoofdroute
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Gewone HTTP-route.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Gedeelde buitenste middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Cross-origin device cookies vereisen dat credentials expliciet zijn ingeschakeld
        .with_credential(true)
        // De captcha-retry-header vereist expliciete toelating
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

De onderliggende hio_srv::Server biedt driver-expliciete instappunten Server::on(core, addr) en Server::with_listener(listener); wanneer de h3-feature is ingeschakeld, maken with_alt_svc en serve_h3(app, h3_cfg) het mogelijk om HTTP/1.1, HTTP/2 en HTTP/3 gelijktijdig op dezelfde poort aan te bieden, waarbij dezelfde routing, middleware en shutdown-flag worden gedeeld.

### Middleware en aanvraaghulpmiddelen

Gedestilleerd uit [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) en [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) tot thread-locale middleware en extractors. Device Cookies worden geleverd door `hio_api_cookie`, algemene HTTP-middleware door `hio_srv_mw` en captcha-credentials door `hio_api_captcha`:

- CookieI: gebruikt een enkele i-cookie waarvan de waarde een zestien-byte apparaatidentificator is plus een vaste vierkarakterige uitgiftedatum; wanneer deze ontbreekt of onjuist is, worden willekeurige bytes gegenereerd en base64url-gecodeerd geleverd, met de attributen HttpOnly, Secure, Path=/, Partitioned en een maximale geldigheid van vierhonderd dagen.
- Automatische vernieuwing: wanneer de uitgiftedatum het standaardvernieuwingsinterval van ~12 dagen overschrijdt of in de toekomst ligt, wordt dezelfde i opnieuw uitgegeven met een bijgewerkte uitgiftedatum; voor aanvragen binnen dit interval wordt geen responsheader geschreven. Edge-proxies gebruiken de eerste 22 tekens als een stabiele routingkey.
- Domeinbeleid: standaard wordt CookieDomain::AUTO_TLD gebruikt, dat het achterste public-suffix-label uit de Host van de aanvraag extraheert (aanpasbaar via with_tld_level); CookieDomain::fixed voor een opgegeven vast domein en CookieDomain::HOST_ONLY om de scope te beperken tot de huidige Host worden ook ondersteund.
- RealIp: proxy-headers worden standaard niet vertrouwd; na het aanroepen van .trusted() wordt het echte adres van de client opgelost in de prioriteitsvolgorde CF-Connecting-IP, X-Real-IP, X-Forwarded-For, met als fallback het peer-verbindingadres wanneer geen enkele header overeenkomt of vertrouwen niet is ingeschakeld.
- CaptchaToken: leest de base64url-captcha-credential uit de retry-header c en injecteert deze in de context voor API-verificatie.
- Cors: ondersteunt CorsOrigin::Any, CorsOrigin::Echo en CorsOrigin::Fixed; onderschept automatisch OPTIONS-preflightverzoeken en retourneert 204; standaard wordt alleen content-type toegestaan, en de captcha-header wordt toegevoegd via allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: valideert de byteslimiet voor de requestbody tijdens de middlewarefase en retourneert 413 Payload Too Large wanneer deze wordt overschreden.
- TraceLog: wanneer het bijbehorende Info-logdoel is ingeschakeld, worden voor elk verzoek de methode, het pad, de statuscode, het peeradres en de duur in microseconden geregistreerd.

## Wire-protocol en statuscodes

### Framing van verzoeken en reacties

De requestmethode is vastgesteld op PUT; de body bestaat uit een enkele icode-gecodeerde CallLi:

- id_li: een lijst met opeenvolgingsnummers van calls; opeenvolgingsnummers zijn uniek binnen dezelfde batch.
- func_li: lijst met enum-ordinals van functies
- arg_li: lijst met icode-gecodeerde byte-payloads voor de bijbehorende argumenten

De reactie retourneert HTTP 200 en maakt gebruik van expliciete, op lengte gebaseerde framing binnen HTTP/1.1 Transfer-Encoding: chunked of de DATA-stream van HTTP/2 en HTTP/3; de parsing is onafhankelijk van de segmentatiegrenzen van de transportlaag:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Binnen dezelfde batch worden verschillende call_ids in de feitelijke voltooiingsvolgorde teruggeschreven; een server-side streaming-endpoint zendt meerdere opeenvolgende StreamItem-frames voor dezelfde call_id, gevolgd door een StreamEnd- of error-frame. Wanneer call_id 0 is, duidt dit op een framingfout op batchniveau, zoals een decodeerfout, count-overflow of het overschrijden van de groottelimiet.

### Definities van statuscodes

De onderliggende representatie gebruikt u8 voor de status van individuele calls; het framework reserveert de volgende semantiek:

- Ok: de unary call is geslaagd; de payload bevat de icode-bytes van de retourwaarde
- StreamItem: een enkel streaming-data-item; de payload bevat de icode-bytes van het itemtype
- StreamEnd: de streaming is normaal voltooid; de payload is leeg
- Err: er is een fout op bedrijfsniveau geretourneerd; de payload bevat de icode-bytes van het fouttype van het endpoint
- Captcha: menselijke verificatie is vereist; de payload bevat optionele captcha-uitdaginggegevens
- Niet ingelogd of sessie verlopen
- NoPermission: onvoldoende rechten
- RateLimit: limiet voor het aantal verzoeken is bereikt
- MissFunc: functie-ordinal niet gevonden of uitgefaseerd
- ArgsInvalid: fout bij het decoderen van de requestbody, invoerargumenten of de captcha-requestheader.
- BatchLimit: het aantal calls of de payloadgrootte per batch heeft de limiet overschreden
- Internal: onverwachte interne serverfout
- MiddlewareErr: de middleware heeft de uitvoering geweigerd of laten mislukken

### Captcha-hervestigingsmechanisme

Wanneer meerdere gelijktijdige subaanroepen tegelijkertijd Captcha activeren, voegt de frontend de captcha-meldingen niet samen; in plaats daarvan roept hij voor elke call_id onafhankelijk de door de gebruiker geregistreerde asynchrone captcha-functie aan, waarna een enkele PUT-aanvraag met de base64url-credentiaal in HTTP-verzoekheader `c` rechtstreeks naar de server wordt verzonden.

## Codegeneratie en incrementele evolutie

### Scannen en CLI-argumenten

De CLI-tool analyseert argumenten via clap_args en scant openbare modules en functies in een opgegeven bronmap:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Positioneel argument: pad naar de Rust-API-bronmap (met mod.rs of lib.rs).
- --rs: Uitvoermap voor gegenereerde Rust-enums, routebindings en de dispatcher
- --js: Uitvoermap voor gegenereerde frontend-codecs, endpointfuncties en typeverklaringen
- --runtime: Importpad voor de frontend-runtime in de gegenereerde code; standaard ./_.js
- --icode-pkg: de importpakketnaam voor de icode-baserauntime in de gegenereerde code; standaard @i18n.site/icode.
- --bigint-type: koppelt een opgegeven typealias aan de BigInt-codec (u64n of i64n); ondersteunt door komma's gescheiden waarden of herhaalde vlaggen.

### Incrementeel stabiele enums en generatie van argumentstructuren

Elke scan leest eerst de bestaande gegenereerde bestanden en aligneert de nummering op basis van de volledige functienaam; nieuwe functies krijgen het volgende opeenvolgende nummer, verwijderde functies behouden hun nummer als commentaarplaceholder die nooit wordt hergebruikt, en een herstelde functie met dezelfde naam blijft het oorspronkelijke nummer gebruiken, waardoor protocolcompatibiliteit tussen versies wordt gewaarborgd tijdens grijze releases en hot restarts:

```rust
// NIET BEWERKEN, GEGENEREERD DOOR hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Voor argumenten van bedrijfsfuncties (exclusief frameworkparameters) gelden automatisch de volgende regels:

- Nul bedrijfsargumenten: stuur direct een leeg payload; er wordt geen struct gegenereerd.
- Een enkel bedrijfsargument dat al een aangepaste struct is: hergebruik die struct rechtstreeks.
- Enkelvoudige scalaire, container- of enum-invoerparameters, evenals functies met meerdere parameters, synthetiseren automatisch een verborgen invoerstruct in het gegenereerde bestand om icode-metadata en trailing-annotaties te dragen, waardoor optionele parameters eenvoudig aan het einde kunnen worden toegevoegd zonder compatibiliteit met oudere clients te verbreken.
- Als een bedrijfsfunctie argumenten als &str of &[u8] accepteert, draagt de gegenereerde argumentstruct automatisch lifetime-parameters en leent uit de requestbuffer met zero-copy-decoding; opeenvolgende Option-parameters aan het einde worden automatisch voorzien van icode-standaardwaardemarkeringen.

### Tracking en validatie van typebereikbaarheid

De scanner begint bij de root-interface-types die door elke route worden blootgesteld en traceert omlaag via argumenten, retourwaarden, StreamTx-items en bedrijfsfouten om aangepaste structs, enums en type-aliassen te volgen die over modules en de workspace heen worden gerefereerd:

- Alleen types die daadwerkelijk bereikbaar zijn vanaf de interface worden gegenereerd; interne privé-datastructuren worden niet aan de frontend blootgesteld.
- Generieke structs worden gemonomorfiseerd per typeargument van de interface; type-aliassen worden transparant opgelost.
- Attributen voor het overslaan op veldniveau en const-standaardwaarden worden gesynchroniseerd; als een standaardwaarde een complexe expressie bevat die niet statisch kan worden geëvalueerd, wordt een scanfase-fout gerapporteerd.
- Voor gehele getallen die volledige 64-bits-precisie vereisen, mapt --bigint-type een opgegeven alias naar de BigInt-codec om precisieverlies door dubbelprecisie-floats in de browser te voorkomen.
- Als een bereikbaar aangepast type de icode Encode- of Decode-derive mist, rapporteert de scanfase een fout met het exacte bestandspad.

### Structuur van JS-artefacten en doorgeven van commentaar

In navolging van de statische compilatiestijl van [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) wordt de frontend-codegeneratie geïmplementeerd in pure Rust, zonder afhankelijkheid van een host-Node- of Bun-runtime:

- Structs en tuples behouden hun compacte positionele-arrayrepresentatie; tijdens de compilatie worden herhaaldelijk gebruikte native combinators geëxtraheerd naar gedeelde _e.js- en _d.js-bestanden; types met dezelfde wire-signatuur worden automatisch ge-hergeëxporteerd voor hergebruik, waardoor de bundler tree-shaking op aanvraag kan toepassen.
- Voor elke struct wordt tegelijkertijd een constant object met veldindices gegenereerd, dat zowel array-destructuring als naamgebaseerde veldtoegang via indexconstanten ondersteunt, zonder enige overhead door objectomhulling.
- Enums zonder payload genereren benoemde constante integer-objecten; enums met payload genereren gediscrimineerde tuple-unions; bedrijfsfout-enums en -structs worden automatisch gekoppeld aan de foutdecoder van de bijbehorende aanroep.
- Elk interfacebestand importeert de basisaanroepprimitieven uit ./_.js, waarbij automatisch de functie-ID, de input-encoder, de output-decoder en de foutdecoder worden gebonden.
- Het genereert ook synchroon volledige .d.ts-declaratiebestanden, waarbij TypeScript-genaamde tupels worden gebruikt om alle veldnamen, constante veldindex-types en enumvariantdefinities te behouden.
- Extraheert doc-commentaren uit Rust-broncode en geeft deze automatisch door aan functies, parameters, structs, velden en enumvarianten in de gegenereerde .js- en .d.ts-bestanden.

## Frontend-ergonomie

### Runtimeconfiguratie

De frontend-runtime ./_.js exporteert State, StatusError en de volgende hooks voor omgevingsconfiguratie:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Stel het API-basisadres of routeprefix in
setBase('/api')

// Optioneel: pas de batchlimiet aan (standaard: maximaal 64 items en 256 KiB per batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registreer asynchrone logica voor een CAPTCHA-popup; elke trigger roept deze afzonderlijk aan zonder samenvoegen
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registreer een globale hook voor statuscodes; de retourwaarde kan worden gebruikt om de registratie ongedaan te maken.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Zakelijke aanroepen en automatische batching

Gegenereerde frontendfuncties gedragen zich identiek aan reguliere asynchrone functies; de runtime onderhoudt een wachtrij per route en ondersteunt het doorgeven van signalen en headers via een optionele achtergestelde parameter:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Aanroepen naar dezelfde route binnen dezelfde event loop worden automatisch via microtasks samengevoegd tot één PUT
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Velden kunnen worden benaderd via destructuring of struct-indexconstanten, zonder extra wrapperobjecten
const [uid, name] = user
console.log(uid, name, user[User.name])

// Sterk getypeerde zakelijke fouten worden automatisch gedecodeerd en vervolgens gegenereerd
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Server-side streaming-pushes retourneren een AsyncIterable en ondersteunen actieve annulering via AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Regels voor batching en directe verzending:

- Unaire aanroepen op dezelfde route worden in de wachtrij geplaatst, en op het eerste item wordt een microtask gepland om de wachtrij in bulk te legen; wanneer het aantal wachtrij-items of het gecodeerde aantal bytes de limiet bereikt, wordt de batch onmiddellijk verzonden.
- Herhaalaanroepen met de captcha-header c, overmatige payloads die de byte-drempel van een enkele batch overschrijden, en server-side streamingaanroepen omzeilen automatisch de batchwachtrij en voeren onafhankelijke PUT-verzoeken uit, zodat een annulering aan de frontend van een streamingverzoek kortdurende aanroepen in dezelfde batch niet per ongeluk voorbarig afbreekt.

## Dynamische certificaatcache

Voor TLS- en QUIC-scenario's met meerdere domeinen, biedt dit een contract voor het laden van certificaten en een single-core, lock-free cache:

- Ontkoppelde opslagadaptatie: hio_cert_trait::CertLoader vereist geen Send-bound, waardoor de onderliggende laag een thread-lokale verbindingenpool rechtstreeks kan aanhouden; load accepteert een optionele SNI (geeft CertScope::Default terug wanneer SNI ontbreekt) en ondersteunt Exact- en Wildcard-scope's.
- Gelijktijdige coalescentie en evictie: hio_cert::CertStore wordt gedeeld via een per-core Rc; gelijktijdige koude laden voor hetzelfde domein worden samengevoegd tot een enkele upstream-ophaling met timeoutbeheersing; ondersteunt S3-FIFO- en LRU-evictiebeleid, negatieve caching voor lege resultaten en fouten, en periodieke opruiming op de achtergrond.
- Verwijdering die veilig is bij verlopen: wanneer een verlopen certificaat wordt gedetecteerd, wordt een ExpiredCert met de SHA-256-fingerprint van het bladcertificaat doorgegeven aan CertLoader::remove, waardoor onbedoelde verwijdering van een nieuw uitgegeven certificaat tijdens gelijktijdige vernieuwing wordt voorkomen.
- Hergebruik over protocollen heen: dezelfde CertStore genereert en cacheert TCP- en QUIC-serverconfiguraties via resolve_tcp en resolve_quic conform de geconfigureerde ALPN-lijsten, en implementeert de SniResolve-interface voor directe integratie met de TLS-handshake.

## Soepele afsluiting en herstarts zonder onderbreking

### Afsluitingssignalen en connection draining

De server monitort interrupt- en terminatiesignalen via hio_signal::ShutdownFlag (Server::with_shutdown_flag of de façade Server::with_ctrl_c):

- Bij ontvangst van het signaal wordt onmiddellijk gestopt met het accepteren van nieuwe verbindingen, en worden inactieve, langlopende verbindingen gewekt en gesloten; tegelijkertijd worden GOAWAY-frames naar actieve HTTP/2- en HTTP/3-verbindingen verzonden om clients te informeren over de migratie.
- Wacht tot lopende verzoeken en actieve streams op natuurlijke wijze zijn voltooid binnen het drain_timeout-tijdvenster, waarna de resterende verbindingen soepel worden teruggenomen en het proces bij timeout wordt beëindigd.

### Linux-hot restart en systemd-integratie

Gericht op een Linux-architectuur met per-core onafhankelijke event-loops, werken hio_restart en hio_quic_dcid samen om een hot restart zonder pakketverlies te realiseren:

- Verkeerssplitsing op kernelniveau en TCP-migratie: elke worker-core luistert naar de poort via SO_REUSEPORT; op Linux creëert KernelRouter een gedeelde map en hecht een BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Zodra de nieuwe instantie gereed is, wordt de active_gen-generatie omgeschakeld om nieuwe verbindingen naar het nieuwe proces te routeren, terwijl net.ipv4.tcp_migrate_req handshake-verbindingen die nog niet door accept zijn opgehaald, migreert.
- DCID-gebaseerde QUIC-routing: de QUIC-server codeert de magische versie, het generatienummer en de worker-core-ID in de bestemmingsverbindingenidentificator DcidRoute. Tijdens het upgradevenster routeert het eBPF-programma handshake-pakketten met lange header naar de nieuwe generatie, en datapakketten met een korte header die de oude generatie dragen, terug naar de bijbehorende core van het oude proces; dit proces werkt mee door een HTTP/3 GOAWAY af te geven om de clientmigratie te begeleiden.
- Coördinatiestroom van systemd: de service-eenheid gebruikt de modus Type=notify; SdNotify rapporteert de statussen Ready, Reloading en Stopping aan systemd en draagt de BPF-map-bestandsdescriptor over via een Unix-domeinsocet voordat de oude instantie wordt geïnformeerd om de verbindingen af te ronden.
- Fallback voor ontwikkelingsmachines en beperkte omgevingen: op macOS of in omgevingen zonder de privileges CAP_BPF / CAP_NET_ADMIN schakelt het systeem automatisch over op het overdragen van de luisterende bestandsdescriptor via een Unix-domeinsocet met SCM_RIGHTS (handoff_listener) en voltooxt het afronden van verbindingen in combinatie met GOAWAY.

## Deze werkruimte bouwen

De crates zijn via een `path`-vereiste afhankelijk van de runtime, naast een `version`-vereiste uit het register; daarom moet een checkout van [hio](https://atomgit.com/net3/hio) naast deze repository staan. `cargo publish` verwijdert het pad en behoudt de versievereiste, waardoor de lokale structuur de release niet beïnvloedt.
