# hio_api

Ett enhetligt HTTP (HTTP/1.1, HTTP/2, HTTP/3)-ramverk för dynamisk certifikatcache och strömbaserad batchbearbetning, byggt på hios trådspecifika asynkrona körtid och [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kolumnär binärkodek.

Alla RPC-anrop använder PUT enhetligt; indata, utdata och affärsfel kodas alla med icode. En begäran stödjer multiplexade samtidiga anrop och serverbaserad strömmande push, och en inkrementell enum samt ett anropande moduler på webbläsarsidan genereras automatiskt via ren konventionsbaserad, makrolös skanning.

## Designmål

- Enhetlig multiprotokollserver: HTTP/1.1 tillhandahålls som standard, medan TLS, HTTP/2 (fullt eget QUIC) och HTTP/3 aktiveras efter behov via features, vilket ger en enhetlig abstraktion för ruttning och strömmande svar.
- Trådspecifik låsfri arkitektur: Ärver hios kärnens exklusiva evenemangslöpsmodell; varmpasser introducerar inga lås mellan kärnor, atomära operationer eller boxning vid dynamisk dispatch, och mellantjänstkedjan monomorfiseras vid kompilerings tid.
- Grupperad batchbearbetning och multiplexad strömning: Stödjer montering av oberoende mellantjänster på routes. Samtidiga anrop till samma route paketeras i en enda PUT; servern utför dem samtidigt och skriver tillbaka i färdigställdningsordning via explicit ramavgränsad strömning, samt stödjer kontinuerliga serverbaserade pushes för ett enskilt anrop.
- Write-head-spärrmekanism: kodgeneratorn skannar gränssnittsignaturer vid kompilerings tid efter SetCookie och SetHeader och genererar RpcHandler::writes_head. Servern försenar skickandet av svarsraster tills alla write-head-anrop är slutförda, slår sedan ihop rasterna och återupptar den strömmande utmatningen.
- Låsfri dynamisk certifikatcache för en kärna: läser in efter behov baserat på SNI och konsoliderar samtidiga begäranden, stödjer jokerteckensdelning och utgångs-kallbackar. Samma cache-instans genererar respektive TCP- och QUIC-serverkonfigurationer baserat på ALPN.
- Ren konventionsbaserad, makrolös kodgenerering: Använder Rusts syntaxanalys för att skanna konventionskatalogen och publika asynkrona funktioner, underhåller inkrementellt en funktionsenumeration med aldrig återanvända ID:n och en dispatcher, och genererar efter behov trädavlägsningsbara JS-moduler samt fullständiga typdeklarationer i linje med [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Sömlös automatisk batchning och CAPTCHA-omförsök: Webbläsarrundtidens körningsmiljö batchar automatiskt mikrouppgifter per rutt; strömmande anrop på serversidan skickas oberoende av varandra och stöder avbrytning. När en CAPTCHA-statuskod utlöses slås popup-fönster inte samman – varje anrop försöks om individuellt med autentiseringsuppgifter som returneras via begäranderubriker.
- Omstart utan avbrott och graciös nedstängning: integrerar en ShutdownFlag-signal för avtappning och tillhandahåller ett flöde för varm omstart utan paketförlust på Linux i samordning med systemd, vilket omfattar TCP-migrering och QUIC-routing på kärnnivå baserad på DCID-kodning.

## Modulstruktur

Detta arbetsutrymme innehåller endast RPC-sviten på översta nivån:

- core (hio_api_core): Den icode-baserade kärnan för strömmande batchbearbetning, som definierar explicit svarsinramning, statuskoder för State, begärandekontexten Ctx och egenskapsåtkomst, extraherare-cachning per batch, skrivhuvudbarriären RpcHandler::writes_head samt StreamTx.
- cookie (hio_api_cookie): Middleware för enhetscookies och extraherare för DeviceId; en enda i-cookie bär en identifierare med fast längd och ett utfärdandedatum.
- captcha (hio_api_captcha): Extraherare för autentiseringsuppgifter vid Captcha-omförsök, som avkodar den ofyllda base64url-kodningen i c-rubriken.
- gen (hio_api_gen / hio-api-gen): ett kommandoradsverktyg för skanning av Rust-syntax och kodgenerering som tolkar argument via clap_args och producerar en inkrementellt stabil Func-uppräkning, en dispatcher på serversidan, kodekmoduler för frontend samt typdeklarationer.
- js: körningsmiljön på webbläsarsidan _.js, som tillhandahåller en mikrouppgiftsbaserad automatiskt sammanslående batchkö, strömmande ramtolkning, oberoende captcha-omförsök samt statuskodshakar.

## Ergonomi på serversidan

### Gränssnittsdefinition enbart genom konventioner, utan makron

I enlighet med katalogkonventionerna i [hpc](https://github.com/i18n-site/hpc) skannas publika undermoduler under rotkatalogen och motsvarar ruttgrupper; publika asynkrona funktioner i en undermodul exponeras direkt som gränssnitt utan att affärsfunktioner behöver förses med procedurmakro-annoteringar.

Katalogmappningen ser till exempel ut så här:

- pub mod pub_api i api/mod.rs exponeras som ruttmodulen gen::pub_api
- pub async fn signin i api/auth.rs exponeras som ett gränssnitt under den gruppen.

Parametrar klassificeras automatiskt efter typ under syntaxanalysen:

- Ramverkets primitiver och handtag, inklusive &Ctx, SetCookie, SetHeader och StreamTx, ingår inte i frontendens parameterlista.
- Extraherare deklareras enhetligt via Ext, t.ex. Ext(user): Ext<AuthUser>; affärstyper använder fullständiga sökvägar, t.ex. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, och extraheras automatiskt av serverkontexten.
- Alla återstående parametrar mappas till anropsargument på frontenden i deklarationsordning, och hela nyttolasten överförs som icode.

Exempel på affärsfunktion:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#\[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#\[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// Enkelriktat anrop: utelämna den andra generiska parametern när ingen anpassad feltyp behövs.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Anpassade extraherare och starkt typade affärsfel.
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

// Skriv-huvud-gränssnitt: markeras som true i den genererade writes_head när signaturen inkluderar SetCookie eller SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Returnerar en CAPTCHA-statuskod med en valfri utmaningsnyttolast.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Affärsfel konverteras automatiskt till starkt typade felramar via ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Serverbaserad streaming-push: skicka kontinuerligt poster via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // När klienten kopplar av returnerar send ett fel; avsluta omedelbart och frigör den uppströms uppgiften.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extraherare och cachning inom batch

Samtidiga anrop inom samma batch delar begäranskontexten Ctx. När en anpassad extraherare implementerar Extract cachas den via TypeId i trådlokala kontexten inom batchen, vilket förhindrar att flera samtidiga delanrop onödigt frågar efter inloggningsstatus eller databasen.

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
      // Avbryt det aktuella delanropet direkt med en ramverksstatuskod.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Skrivheaders-spärr och samtidig exekvering

HTTP-responsens headers måste skickas före den första kroppschunken; annars kan servern inte längre skicka Set-Cookie.

Kodgeneratorn producerar RpcHandler::writes_head(&self, func_id: u32) -> bool baserat på affärsfunktionernas signaturer; servern byter utskickningsläge beroende på om batchen innehåller anrop som skriver headers:

- För en normal batch utan gränssnitt som skriver headers rensar det yttersta middleware-lagret omedelbart HTTP-responsens headers efter att de skrivits; delanrop exekveras samtidigt och skriver tillbaka ramar i färdigställandeordning.
- När batchen innehåller gränssnitt som skriver headers startar alla delanrop fortfarande samtidigt, men rensning av HTTP-responsens headers skjuts upp tills alla anrop som skriver headers har slutförts; ramar från normala anrop som slutförts tidigare lagras i en minnesbuffert. När det sista anropet som skriver headers slutförs eller avslutas i förtid, slås responsens headers samman och skickas omedelbart, bufferten töms och direkt strömmad utmatning återupptas.

### Routing, middleware och start

Routing använder kedjebaserad generisk sammansättning och stöder samexistens av vanliga HTTP-rutter och grupperade batchbearbetningsrutter; alla rutter och middleware monomorfiseras vid kompilering utan overhead från dynamisk dispatch. Lager omsluter från inre till yttre i registreringsordning; senare registrerade lager ligger på utsidan och tar emot anrop först.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Offentlig grupp: montera middleware för enhetsidentifierarens Cookie
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Autentiseringsgrupp: fäst valfritt oberoende middleware innan sammanslagning med huvudruten
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Vanlig HTTP-rutt.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Delade yttre middleware-lager.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Enhetskakor över ursprung kräver att autentiseringsuppgifter aktiveras explicit
        .with_credential(true)
        // Rubriken för captcha-omförsök kräver explicit tillåtelse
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

Den underliggande hio_srv::Server tillhandahåller drivrutins-eksplicita ingångspunkter Server::on(core, addr) och Server::with_listener(listener); när h3-funktionen är aktiverad tillåter with_alt_svc och serve_h3(app, h3_cfg) att HTTP/1.1, HTTP/2 och HTTP/3 serveras samtidigt på samma port, med delad routing, middleware och avstängningsflagga.

### Middleware och anfrågeverktyg

Destillerat från [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) och [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) till trådlokala middleware och extraherare. Enhetskakor tillhandahålls av `hio_api_cookie`, allmänna HTTP-middleware av `hio_srv_mw` och captcha-autentiseringsuppgifter av `hio_api_captcha`:

- CookieI: använder en enda i-kaka vars värde är en sextonbytes enhetsidentifierare plus ett fast fyroteckens utfärdandedatum; om den saknas eller är felaktigt formaterad genereras slumpmässiga bytes och levereras base64url-kodade, med attributen HttpOnly, Secure, Path=/, Partitioned och en maximal giltighetstid på fyrahundra dagar.
- Automatisk förnyelse: när utfärdandedatumet överskrider det standardmässiga förnyelseintervallet på cirka 12 dagar eller ligger i framtiden, utfärdas samma i på nytt med ett uppdaterat utfärdandedatum; ingen svarsrubrik skrivs för anfrågor inom intervallet. Kantproxyn använder de första 22 tecknen som en stabil routingnyckel.
- Domänpolicy: standardvärdet är CookieDomain::AUTO_TLD, som extraherar den avslutande publika suffixetiketten från anfrågans Host (justerbart via with_tld_level); CookieDomain::fixed för en specificerad fast domän och CookieDomain::HOST_ONLY för att begränsa till den aktuella Host stöds också.
- RealIp: proxyrubriker är inte betrodda som standard; efter anrop av .trusted() bestäms klientens verkliga adress i prioriteringsordningen CF-Connecting-IP, X-Real-IP, X-Forwarded-For, med fallback till peer-anslutningsadressen om ingen rubrik matchar eller om tillit inte är aktiverad.
- CaptchaToken: läser base64url-kodad captcha-autentiseringsuppgift från omförsöksrubriken c och injicerar den i kontexten för API-verifiering.
- Cors: stöder CorsOrigin::Any, CorsOrigin::Echo och CorsOrigin::Fixed; fångar automatiskt upp OPTIONS-preflight-förfrågningar och returnerar 204; som standard tillåts endast content-type, och captcha-headern läggs till via allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: validerar gränsen för förfrågningskroppens storlek i byte på middleware-steget och returnerar 413 Payload Too Large när gränsen överskrids.
- TraceLog: när det motsvarande Info-loggmålet är aktiverat registreras varje förfrågans metod, sökväg, statuskod, peer-adress och varaktighet i mikrosekunder.

## Wire-protokoll och statuskoder

### Ramning av förfrågningar och svar

Förfrågningsmetoden är fastställd till PUT; kroppen är en enda icode-kodad CallLi:

- id_li: en lista över anropssekvensnummer; sekvensnumren är unika inom samma batch.
- func_li: Lista över funktionsenum-ordinaler
- arg_li: Lista över icode-kodade byte-payloads för de motsvarande argumenten

Svaret returnerar HTTP 200 och använder explicit längdbaserad ramning inom HTTP/1.1 Transfer-Encoding: chunked eller DATA-strömmen i HTTP/2 och HTTP/3; tolkningen är oberoende av transportlagrets segmenteringsgränser:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Inom samma batch skrivs olika call_ids tillbaka i faktisk slutföringsordning; en server-side-streamingändpunkt skickar flera på varandra följande StreamItem-ramar för samma call_id, följt av en StreamEnd- eller felram. När call_id är 0 indikerar det ett ramningsfel på batchnivå, såsom avkodningsfel, räkningsoverflöde eller överskriden storleksgräns.

### Definitioner av statuskoder

Den underliggande representationen använder u8 för enskilda anropsstatusar; ramverket reserverar följande semantik:

- Ok: Unärt anrop lyckades; payload är icode-bytena för returvärdet
- StreamItem: Enskilt strömdatadatum; payload är icode-bytena för elementtypen
- StreamEnd: Strömning slutfördes normalt; payload är tom
- Err: Fel på affärslaget returneras; payload är icode-bytena för slutpunktens feltyp
- Captcha: Mänsklig verifiering krävs; payload är valfri captcha-utmaningsdata
- NeedSignin: Inte inloggad eller sessionen har löpt ut
- NoPermission: Otillräckliga behörigheter
- RateLimit: Hastighetsgräns utlöst
- MissFunc: Funktionsordinal hittades inte eller har tagits ur drift
- ArgsInvalid: misslyckad avkodning av förfrågningskroppen, indataargumenten eller captcha-förfrågningsheadern.
- BatchLimit: Anropsantal eller payloadstorlek per batch har överskridit gränsen
- Internal: Oväntat internt serverfel
- MiddlewareErr: Middleware avvisade eller misslyckades med att exekvera

### Återförsöksmekanism för Captcha

När flera samtidiga underanrop triggar Captcha samtidigt, sammanfogar framsidan inte captcha-frågorna; istället anropas den av användaren registrerade asynkrona captcha-funktionen oberoende för varje call_id, varefter en enda PUT-anfördragnings... skickas igen med base64url-beviset i HTTP-anfördragnings...huvudet `c` direkt till servern.

## Kodgenerering och inkrementell utveckling

### Skanning och CLI-argument

Verktyget CLI parsar argumenten via clap_args och skannar offentliga moduler och funktioner under en angiven källkatalog:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Positionellt argument: sökväg till Rust-API:s källkatalog (innehåller mod.rs eller lib.rs).
- --rs: Utmatningskatalog för genererade Rust-enumereringar, routesbindingar och dispatchern
- --js: Utmatningskatalog för genererade framsideskoder, ändpunktsfunktioner och typdeklarationer
- --runtime: Import-sökväg för framsideruntiden i genererad kod; standard är ./_.js
- --icode-pkg: importpaketets namn för icodes grundruntid i genererad kod; standard är @i18n.site/icode.
- --bigint-type: avbildar ett angivet typalias till BigInt-kodare (u64n eller i64n); stöder kommaseparerade värden eller upprepade flaggor.

### Inkrementellt stabila enumereringar och argumentstruktgenerering

Varje skanning läser först de befintliga genererade filerna och justerar numreringen efter funktionens fullständiga namn; nya funktioner får nästa sekvensnummer, raderade funktioner behåller sitt nummer som en kommentarplatshållare som aldrig återanvänds, och en återställd funktion med samma namn fortsätter att använda sitt ursprungsnummer, vilket säkerställer protokollkompatibilitet mellan versioner under gråsläpp och varma omdenstartar:

```rust
// REDIGERA INTE, GENERERAD AV hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

För affärsfunktionernas argument (med undantag för ramverkarparametrar) tillämpas följande regler automatiskt:

- Noll affärsargument: skicka en tom last direkt; ingen struktur genereras.
- Ett ensamt affärsargument som redan är en anpassad struktur: återanvänd den strukturen direkt.
- Ensamma skalär-, behållar- eller enum-inmatningsparametrar, liksom funktioner med flera parametrar, syntetiserar automatiskt en dold inmatningsstruktur i den genererade filen för att bära icode-metadata med avslutande anteckningar, vilket underlättar att lägga till valfria parametrar i slutet senare utan att bryta kompatibiliteten för äldre klienter.
- Om en affärsfunktion accepterar argument som &str eller &[u8], bär den genererade argumentstrukturen automatiskt livstidsparametrar och lånar från begäranbufferten med nollkopieringsavkodning; efterföljande konsekutiva Option-parametrar annoteras automatiskt med icode-markörer för standardvärden.

### Spårning och validering av typåtkomlighet

Skannern utgår från de rotnivågränssnittstyper som exponeras av varje rutt och spårar nedåt genom argument, returvärden, StreamTx-poster och affärsfel för att följa anpassade strukturer, enumereringar och typaliaser som refereras över moduler och arbetsutrymmet:

- Endast typer som faktiskt är nåbara från gränssnittet genereras; interna privata datastrukturer exponeras inte för frontenden.
- Generiska strukturer monomorfiseras per gränssnittstypsargument; typaliaser lösas transparent.
- Attribut för fältnivå-hoppa över och konstanta standardvärden synkroniseras; om ett standardvärde innehåller ett komplext uttryck som inte kan utvärderas på den statiska sidan rapporteras ett fel vid skanningstillfället.
- För heltalstyper som kräver full sextiofyra bitars precision mappar --bigint-type en angiven alias till BigInt-kodaren för att undvika precisionsförlust från webbläsarens flyttal med dubbelprecision.
- Om en nåbar anpassad typ saknar derive-attrubuten icode Encode eller Decode rapporterar skanningsfasen ett fel med den exakta sökvägen till filen.

### JS-artefakters struktur och passning av kommentarer

I enlighet med den statiska kompileringstilen i [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) implementeras frontendkodgenerering i ren Rust utan beroende av en värd-Node- eller Bun-runtime:

- Strukturer och tupler behåller sin kompakta representationsform som positionsbaserade arrayer; vid kompilering extraheras upprepningat använda nativa kombinatorer till delade _e.js och _d.js; typer med samma trådsignatur återexporteras automatiskt för återanvändning, vilket möjliggör trädskakning av bundlern vid behov.
- Ett konstant objekt med fältindex genereras i synk med varje struktur och stöder både destrukturering av arrayer och namnbaserad fältåtkomst via indexkonstanter, utan någon overhead från objektinneslutning.
- Enumereringar utan nyttolast genererar namngivna heltalskonstantobjekt; enumereringar med nyttolast genererar diskriminerade tupelföreningar; affärsfelsenumereringar och -strukturer bindes automatiskt till felavkodaren för motsvarande anrop.
- Varje gränssnittsfil importerar de grundläggande anropsprimitiverna från ./_.js och binder automatiskt funktions-ID:t, indatakodaren, utdataavkodaren och felavkodaren.
- Den genererar även synkront kompletta .d.ts-deklarationsfiler och använder TypeScript-namngivna tupler för att bevara alla fältnamn, fältindexkonstanters typer samt enumvariantdefinitioner.
- Extraherar dokkommentar från Rust-källan och skickar dem automatiskt vidare till funktioner, parametrar, strukturer, fält och enumvarianter i de genererade .js- och .d.ts-filerna.

## Frontend-ergonomi

### Driftkonfiguration

Frontendruntime:n ./_.js exporterar State, StatusError samt följande konfigurationshookar för miljön:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Ange API:ns basadress eller ruteförfixa
setBase('/api')

// Valfritt: justera partigränsen (standard: upp till 64 objekt och 256 KiB per part).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registrera asynkron CAPTCHA-poppupslogik; varje aktivering kallar den separat utan sammanfogning
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registrera en global statuskodshook; returvärdet kan användas för att avregistrera.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Affärsanrop och automatisk batchning

De genererade frontendfunktionerna beter sig på samma sätt som vanliga asynkrona funktioner; runtime underhåller en kö per rutt och stödjer att skicka signal och headrar via en valfri avslutande parameter:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Anrop till samma rutt inom samma eventloop slås automatiskt ihop till en enda PUT via microtasks
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Fält kan åtkommas via destrukturering eller struct-indexkonstanter, utan extra wrapperobjekt
const [uid, name] = user
console.log(uid, name, user[User.name])

// Stärkt typade affärsfel dekodas automatiskt och kastas sedan
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Serverströmmande pushar returnerar en AsyncIterable och stödjer aktiv avbrytning via AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Batchnings- och sändningsregler:

- Enkelanrop till samma rutt lagras i kön, och en microtask schemaläggs vid det första elementet för att töma kön i ett parti; när antalet objekt i kön eller det kodade byteantalet når gränsen skickas batchen omedelbart.
- Återstartsanrop som bär captcha-huvudet c, överdimensionerade laster som överskrider bytegränsen för en enskild batch, samt serverbaserade strömande anrop kringgår automatiskt batch-kön och utför oberoende PUT-anrop, vilket förhindrar att ett frontend-avbrott av ett strömande anrop oavsiktligt avbryter korta anrop i samma batch.

## Dynamisk certifikatcache

För multidomän-TLS- och QUIC-scenarion tillhandahåller den ett certifikatinläsningskontrakt samt en spärlös cache för en enskild kärna:

- Avkopplad lagringsanpassning: hio_cert_trait::CertLoader kräver ingen Send-gräns, så underlaget kan direkt hålla en trådlokal anslutningspool; load accepterar ett valfritt SNI (returnerar CertScope::Default när SNI saknas) och stöder Exact- och Wildcard-omfattningar.
- Samtidig sammanförning och utplackning: hio_cert::CertStore delas via en per-kärna Rc; samtidiga kalla laddningar för samma domän sammanförs till en enskild upströmsinhämtning med tidsgränsskontroll; stöder S3-FIFO- och LRU-utplackningspolicyer, negativ cachning för tomma resultat och fel, samt periodisk rensning i bakgrunden.
- Utgångsskyddad borttagning: när ett utgått certifikat detekteras, skickas ett ExpiredCert innehållande bladcertifikatets SHA-256-fingeravtryck till CertLoader::remove, vilket förhindrar oavsiktlig borttagning av ett nyligen utfärdat certifikat vid samtidigt förnyande.
- Återanvändning mellan protokoll: samma CertStore genererar och cachar TCP- och QUIC-serverkonfigurationer via resolve_tcp och resolve_quic enligt de konfigurerade ALPN-listorna, samt implementerar SniResolve-gränssnittet för direkt integration med TLS-handskakten.

## Len avstängning och nystart utan avbrott

### Avstängningssignaler och anslutningsdrainage

Servern övervakar avbrotts- och avslutningssignaler via hio_signal::

- När signalen mottas, sluta omedelbart att acceptera nya anslutningar, väck och stäng inaktiva långlivade anslutningar; skicka samtidigt GOAWAY-ramar till aktiva HTTP/2- och HTTP/3-anslutningar för att meddela klienter att migrera.
- Vänta tills pågående förfrågningar och aktiva strömmar slutförs naturligt inom drain_timeout-fönstret, återta sedan smidigt återstående anslutningar och avsluta processen vid tidslöpte.

### Linux hot restart och systemd-integration

Riktad mot en Linux-arkitektur med oberoende event-loop per kärna, samverkar hio_restart och hio_quic_dcid för att uppnå hot restart utan paketförlust:

- Kärnnivåbaserad trafikdelning och TCP-migrering: varje arbetskärna lyssnar på porten via SO_REUSEPORT; på Linux skapar KernelRouter en delad mappning och ansluter ett BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). När den nya instansen är redo byts active_gen-generationen för att dirigera nya anslutningar till den nya processen, medan net.ipv4.tcp_migrate_req migrerar handskakningsanslutningar som ännu inte har hämtats av accept.
- DCID-baserad QUIC-routing: QUIC-servern kodar den magiska versionen, generationsnumret och arbetskärnans ID i destinationsanslutningsidentifieraren DcidRoute. Under uppgraderingsfönstret dirigerar eBPF-programmet handskakningspaket med lång rubrik till den nya generationen och datapaket med kort rubrik som bär den gamla generationen tillbaka till motsvarande kärna i den gamla processen, som samarbetar genom att skicka en HTTP/3 GOAWAY för att vägleda klientens migrering.
- systemd-koordineringsflöde: tjänstenheten använder läget Type=notify; SdNotify rapporterar statusen Ready, Reloading och Stopping till systemd och överlämnar BPF-mappningens filbeskrivare via en Unix-domänsocket innan den meddelar den gamla instansen att dränera.
- Fallback för utvecklingsmaskiner och begränsade miljöer: på macOS eller i miljöer som saknar behörigheterna CAP_BPF / CAP_NET_ADMIN nedgraderas systemet automatiskt till att överlämna den lyssnande filbeskrivaren via en Unix-domänsocket med SCM_RIGHTS (handoff_listener) och slutför anslutningsdräneringen i samverkan med GOAWAY.

## Bygga detta arbetsområde

Cratesen beror på runtime-miljön genom ett `path`-krav vid sidan av ett `version`-krav i registret, så en utcheckad kopia av [hio](https://atomgit.com/net3/hio) måste ligga bredvid detta arkiv. `cargo publish` tar bort sökvägskravet och behåller versionskravet, så den lokala layouten påverkar inte releasen.
