# hio_api

Un framework unificato per HTTP (HTTP/1.1, HTTP/2, HTTP/3), cache dinamica dei certificati ed elaborazione in batch con streaming, basato sul runtime asincrono thread-local di hio e sul codec binario colonnare [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Tutte le richieste RPC utilizzano uniformemente il metodo PUT; ingressi, uscite ed errori di business sono tutti codificati con icode. Una singola richiesta supporta invocazioni concorrenti multiplexate e push in streaming lato server, e un enum incrementale e un modulo di chiamata lato browser vengono generati automaticamente tramite scansione basata esclusivamente su convenzioni, a zero macro.

## Obiettivi di progetto

- Server multiprotocollo unificato: HTTP/1.1 è fornito di default, mentre TLS, HTTP/2 (QUIC interamente sviluppato internamente) e HTTP/3 vengono abilitati su richiesta tramite feature, esponendo un'astrazione coerente per instradamento e risposte in streaming.
- Architettura thread-local lock-free: eredita il modello di event loop esclusivo per core di hio; i percorsi critici non introducono lock inter-core, operazioni atomiche né boxing per dispatch dinamico, e la catena di middleware viene monomorfizzata in fase di compilazione.
- Elaborazione in batch raggruppata e streaming multiplexato: supporta il montaggio di middleware indipendenti sulle rotte. Le chiamate concorrenti alla stessa rotta vengono raggruppate in una singola richiesta PUT; il server le esegue in modo concorrente e restituisce le risposte in ordine di completamento tramite streaming esplicito con delimitazione dei frame, supportando anche push continui lato server per una singola chiamata.
- Meccanismo di barriera sulla testata di scrittura: il generatore di codice analizza le firme delle interfacce in fase di compilazione alla ricerca di SetCookie o SetHeader e genera RpcHandler::writes_head. Il server rimanda il flushing delle testate di risposta fino al completamento di tutte le chiamate di scrittura sulla testata, quindi unisce le testate e riprende l'output in streaming.
- Cache dinamica dei certificati lock-free su singolo core: carica su richiesta tramite SNI e coalesce le richieste concorrenti, supporta la condivisione tramite wildcard e callback di scadenza. La stessa istanza di cache emette le configurazioni del server TCP e QUIC rispettivamente in base ad ALPN.
- Generazione di codice basata su convenzioni pure, a zero macro: utilizza l'analisi della sintassi Rust per scansionare il directory delle convenzioni e le funzioni async pubbliche, mantenendo in modo incrementale un enum di funzioni con ID mai riutilizzati e un dispatcher, e genera moduli JS tree-shakeabili su richiesta e dichiarazioni di tipo complete allineate con [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Batching automatico senza interruzioni e retry del CAPTCHA: il runtime del browser raggruppa automaticamente le microtask per ciascuna route; le chiamate in streaming lato server vengono inviate in modo indipendente e supportano la cancellazione. Quando viene attivato un codice di stato CAPTCHA, i popup non vengono uniti: ogni chiamata viene riprovata singolarmente, con le credenziali restituite tramite gli header della richiesta.
- Riavvio senza interruzioni e arresto controllato: integra un segnale ShutdownFlag per il drenaggio delle operazioni e fornisce un flusso di riavvio a caldo senza perdita di pacchetti su Linux, in coordinamento con systemd, che copre la migrazione TCP e l'instradamento QUIC a livello di kernel basato sulla codifica DCID.

## Struttura dei moduli

Questo workspace contiene solo la suite RPC di livello superiore:

- core (hio_api_core): il kernel di elaborazione batch in streaming basato su icode, che definisce il framing esplicito delle risposte, i codici di stato State, il contesto di richiesta Ctx e l'accesso alle proprietà, la cache degli estrattori per batch, la barriera write-head RpcHandler::writes_head e StreamTx.
- cookie (hio_api_cookie): middleware Device Cookie ed estrattore DeviceId; un singolo i Cookie contiene un identificatore a lunghezza fissa e la data di emissione.
- captcha (hio_api_captcha): estrattore di credenziali per il retry del CAPTCHA, che decodifica il base64url senza padding nell'header c.
- gen (hio_api_gen / hio-api-gen): uno strumento CLI per la scansione della sintassi Rust e la generazione di codice, che analizza gli argomenti tramite clap_args e produce un enum Func incrementalmente stabile, un dispatcher lato server, moduli codec per il frontend e dichiarazioni di tipo.
- js: il runtime lato browser _.js, che fornisce una coda batch auto-coalescente basata su microtask, l'analisi dei frame in streaming, il retry indipendente del CAPTCHA e hook per i codici di stato.

## Ergonomia del backend

### Definizione dell'interfaccia basata esclusivamente su convenzioni, senza macro

Seguendo le convenzioni di directory di [hpc](https://github.com/i18n-site/hpc), i sottomoduli pubblici sotto la radice vengono analizzati e corrispondono a gruppi di route; le funzioni async pubbliche all'interno di un sottomodulo vengono esposte direttamente come interfacce, senza richiedere annotazioni con macro procedurali sulle funzioni di business.

Ad esempio, la mappatura delle directory è la seguente:

- Il pub mod pub_api in api/mod.rs viene esposto come modulo di routing gen::pub_api
- pub async fn signin in api/auth.rs viene esposto come interfaccia all'interno di quel gruppo.

I parametri vengono classificati automaticamente per tipo durante l'analisi sintattica:

- Le primitive e gli handle del framework, tra cui &Ctx, SetCookie, SetHeader e StreamTx, non vengono inclusi nell'elenco dei parametri del frontend.
- Gli estrattori sono dichiarati uniformemente tramite Ext, ad esempio Ext(user): Ext<AuthUser>; i tipi di business utilizzano percorsi completi, ad esempio Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, estratti automaticamente dal contesto lato server.
- Tutti i parametri rimanenti sono mappati agli argomenti di chiamata del front-end nell'ordine di dichiarazione, con l'intero payload trasmesso come icode.

Esempio di funzione di business:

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

// Chiamata unaria: omettere il secondo parametro generico quando non è necessario un tipo di errore personalizzato.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Estrattori personalizzati ed errori di business fortemente tipizzati.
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

// Interfaccia write-head: contrassegnata come true in writes_head generato quando la firma include SetCookie o SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Restituisce un codice di stato CAPTCHA con un payload di sfida opzionale.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Gli errori di business vengono automaticamente convertiti in frame di errore fortemente tipizzati tramite ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Push in streaming lato server: emette continuamente voci tramite StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Quando il client si disconnette, send restituisce un errore; uscire immediatamente e rilasciare il task upstream.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Estrattori e caching intra-lotto

Le chiamate concorrenti nello stesso lotto condividono il contesto della richiesta Ctx. Una volta che un estrattore personalizzato implementa Extract, viene memorizzato nella cache tramite TypeId nel contesto thread-local all'interno di quel lotto, impedendo a più sottochiamate concorrenti di interrogare ridondantemente lo stato di accesso o il database.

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
      // Interrompere direttamente la sottochiamata corrente con un codice di stato del framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barriera Write-Header ed esecuzione concorrente

Le intestazioni di risposta HTTP devono essere inviate prima del primo blocco del corpo; altrimenti il server non può più emettere Set-Cookie.

Il generatore di codice produce RpcHandler::writes_head(&self, func_id: u32) -> bool in base alle firme delle funzioni di business; il server cambia modalità di output a seconda che il batch contenga o meno chiamate write-head:

- Per un batch normale senza interfacce write-head, il middleware più esterno svuota le intestazioni di risposta HTTP immediatamente dopo averle scritte; le sottovocazioni vengono eseguite in parallelo e restituiscono i frame nell'ordine di completamento.
- Quando il batch contiene interfacce write-head, tutte le sottovocazioni vengono comunque avviate in parallelo, ma lo svuotamento delle intestazioni di risposta HTTP viene posticipato fino al completamento di ogni chiamata write-head; i frame provenienti da chiamate normali terminate prima vengono messi in coda in un buffer di memoria. Quando l'ultima chiamata write-head termina o esce anticipatamente, le intestazioni di risposta vengono unite e inviate immediatamente, il buffer viene svuotato e si riprende l'output in streaming diretto.

### Routing, middleware e avvio

Il routing utilizza un assemblaggio generico basato su catene, supportando la coesistenza di percorsi HTTP semplici e percorsi di elaborazione batch raggruppati; tutti i percorsi e i middleware vengono monomorfizzati in fase di compilazione, senza overhead di dispatch dinamico. I livelli vengono avvolti dall'interno verso l'esterno secondo l'ordine di registrazione; i livelli registrati successivamente si trovano all'esterno e ricevono per primi le richieste.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Gruppo pubblico: montare il middleware Cookie per l'identificatore del dispositivo
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Gruppo di autenticazione: opzionalmente allegare middleware indipendenti prima di unire al percorso principale
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Percorso HTTP regolare.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware esterni condivisi.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // I cookie per dispositivi cross-origin richiedono che le credenziali siano esplicitamente abilitate
        .with_credential(true)
        // L'intestazione di riprova del captcha richiede un'autorizzazione esplicita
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

Il server sottostante hio_srv::Server fornisce punti di ingresso espliciti per il driver Server::on(core, addr) e Server::with_listener(listener); quando la funzionalità h3 è abilitata, with_alt_svc e serve_h3(app, h3_cfg) consentono di servire HTTP/1.1, HTTP/2 e HTTP/3 contemporaneamente sulla stessa porta, condividendo lo stesso routing, middleware e flag di arresto.

### Middleware e utility per le richieste

Estratti da [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) e [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) in middleware ed estrattori thread-local. I cookie per dispositivi sono forniti da `hio_api_cookie`, i middleware HTTP generici da `hio_srv_mw` e le credenziali captcha da `hio_api_captcha`:

- CookieI: utilizza un singolo cookie i il cui valore è un identificatore di dispositivo di sedici byte più una data di emissione fissa di quattro caratteri; in assenza o in caso di formato errato, vengono generati byte casuali e restituiti codificati in base64url, con attributi HttpOnly, Secure, Path=/, Partitioned e una scadenza massima di quattrocento giorni.
- Rinnovo automatico: quando la data di emissione supera l'intervallo di rinnovo predefinito di circa 12 giorni o si trova nel futuro, lo stesso i viene emesso nuovamente con una data di emissione aggiornata; per le richieste effettuate entro tale intervallo non viene scritta alcuna intestazione di risposta. I proxy edge utilizzano i primi 22 caratteri come chiave di routing stabile.
- Politica del dominio: per impostazione predefinita utilizza CookieDomain::AUTO_TLD, che estrae l'etichetta del suffisso pubblico finale dall'Host della richiesta (regolabile tramite with_tld_level); sono supportati anche CookieDomain::fixed per un dominio fisso specificato e CookieDomain::HOST_ONLY per limitare l'ambito all'Host corrente.
- RealIp: per impostazione predefinita le intestazioni dei proxy non sono attendibili; dopo aver chiamato .trusted(), l'indirizzo reale del client viene risolto nell'ordine di priorità CF-Connecting-IP, X-Real-IP, X-Forwarded-For, con fallback all'indirizzo di connessione peer in assenza di corrispondenza tra le intestazioni o se l'affidabilità non è abilitata.
- CaptchaToken: legge la credenziale captcha codificata in base64url dall'intestazione di riprova c e la inietta nel contesto per la verifica API.
- Cors: supporta CorsOrigin::Any, CorsOrigin::Echo e CorsOrigin::Fixed; intercetta automaticamente le richieste preflight OPTIONS e restituisce 204; per impostazione predefinita è consentito solo content-type, e l'intestazione captcha viene aggiunta tramite allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: valida il limite di lunghezza in byte del corpo della richiesta in fase di middleware e restituisce 413 Payload Too Large quando viene superato.
- TraceLog: quando il relativo target di log Info è abilitato, registra per ogni richiesta il metodo, il percorso, il codice di stato, l'indirizzo del peer e la durata in microsecondi.

## Protocollo wire e codici di stato

### Framing di richieste e risposte

Il metodo della richiesta è fissato a PUT; il corpo è una singola CallLi codificata in icode:

- id_li: un elenco di numeri di sequenza delle chiamate; i numeri di sequenza sono univoci all'interno dello stesso batch.
- func_li: elenco degli ordinali enum delle funzioni
- arg_li: elenco dei payload di byte codificati in icode per gli argomenti corrispondenti

La risposta restituisce HTTP 200, utilizzando un framing esplicito basato sulla lunghezza all'interno di HTTP/1.1 Transfer-Encoding: chunked o del flusso DATA di HTTP/2 e HTTP/3; la parsificazione è indipendente dai confini di segmentazione del livello di trasporto:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

All'interno dello stesso batch, i diversi call_id vengono scritti in ordine di completamento effettivo; un endpoint di streaming lato server emette più frame StreamItem consecutivi per lo stesso call_id, seguiti da un frame StreamEnd o da un frame di errore. Quando call_id è 0, indica un errore di framing a livello di batch, come un fallimento di decodifica, un overflow del conteggio o il superamento del limite di dimensione.

### Definizioni dei codici di stato

La rappresentazione sottostante utilizza u8 per lo stato di ciascuna chiamata; il framework riserva le seguenti semantiche:

- Ok: la chiamata unaria ha avuto esito positivo; il payload contiene i byte icode del valore di ritorno
- StreamItem: singolo elemento di dati in streaming; il payload contiene i byte icode del tipo di elemento
- StreamEnd: streaming completato normalmente; il payload è vuoto
- Err: errore a livello applicativo restituito; il payload contiene i byte icode del tipo di errore dell'endpoint
- Captcha: è richiesta una verifica umana; il payload contiene opzionalmente i dati della sfida captcha
- NeedSignin: non effettuato l'accesso o sessione scaduta
- NoPermission: permessi insufficienti
- RateLimit: limite di frequenza attivato
- MissFunc: ordinale della funzione non trovato o dismesso
- ArgsInvalid: fallimento nella decodifica del corpo della richiesta, degli argomenti di input o dell'intestazione della richiesta captcha.
- BatchLimit: il numero di chiamate o la dimensione del payload per batch ha superato il limite
- Internal: errore interno imprevisto del server
- MiddlewareErr: il middleware ha rifiutato o non è riuscito a eseguire l'operazione

### Meccanismo di riprova del Captcha

Quando più sottochiamate concorrenti attivano simultaneamente il Captcha, il front-end non unisce i prompt del captcha; invece, chiama in modo indipendente la funzione asincrona del captcha registrata dall'utente per ogni call_id e quindi rinvia una singola richiesta PUT che trasporta le credenziali in base64url nell'intestazione di richiesta HTTP `c` direttamente al server.

## Generazione del codice ed evoluzione incrementale

### Scansione e argomenti CLI

L'outil CLI analizza gli argomenti tramite clap_args e scandisce i moduli e le funzioni pubblici all'interno di una directory di origine specificata:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argomento posizionale: percorso della directory di origine dell'API Rust (contenente mod.rs o lib.rs).
- --rs: directory di output per le enum Rust generate, i binding delle route e il dispatcher
- --js: directory di output per i codec front-end generati, le funzioni degli endpoint e le dichiarazioni dei tipi
- --runtime: percorso di importazione del runtime front-end nel codice generato; valore predefinito: ./_.js
- --icode-pkg: nome del pacchetto di importazione per il runtime di base icode nel codice generato; valore predefinito: @i18n.site/icode.
- --bigint-type: associa un alias di tipo specificato al codec BigInt (u64n o i64n); supporta valori separati da virgola o flag ripetuti.

### Generazione di enum e struct di argomenti stabilmente incrementali

Ogni scansione legge dapprima i file generati esistenti e allinea la numerazione in base al nome completo della funzione; le nuove funzioni ricevono il numero sequenziale successivo, le funzioni eliminate conservano il proprio numero come segnaposto in commento che non viene mai riutilizzato e una funzione ripristinata con lo stesso nome continua a utilizzare il numero originale, garantendo la compatibilità del protocollo tra versioni durante le release gray e i riavvii a caldo:

```rust
// NON MODIFICARE, GENERATO DA hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Per gli argomenti delle funzioni di business (esclusi i parametri del framework), si applicano automaticamente le seguenti regole:

- Nessun argomento di business: inviare un payload vuoto direttamente; non viene generata alcuna struct.
- Un singolo argomento di business che è già una struct personalizzata: riutilizzare direttamente quella struct.
- Parametri di input scalari, contenitori o enum singoli, nonché funzioni con più parametri, sintetizzano automaticamente una struct di input nascosta nel file generato per trasportare le annotazioni di metadati icode di coda, consentendo di aggiungere in seguito parametri facoltabili in coda senza compromettere la compatibilità con i client precedenti.
- Se una funzione di business accetta argomenti come &str o &[u8], la struttura degli argomenti generata porta automaticamente parametri di lifetime e compie il prestito dal buffer di richiesta con decodifica a copia zero; i parametri Option consecutivi in coda vengono annotati automaticamente con i marcatori di valore predefinito icode.

### Tracciamento e validazione della raggiungibilità dei tipi

Lo scanner parte dai tipi di interfaccia radice esposti da ciascuna route e traccia verso il basso attraverso argomenti, valori di restituzione, elementi StreamTx ed errori di business per tracciare strutture, enum e alias di tipo referenziati tra moduli e workspace:

- Vengono generati solo i tipi effettivamente raggiungibili dall'interfaccia; le strutture dati interne private non sono esposte al frontend.
- Le strutture generiche vengono monomorfizzate per argomento di tipo dell'interfaccia; gli alias di tipo vengono risolti in modo trasparente.
- Gli attributi di skip a livello di campo e di valore predefinito const vengono sincronizzati; se un valore predefinito contiene un'espressione complessa che non può essere valutata lato statico, viene riportato un errore in fase di scansione.
- Per i tipi interi che richiedono piena precisione a sessantaquattro bit, --bigint-type mappa un alias specificato al codec BigInt per evitare la perdita di precisione dovuta ai float a doppia precisione del browser.
- Se un tipo personalizzato raggiungibile non dispone del derive icode Encode o Decode, la fase di scansione riporta un errore con il percorso esatto del file.

### Struttura dell'artefatto JS e pass-through dei commenti

Secondo lo stile di compilazione statica di [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), la generazione del codice frontend è implementata in Rust puro, senza dipendenza da un runtime host Node o Bun:

- Le strutture e le tuple mantengono la loro rappresentazione compatta in array posizionale; in fase di compilazione, i combinatori nativi ripetutamente utilizzati vengono estratti in _e.js e _d.js condivisi; i tipi con la stessa firma su wire vengono riesportati automaticamente per il riutilizzo, consentendo il tree-shaking da parte del bundler on demand.
- Un oggetto di costanti di indice di campo viene generato in sincronia con ciascuna struttura, supportando sia il destructuring degli array sia l'accesso ai campi basato sul nome tramite costanti di indice, con sovraccarico zero per l'avvolgimento in oggetto.
- Le enum senza payload generano oggetti di costanti intere nominate; le enum con payload generano union di tuple discriminate; le enum e le strutture di errore di business vengono collegate automaticamente al decodificatore di errore della chiamata corrispondente.
- Ogni file di interfaccia importa le primitive di invocazione di base da ./_.js, collegando automaticamente l'ID della funzione, il codificatore di input, il decodificatore di output e il decodificatore di errore.
- Genera inoltre in modo sincrono file di dichiarazione .d.ts completi, utilizzando tuple nominate di TypeScript per preservare tutti i nomi dei campi, i tipi costanti dell'indice dei campi e le definizioni delle varianti degli enum.
- Estrae i commenti di documentazione dal codice sorgente Rust e li trasmette automaticamente a funzioni, parametri, struct, campi e varianti degli enum nei file .js e .d.ts generati.

## Ergonomia del frontend

### Configurazione del runtime

Il runtime del frontend ./_.js esporta State, StatusError e i seguenti hook per la configurazione dell'ambiente:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Impostare l'indirizzo di base dell'API o il prefisso del percorso
setBase('/api')

// Opzionale: regolare il limite di batch (predefinito: fino a 64 elementi e 256 KiB per batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registrare la logica asincrona per il popup del CAPTCHA; ogni attivazione la invoca separatamente senza unire le richieste
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registrare un hook globale per i codici di stato; il valore restituito può essere utilizzato per annullare l'iscrizione.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Chiamate di business e batching automatico

Le funzioni frontend generate si comportano in modo identico alle normali funzioni asincrone; il runtime mantiene una coda di attese per ogni percorso e supporta il passaggio di signal e header tramite un parametro opzionale finale:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Le chiamate allo stesso percorso all'interno dello stesso event loop vengono automaticamente unite in un unico PUT tramite microtask
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// I campi possono essere accessi tramite destrutturazione o costanti di indice della struct, senza oggetti wrapper aggiuntivi
const [uid, name] = user
console.log(uid, name, user[User.name])

// Gli errori di business fortemente tipizzati vengono automaticamente decodificati e poi lanciati
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Password errata')
  }
}

// Le restituzioni tramite streaming lato server restituiscono un AsyncIterable e supportano la cancellazione attiva tramite AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Regole di batching e invio diretto:

- Le chiamate unarie sullo stesso percorso vengono messe in coda e un microtask viene programmato sul primo elemento per svuotare la coda in blocco; quando il numero di elementi in coda o il conteggio dei byte codificati raggiunge il limite, il batch viene inviato immediatamente.
- Le chiamate di riprova che includono l'intestazione captcha c, i payload di dimensioni eccessive che superano la soglia di byte per batch singolo e le chiamate in streaming lato server aggirano automaticamente la coda di batch ed emettono richieste PUT indipendenti, impedendo che la cancellazione da parte del frontend di una richiesta in streaming interrompa involontariamente le chiamate brevi presenti nello stesso batch.

## Cache dinamica dei certificati

Per gli scenari TLS e QUIC multi-dominio, fornisce un contratto per il caricamento dei certificati e una cache single-core senza lock:

- Adattamento del storage disaccoppiato: hio_cert_trait::CertLoader non richiede un vincolo Send, pertanto lo strato sottostante può gestire direttamente un pool di connessioni thread-local; load accetta un SNI opzionale (restituisce CertScope::Default in assenza di SNI) e supporta gli ambiti Exact e Wildcard.
- Coalescenza ed espulsione concorrenti: hio_cert::CertStore è condiviso tramite un Rc per core; i caricamenti a freddo concorrenti per lo stesso dominio vengono coalesciuti in un'unica richiesta upstream con controllo dei timeout; supporta le politiche di espulsione S3-FIFO e LRU, il caching negativo per risultati vuoti ed errori e la pulizia periodica in background.
- Rimozione sicura rispetto alla scadenza: quando viene rilevato un certificato scaduto, un ExpiredCert contenente l'impronta SHA-256 del certificato foglia viene passato a CertLoader::remove, impedendo la cancellazione accidentale di un certificato appena emesso durante un rinnovo concorrente.
- Riutilizzo cross-protocollo: lo stesso CertStore genera e memorizza in cache le configurazioni server per TCP e QUIC tramite resolve_tcp e resolve_quic in base alle liste ALPN configurate, e implementa l'interfaccia SniResolve per l'integrazione diretta con l'handshake TLS.

## Arresto graduale e riavvii senza interruzioni

### Segnali di arresto e smaltimento delle connessioni

Il server monitora i segnali di interruzione e terminazione tramite hio_signal::ShutdownFlag (Server::with_shutdown_flag o la facciata Server::with_ctrl_c):

- Alla ricezione del segnale, si interrompe immediatamente l'accettazione di nuove connessioni, si risvegliano e si chiudono le connessioni inattive a lunga durata; contemporaneamente si inviano frame GOAWAY alle connessioni HTTP/2 e HTTP/3 attive per notificare ai client di migrare.
- Si attende che le richieste in corso e gli stream attivi si completino naturalmente entro la finestra di drain_timeout, quindi si recuperano gradualmente le connessioni rimanenti e si termina il processo in caso di timeout.

### Hot restart su Linux e integrazione con systemd

Basandosi su un'architettura Linux con event-loop indipendenti per core, hio_restart e hio_quic_dcid collaborano per realizzare un hot restart senza perdita di pacchetti:

- Divisione del traffico a livello di kernel e migrazione TCP: ogni core worker ascolta sulla porta tramite SO_REUSEPORT; su Linux, KernelRouter crea una mappa condivisa e allega un BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Una volta che la nuova istanza è pronta, la generazione active_gen viene commutata per instradare le nuove connessioni al nuovo processo, mentre net.ipv4.tcp_migrate_req migra le connessioni in fase di handshake non ancora recuperate tramite accept.
- Routing QUIC basato su DCID: il server QUIC codifica la versione magica, il numero di generazione e l'ID del core worker nell'identificatore di connessione di destinazione DcidRoute. Durante la finestra di aggiornamento, il programma eBPF instrada i pacchetti di handshake a intestazione lunga verso la nuova generazione e i pacchetti di dati a intestazione corta che portano la vecchia generazione li rimanda al core corrispondente del vecchio processo, il quale collabora emettendo HTTP/3 GOAWAY per guidare la migrazione del client.
- Flusso di coordinamento con systemd: l'unità di servizio utilizza la modalità Type=notify; SdNotify segnala a systemd gli stati Ready, Reloading e Stopping e cede il descrittore di file della mappa BPF tramite un socket di dominio Unix prima di notificare all'istanza vecchia di terminare le connessioni in sospeso.
- Rientro per macchine di sviluppo e ambienti ristretti: su macOS o in ambienti privi dei privilegi CAP_BPF / CAP_NET_ADMIN, il sistema degrada automaticamente cedendo il descrittore di file di ascolto tramite un socket di dominio Unix SCM_RIGHTS (handoff_listener) e completa la chiusura delle connessioni in sospeso in combinazione con GOAWAY.

## Compilazione di questo workspace

I crate dipendono dal runtime tramite un requisito `path` affiancato a una `version` del registro, quindi una checkout di [hio](https://atomgit.com/net3/hio) deve trovarsi accanto a questo repository. `cargo publish` rimuove il percorso e mantiene il requisito di versione, pertanto la struttura locale non modifica il rilascio.
