# hio_api

Ein einheitliches Framework für HTTP (HTTP/1.1, HTTP/2, HTTP/3), dynamisches Zertifikats-Caching und gestreamte Stapelverarbeitung, das auf der threadlokalen asynchronen Laufzeitumgebung von hio und dem spaltenbasierten Binär-Codec [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) aufbaut.

Alle RPC-Anfragen verwenden einheitlich PUT; Eingaben, Ausgaben und geschäftliche Fehler werden sämtlich mit icode kodiert. Eine einzelne Anfrage unterstützt gemultiplext gleichzeitige Aufrufe sowie serverseitiges gestreamtes Pushen. Ein inkrementelles Enum und ein browserseitiges Aufrufmodul werden automatisch durch rein konventionsbasiertes, makrofreies Scannen generiert.

## Designziele

- Einheitlicher Multi-Protokoll-Server: HTTP/1.1 wird standardmäßig bereitgestellt, während TLS, HTTP/2 (mit vollständig eigenem QUIC) und HTTP/3 bei Bedarf über Features aktiviert werden und eine konsistente Abstraktion für Routing und gestreamte Antworten bieten.
- Threadlokale, sperrenfreie Architektur: Erbt das pro-Kern-exklusive Event-Loop-Modell von hio; Hot-Pfade verwenden keine kernübergreifenden Sperren, atomaren Operationen oder dynamische Dispatch-Boxing. Die Middleware-Kette wird zur Kompilierzeit monomorphisiert.
- Gruppierte Stapelverarbeitung und gemultiplextes Streaming: Unterstützt das Anhängen unabhängiger Middleware an Routen. Gleichzeitige Aufrufe derselben Route werden in einer einzigen PUT-Anfrage gebündelt; der Server führt sie parallel aus und schreibt die Ergebnisse in der Reihenfolge ihres Abschlusses über explizit rahmendefiniertes Streaming zurück. Zudem werden kontinuierliche serverseitige Pushes für einen einzelnen Aufruf unterstützt.
- Write-Head-Barriere-Mechanismus: Der Codegenerator scannt zur Kompilierzeit Schnittstellensignaturen auf SetCookie oder SetHeader und generiert RpcHandler::writes_head. Der Server verzögert das Senden der Antwort-Header, bis alle Write-Head-Aufrufe abgeschlossen sind, führt die Header anschließend zusammen und setzt die gestreamte Ausgabe fort.
- Einzelkern-basiertes, sperrenfreies dynamisches Zertifikats-Cache: Wird bei Bedarf über SNI geladen und bündelt gleichzeitige Anfragen. Es unterstützt das gemeinsame Nutzen von Wildcard-Zertifikaten sowie Ablauf-Callbacks. Dieselbe Cache-Instanz erzeugt je nach ALPN unterschiedliche Serverkonfigurationen für TCP und QUIC.
- Rein konventionsbasierte, makrofreie Codegenerierung: Nutzt die Rust-Syntaxanalyse, um das Konventionsverzeichnis und öffentliche async-Funktionen zu scannen. Dabei wird inkrementell eine Funktions-Enumeration mit nie wiederverwendeten IDs sowie ein Dispatcher gepflegt. Zudem werden bei Bedarf baumschrumpfende JS-Module und vollständige Typdeklarationen generiert, die auf [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) abgestimmt sind.
- Nahtlose automatische Bündelung und CAPTCHA-Wiederholung: Die Browser-Laufzeitumgebung bündelt Mikroaufgaben pro Route automatisch; serverseitige Streaming-Aufrufe werden unabhängig gesendet und unterstützen Abbrüche. Bei einem CAPTCHA-Statuscode werden Popups nicht zusammengefasst – jeder Aufruf wird einzeln wiederholt, wobei die Anmeldedaten über Anfrage-Header zurückgegeben werden.
- Unterbrechungsfreier Neustart und sanftes Herunterfahren: Integriert ein ShutdownFlag-Signal für das schrittweise Beenden und bietet einen verlustfreien Hot-Restart unter Linux in Abstimmung mit systemd, der die TCP-Migration sowie die QUIC-Weiterleitung auf Kernel-Ebene basierend auf der DCID-Kodierung abdeckt.

## Modulstruktur

Dieser Arbeitsbereich enthält nur die übergeordnete RPC-Suite:

- core (hio_api_core): Der auf icode basierende Kernel für gestreamte Bündelverarbeitung, der explizite Antwortkadrierung, State-Statuscodes, Ctx-Anfragekontexte und Zugriff auf Eigenschaften, Caching von Extraktoren pro Bündel, die RpcHandler::writes_head-Schreibkopf-Barriere sowie StreamTx definiert.
- cookie (hio_api_cookie): Middleware für Geräte-Cookies und Extraktor für DeviceId; ein einzelnes i-Cookie enthält eine festlängige Kennung und ein Ausstellungsdatum.
- captcha (hio_api_captcha): Extraktor für Wiederholungsanmeldedaten bei CAPTCHA, der die ungestützte Base64url im c-Header dekodiert.
- gen (hio_api_gen / hio-api-gen): Ein CLI-Tool zum Scannen der Rust-Syntax und zur Codegenerierung, das Argumente über clap_args analysiert und ein inkrementell stabiles Func-Enum, einen serverseitigen Dispatcher, Frontend-Kodierungsmodule sowie Typerklärungen erzeugt.
- js: Die browserseitige Laufzeitumgebung _.js, die eine auf Mikroaufgaben basierende, automatisch zusammenführende Warteschlange, die Analyse von Streaming-Kadern, unabhängige CAPTCHA-Wiederholungen sowie Hooks für Statuscodes bereitstellt.

## Backend-Ergonomie

### Reine Konvention, Schnittstellendefinition ohne Makros

Entsprechend den Verzeichnisstandards von [hpc](https://github.com/i18n-site/hpc) werden öffentliche Untermodule unterhalb der Root-Verzeichnisebene gescannt und entsprechen Routengruppen; öffentliche async-Funktionen innerhalb eines Untermoduls werden direkt als Schnittstellen bereitgestellt, ohne dass prozedurale Makro-Annotationen für die Geschäftslogik erforderlich sind.

Die Verzeichniszuordnung sieht beispielsweise wie folgt aus:

- pub mod pub_api in api/mod.rs wird als Routing-Modul gen::pub_api bereitgestellt.
- pub async fn signin in api/auth.rs wird als Schnittstelle innerhalb dieser Gruppe bereitgestellt.

Parameter werden während der Syntaxanalyse automatisch nach Typ klassifiziert:

- Framework-Primitiven und Handles, einschließlich &Ctx, SetCookie, SetHeader und StreamTx, werden nicht in die Frontend-Parametereingabe aufgenommen.
- Extractoren werden einheitlich über Ext deklariert, z. B. Ext(user): Ext<AuthUser>; Geschäftstypen verwenden vollständige Pfade, z. B. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, und werden automatisch vom serverseitigen Kontext extrahiert.
- Alle übrigen Parameter werden in der Deklarationsreihenfolge den Argumenten des Frontend-Aufrufs zugeordnet, wobei der gesamte Payload als icode übertragen wird.

Beispiel für eine Geschäftsfunktion:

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

// Unary-Aufruf: Der zweite Generische Parameter wird weggelassen, wenn kein benutzerdefinierter Fehlertyp erforderlich ist.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Benutzerdefinierte Extractoren und stark typisierte Geschäftsfehler.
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

// Write-Head-Schnittstelle: Wird in den generierten writes_head als true markiert, wenn die Signatur SetCookie oder SetHeader enthält
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Gibt einen CAPTCHA-Statuscode mit einem optionalen Challenge-Payload zurück.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Geschäftsfehler werden automatisch über ? in stark typisierte Fehler-Frames umgewandelt.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Serverseitiger Streaming-Push: Sendet kontinuierlich Einträge über StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Wenn der Client die Verbindung trennt, gibt send einen Fehler zurück; sofort beenden und die Upstream-Aufgabe freigeben.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractoren und Intra-Batch-Caching

Gleichzeitige Aufrufe im selben Batch teilen sich den Anfragekontext Ctx. Sobald ein benutzerdefinierter Extractor Extract implementiert, wird er über TypeId im thread-lokalen Kontext innerhalb dieses Batches zwischengespeichert, wodurch vermieden wird, dass mehrere gleichzeitige Sub-Aufrufe redundant den Anmeldezustand oder die Datenbank abfragen.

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
      // Den aktuellen Unteraufruf direkt mit einem Framework-Statuscode abbrechen.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Write-Header-Barriere und parallele Ausführung

HTTP-Response-Header müssen vor dem ersten Body-Chunk gesendet werden; andernfalls kann der Server keine Set-Cookie-Header mehr ausgeben.

Der Code-Generator erzeugt RpcHandler::writes_head(&self, func_id: u32) -> bool basierend auf den Signaturen der Geschäftsfunktionen; der Server wechselt den Ausgabemodus je nachdem, ob der Batch Write-Head-Aufrufe enthält:

- Bei einem normalen Batch ohne Write-Head-Schnittstellen leert die äußerste Middleware die HTTP-Response-Header unmittelbar nach dem Schreiben; Unteraufrufe werden parallel ausgeführt und geben Frames in der Reihenfolge ihres Abschlusses zurück.
- Enthält der Batch Write-Head-Schnittstellen, werden alle Unteraufrufe weiterhin parallel gestartet, jedoch wird das Leeren der HTTP-Response-Header aufgeschoben, bis jeder Write-Head-Aufruf abgeschlossen ist; Frames von früher abgeschlossenen normalen Aufrufen werden in einem Speicherpuffer zwischengespeichert. Sobald der letzte Write-Head-Aufruf abgeschlossen ist oder vorzeitig beendet wird, werden die Response-Header zusammengeführt und sofort gesendet, der Puffer geleert und der direkte Streaming-Ausgabemodus wieder aufgenommen.

### Routing, Middleware und Startvorgang

Das Routing verwendet eine kettenbasierte generische Zusammenstellung und unterstützt das Nebeneinander von einfachen HTTP-Routen sowie gruppierten Batch-Verarbeitungsrouten; alle Routen und Middlewares werden zur Kompilierzeit monomorphisiert, ohne Overhead durch dynamische Dispatch-Operationen. Die Schichten werden in der Registrierungsreihenfolge von innen nach außen umschlossen; später registrierte Schichten liegen außen und empfangen Anfragen zuerst.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Öffentliche Gruppe: Cookie-Middleware für die Geräteidentifikation einbinden
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Auth-Gruppe: optional unabhängige Middleware anhängen, bevor sie in die Hauptroute zusammengeführt wird
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Normale HTTP-Route.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Gemeinsame äußere Middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Geräte-Cookies im Cross-Origin-Bereich erfordern explizit aktivierte Credentials
        .with_credential(true)
        // Der Captcha-Retry-Header erfordert eine explizite Allowlist-Eintragung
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

Der zugrunde liegende hio_srv::Server stellt treiberseitig explizite Einstiegspunkte Server::on(core, addr) und Server::with_listener(listener) bereit; wenn das h3-Feature aktiviert ist, ermöglichen with_alt_svc und serve_h3(app, h3_cfg) das gleichzeitige Bereitstellen von HTTP/1.1, HTTP/2 und HTTP/3 auf demselben Port, wobei dieselbe Routing-Logik, dieselbe Middleware und derselbe Beendigungs-Flag verwendet werden.

### Middleware und Hilfsfunktionen für Anfragen

Abgeleitet aus [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) und [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) zu thread-lokaler Middleware und Extractoren. Device-Cookies werden von `hio_api_cookie` bereitgestellt, allgemeine HTTP-Middleware von `hio_srv_mw` und Captcha-Anmeldeinformationen von `hio_api_captcha`:

- CookieI: verwendet ein einzelnes i-Cookie, dessen Wert eine sechzehn Byte lange Geräte-Kennung plus ein festes vierzeicheniges Ausstellungsdatum ist; fehlt das Cookie oder ist es fehlerhaft, werden zufällige Bytes generiert und base64url-kodiert ausgeliefert, mit den Attributen HttpOnly, Secure, Path=/, Partitioned sowie einer maximalen Gültigkeitsdauer von vierhundert Tagen.
- Automatische Erneuerung: Überschreitet das Ausstellungsdatum das standardmäßige Erneuerungsintervall von etwa 12 Tagen oder liegt es in der Zukunft, wird dasselbe i mit einem aktualisierten Ausstellungsdatum erneut ausgestellt; innerhalb des Intervalls wird für Anfragen kein Antwort-Header geschrieben. Edge-Proxys verwenden die ersten 22 Zeichen als stabile Routing-Kennung.
- Domain-Richtlinie: Standardmäßig wird CookieDomain::AUTO_TLD verwendet, das das nachfolgende Public-Suffix-Label aus dem Host der Anfrage extrahiert (anpassbar über with_tld_level); CookieDomain::fixed für eine festgelegte Domain sowie CookieDomain::HOST_ONLY zur Beschränkung auf den aktuellen Host werden ebenfalls unterstützt.
- RealIp: Proxy-Header werden standardmäßig nicht vertraut; nach Aufruf von .trusted() wird die echte Adresse des Clients in der Prioritätsreihenfolge CF-Connecting-IP, X-Real-IP, X-Forwarded-For ermittelt, wobei bei keinem passenden Header oder deaktiviertem Vertrauen auf die Peer-Verbindungsadresse zurückgegriffen wird.
- CaptchaToken: liest die base64url-kodierte Captcha-Anmeldeinformation aus dem Retry-Header c und fügt sie dem Kontext für die API-Verifizierung hinzu.
- CORS: unterstützt CorsOrigin::Any, CorsOrigin::Echo und CorsOrigin::Fixed; fängt OPTIONS-Preflight-Anfragen automatisch ab und gibt 204 zurück; standardmäßig ist nur content-type erlaubt, der Captcha-Header wird über allow_header(hio_api_captcha::CAPTCHA_HEADER) hinzugefügt.
- BodyLimit: validiert die Byte-Längenbeschränkung des Request-Body auf Middleware-Ebene und liefert bei Überschreitung 413 Payload Too Large.
- TraceLog: Wenn das entsprechende Info-Log-Ziel aktiviert ist, werden für jede Anfrage Methode, Pfad, Statuscode, Gegenparte-Adresse und Mikrosekunden-Dauer aufgezeichnet.

## Wire-Protokoll und Statuscodes

### Framing von Anfragen und Antworten

Die Anfrage-Methode ist auf PUT festgelegt; der Body ist ein einziger icode-kodierter CallLi:

- id_li: Eine Liste von Aufruf-Sequenznummern; Sequenznummern sind innerhalb derselben Charge eindeutig.
- func_li: Liste der Ordinals der Funktions-Enums
- arg_li: Liste der icode-kodierten Byte-Payloads für die entsprechenden Argumente

Die Antwort liefert HTTP 200 und verwendet explizites, längenbasiertes Framing innerhalb von HTTP/1.1 Transfer-Encoding: chunked bzw. dem DATA-Stream von HTTP/2 und HTTP/3; das Parsen ist unabhängig von den Segmentierungsgrenzen der Transportebene:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Innerhalb derselben Charge werden verschiedene call_ids in tatsächlicher Abschlussreihenfolge zurückgeschrieben; ein serverseitiger Streaming-Endpoint emittiert mehrere aufeinanderfolgende StreamItem-Frames für dieselbe call_id, gefolgt von einem StreamEnd- oder Fehlerframe. Ist call_id gleich 0, so deutet dies auf einen Charge-ebene-Framing-Fehler hin, z. B. Decode-Fehler, Zählungsüberlauf oder überschrittene Größenbeschränkung.

### Statuscode-Definitionen

Die zugrundeliegende Repräsentation verwendet u8 für den Status einzelner Aufrufe; das Framework reserviert die folgenden Semantiken:

- Ok: Unary-Aufruf erfolgreich; Payload sind die icode-Bytes des Rückgabewerts
- StreamItem: Einzelnes Streaming-Datenelement; Payload sind die icode-Bytes des Elementtyps
- StreamEnd: Streaming ordnungsgemäß abgeschlossen; Payload ist leer
- Err: Geschäftsschicht-Fehler zurückgegeben; Payload sind die icode-Bytes des Endpoint-Fehlertyps
- Captcha: Menschliche Verifikation erforderlich; Payload sind optionale Captcha-Challenge-Daten
- NeedSignin: Nicht angemeldet oder Sitzung abgelaufen
- NoPermission: Unzureichende Berechtigungen
- RateLimit: Ratenbegrenzung ausgelöst
- MissFunc: Funktions-Ordinal nicht gefunden oder wurde stillgelegt
- ArgsInvalid: Fehler beim Dekodieren des Request-Bodys, der Eingabeargumente oder des Captcha-Anfrage-Headers.
- BatchLimit: Aufrufanzahl oder Payload-Größe pro Charge hat die Beschränkung überschritten
- Internal: Unerwarteter interner Serverfehler
- MiddlewareErr: Middleware abgelehnt oder Ausführung fehlgeschlagen

### Captcha-Wiederholungsmechanismus

Wenn mehrere gleichzeitige Unteranrufe gleichzeitig Captcha auslösen, führt das Frontend die Captcha-Aufforderungen nicht zusammen. Stattdessen ruft es für jede call_id unabhängig die vom Benutzer registrierte asynchrone Captcha-Funktion auf und sendet anschließend eine einzelne PUT-Anfrage, die das base64url-Anmeldecredential im HTTP-Anfrageheader `c` direkt an den Server übermittelt.

## Codegenerierung und inkrementelle Weiterentwicklung

### Scannen und CLI-Argumente

Das CLI-Tool analysiert Argumente über clap_args und scannt öffentliche Module und Funktionen in einem angegebenen Quellverzeichnis:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Positionsargument: Pfad zum Rust-API-Quellverzeichnis (enthält mod.rs oder lib.rs).
- --rs: Ausgabeverzeichnis für generierte Rust-Enums, Routenbindungen und den Dispatcher
- --js: Ausgabeverzeichnis für generierte Frontend-Codecs, Endpunkt-Funktionen und Typdeklarationen
- --runtime: Importpfad für die Frontend-Laufzeitumgebung im generierten Code; Standardwert: ./_.js
- --icode-pkg: Der Import-Paketname für die icode-Basislaufzeitumgebung im generierten Code; Standardwert: @i18n.site/icode.
- --bigint-type: Weist einen angegebenen Typ-Alias dem BigInt-Codec (u64n oder i64n) zu; unterstützt durch Kommas getrennte Werte oder wiederholte Flags.

### Inkrementell stabile Enums und Generierung von Argumentstrukturen

Bei jedem Scan werden zunächst die bereits generierten Dateien gelesen und die Nummerierung anhand des vollständigen Funktionsnamens ausgerichtet. Neue Funktionen erhalten die nächste fortlaufende Nummer, gelöschte Funktionen behalten ihre Nummer als Kommentar-Platzhalter, der nie wiederverwendet wird, und eine wiederhergestellte Funktion mit demselben Namen verwendet weiterhin ihre ursprüngliche Nummer. Dadurch wird die Protokollkompatibilität über Versionen hinweg während schrittweisen Veröffentlichungen und schnellen Neustarts gewährleistet:

```rust
// NICHT BEARBEITEN, VON hio_api_gen GENERIERT

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Für Argumente von Geschäftsfunktionen (ausgenommen Framework-Parameter) gelten automatisch folgende Regeln:

- Keine Geschäftsargumente: Ein leeres Payload wird direkt gesendet; es wird keine Struktur generiert.
- Ein einzelnes Geschäftsargument, das bereits eine benutzerdefinierte Struktur ist: Diese Struktur wird direkt wiederverwendet.
- Einzelskalare, Container- oder Enum-Eingabeparameter sowie Funktionen mit mehreren Parametern generieren automatisch eine versteckte Eingabestruktur in der generierten Datei, die icode-Metadaten und nachfolgende Annotationen enthält. Dadurch lassen sich später problemlos optionale Parameter am Ende hinzufügen, ohne die Kompatibilität mit älteren Clients zu beeinträchtigen.
- Wenn eine Geschäftsfunktion Argumente als &str oder &[u8] akzeptiert, trägt die generierte Argumentstruktur automatisch Lebensdauerparameter und übernimmt die Daten aus dem Anfragepuffer mittels Zero-Copy-Decodierung; aufeinanderfolgende Option-Parameter am Ende werden automatisch mit icode-Default-Wert-Markern versehen.

### Nachverfolgung und Validierung der Typ-Erreichbarkeit

Der Scanner startet bei den Wurzel-Interface-Typen, die von jeder Route bereitgestellt werden, und verfolgt den Pfad abwärts über Argumente, Rückgabewerte, StreamTx-Elemente und Geschäftsfehler, um benutzerdefinierte Strukturen, Aufzählungstypen und Typaliasen zu identifizieren, die über Module und den gesamten Workspace hinweg referenziert werden:

- Nur Typen, die tatsächlich vom Interface aus erreichbar sind, werden generiert; interne private Datenstrukturen werden der Frontend-Seite nicht offengelegt.
- Generische Strukturen werden pro Interface-Typargument monomorphisiert; Typaliasen werden transparent aufgelöst.
- Feld-Level-Skip- und const-Default-Attribute werden synchronisiert; enthält ein Standardwert einen komplexen Ausdruck, der statisch nicht ausgewertet werden kann, wird ein Scan-Zeit-Fehler gemeldet.
- Für Ganzzahltypen, die volle 64-Bit-Präzision erfordern, bildet --bigint-type einen angegebenen Alias auf den BigInt-Codec ab, um Präzisionsverluste durch die doppelt-precisen Gleitkommazahlen des Browsers zu vermeiden.
- Fehlt einem erreichbaren benutzerdefinierten Typ das icode Encode- oder Decode-Derive-Attribut, meldet die Scan-Phase einen Fehler mit dem genauen Dateipfad.

### JS-Artefaktstruktur und Kommentar-Durchreichung

Im Einklang mit dem statischen Kompilierungsstil von [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) wird die Frontend-Codegenerierung in reinem Rust ohne Abhängigkeit von einer hostseitigen Node- oder Bun-Laufzeitumgebung implementiert:

- Strukturen und Tupeln behalten ihre kompakte positionelle Array-Darstellung bei; zur Kompilierzeit werden mehrfach verwendete native Kombinatoren in gemeinsame _e.js- und _d.js-Dateien extrahiert; Typen mit identischer Wire-Signatur werden automatisch zur Wiederverwendung re-exportiert, sodass der Bundler sie bei Bedarf per Tree-Shaking entfernen kann.
- Zu jeder Struktur wird synchron ein Konstantenobjekt für Feldindizes generiert, das sowohl Array-Zerstreuung als auch namenbasierten Feldzugriff über Indexkonstanten unterstützt – ohne jeden zusätzlichen Objekt-Wrapper-Aufwand.
- Aufzählungstypen ohne Nutzdaten erzeugen benannte Ganzzahl-Konstantenobjekte; Aufzählungstypen mit Nutzdaten erzeugen diskriminierte Tupel-Unionen; Geschäftsfehler-Aufzählungstypen und -Strukturen werden automatisch an den Fehlerdecoder des entsprechenden Aufrufs gebunden.
- Jede Interface-Datei importiert die grundlegenden Aufruf-Primitiven aus ./_.js und bindet dabei automatisch die Funktions-ID, den Eingabe-Encoder, den Ausgabe-Decoder und den Fehlerdecoder.
- Es werden zusätzlich synchron vollständige .d.ts-Deklarationsdateien generiert, wobei benannte TypeScript-Tupel verwendet werden, um sämtliche Feldnamen, Konstantentypen für Feldindizes und Enum-Variantendefinitionen zu erhalten.
- Extrahiert Dok-Kommentare aus dem Rust-Quellcode und leitet sie automatisch an Funktionen, Parameter, Strukturen, Felder und Enum-Varianten in den generierten .js- und .d.ts-Dateien weiter.

## Frontend-Ergonomie

### Laufzeitkonfiguration

Die Frontend-Laufzeit ./_.js exportiert State, StatusError sowie die folgenden Hooks zur Umgebungsconfigurierung:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// API-Basisadresse oder Routenpräfix festlegen
setBase('/api')

// Optional: Batch-Limit anpassen (Standard: max. 64 Elemente und 256 KiB pro Batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Asynchrone CAPTCHA-Popup-Logik registrieren; jeder Auslöser wird separat aufgerufen, ohne Zusammenführung
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Globalen Hook für Statuscodes registrieren; der Rückgabewert kann zum Abbestellen verwendet werden.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Geschäftsaufrufe und automatisches Batching

Generierte Frontend-Funktionen verhalten sich identisch zu regulären asynchronen Funktionen; die Laufzeitumgebung hält für jede Route eine Warteschlange vor und ermöglicht die Übergabe von Signal und Headers über einen optionalen nachgestellten Parameter:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Aufrufe derselben Route innerhalb desselben Event-Loops werden automatisch über Microtasks zu einem einzelnen PUT zusammengefasst
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Felder sind per Destructuring oder über Strukturindex-Konstanten erreichbar, ohne zusätzliche Wrapper-Objekte
const [uid, name] = user
console.log(uid, name, user[User.name])

// Stark typisierte Geschäftsfehler werden automatisch dekodiert und anschließend ausgelöst
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Falsches Passwort')
  }
}

// Serverseitige Streaming-Pushes geben ein AsyncIterable zurück und unterstützen den aktiven Abbruch über AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Regeln für Batching und Direktversand:

- Unäre Aufrufe derselben Route werden in die Warteschlange aufgenommen; für das erste Element wird eine Microtask geplant, um die Warteschlange gesammelt zu leeren. Erreicht die Anzahl der Warteschlangenelemente oder die kodierte Byteanzahl das Limit, wird der Batch sofort gesendet.
- Wiederholungsaufrufe, die den CAPTCHA-Header c enthalten, überdimensionierte Nutzlasten, die den Schwellenwert für Einzelchargen überschreiten, sowie serverseitige Streaming-Aufrufe umgehen automatisch die Batch-Warteschlange und senden unabhängige PUT-Anfragen. Dadurch wird verhindert, dass eine Stornierung einer Streaming-Anfrage über die Frontend-Schnittstelle versehentlich kurze Aufrufe im selben Batch unterbricht.

## Dynamischer Zertifikatscache

Für TLS- und QUIC-Szenarien mit mehreren Domänen stellt der Cache einen Vertrag zum Laden von Zertifikaten sowie einen sperrfreien, pro-Core-Cache bereit:

- Entkoppelte Speicheranpassung: hio_cert_trait::CertLoader erfordert keine Send-Bindung, sodass die zugrunde liegende Schicht direkt einen thread-lokalen Verbindungspool halten kann; load akzeptiert eine optionale SNI (gibt bei fehlender SNI CertScope::Default zurück) und unterstützt die Bereiche Exact und Wildcard.
- Gleichzeitige Zusammenführung und Verdrängung: hio_cert::CertStore wird über eine pro-Core-Rc-Referenz geteilt. Gleichzeitige Kaltladungen für dieselbe Domäne werden zu einem einzelnen Upstream-Fetch mit Zeitsteuerung zusammengefasst; unterstützt werden S3-FIFO- und LRU-Verdrängungsrichtlinien, negatives Caching für leere Ergebnisse und Fehler sowie eine periodische Bereinigung im Hintergrund.
- Ablaufsichere Entfernung: Wird ein abgelaufenes Zertifikat erkannt, wird ein ExpiredCert, das den SHA-256-Fingerabdruck des Endzertifikats enthält, an CertLoader::remove übergeben. Dadurch wird die versehentliche Löschung eines neu ausgestellten Zertifikats bei gleichzeitiger Erneuerung verhindert.
- Protokollübergreifende Wiederverwendung: Derselbe CertStore generiert und zwischenspeichert TCP- und QUIC-Serverkonfigurationen über resolve_tcp und resolve_quic gemäß den konfigurierten ALPN-Listen und implementiert die SniResolve-Schnittstelle für die direkte Integration in den TLS-Handshake.

## Sanftes Herunterfahren und unterbrechungsfreie Neustarts

### Herunterfahrenssignale und Verbindungsabbau

Der Server überwacht Unterbrechungs- und Beendigungssignale über hio_signal::ShutdownFlag (Server::with_shutdown_flag oder die Fassade Server::with_ctrl_c):

- Beim Empfang des Signals werden sofort keine neuen Verbindungen mehr angenommen und inaktive, lang laufende Verbindungen aufgeweckt und geschlossen; gleichzeitig werden GOAWAY-Frames an aktive HTTP/2- und HTTP/3-Verbindungen gesendet, um Clients zur Migration zu informieren.
- Es wird gewartet, bis laufende Anfragen und aktive Streams innerhalb des drain_timeout-Zeitfensters auf natürliche Weise abgeschlossen sind; anschließend werden verbleibende Verbindungen sanft freigegeben und der Prozess bei Ablauf der Zeit beendet.

### Linux-Hot-Restart und systemd-Integration

Ziel ist eine Linux-Architektur mit pro-Core-unabhängigen Event-Loops; hio_restart und hio_quic_dcid arbeiten zusammen, um einen Hot-Restart ohne Paketverluste zu ermöglichen:

- Kernel-Level-Trafficaufteilung und TCP-Migration: Jeder Worker-Core lauscht über SO_REUSEPORT auf dem Port; unter Linux erstellt KernelRouter eine gemeinsame Map und bindet ein BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) an. Sobald die neue Instanz bereit ist, wird die Generation active_gen umgeschaltet, um neue Verbindungen an den neuen Prozess zu leiten, während net.ipv4.tcp_migrate_req Handshake-Verbindungen migriert, die noch nicht durch accept abgerufen wurden.
- DCID-basiertes QUIC-Routing: Der QUIC-Server kodiert die Magic-Version, die Generationsnummer und die Worker-Core-ID in den Zielverbindungsidentifikator DcidRoute ein. Während des Upgrade-Fensters leitet das eBPF-Programm Handshake-Pakete mit langem Header an die neue Generation weiter und Datenpakete mit kurzem Header, die die alte Generation tragen, an den entsprechenden Core des alten Prozesses zurück. Dieser kooperiert, indem er einen HTTP/3 GOAWAY ausgibt, um die Client-Migration zu steuern.
- systemd-Koordinierungsablauf: Die Diensteinheit verwendet den Modus Type=notify; SdNotify meldet die Zustände Ready, Reloading und Stopping an systemd und übergibt den Dateideskriptor der BPF-Map über einen Unix-Domain-Socket, bevor die alte Instanz benachrichtigt wird, bestehende Verbindungen ablaufen zu lassen.
- Fallback für Entwicklungsrechner und eingeschränkte Umgebungen: Unter macOS oder in Umgebungen ohne die Berechtigungen CAP_BPF / CAP_NET_ADMIN fällt das System automatisch darauf zurück, den lauschenden Dateideskriptor über einen Unix-Domain-Socket per SCM_RIGHTS zu übergeben (handoff_listener), und schließt das Ablaufen der Verbindungen in Verbindung mit GOAWAY ab.

## Aufbau dieses Arbeitsbereichs

Die Crates hängen über eine `path`-Anforderung neben einer Registry-`version` von der Laufzeitumgebung ab, daher muss ein Checkout von [hio](https://atomgit.com/net3/hio) neben diesem Repository liegen. `cargo publish` entfernt den Pfad und behält die Versionsanforderung bei, sodass die lokale Anordnung die Veröffentlichung nicht verändert.
