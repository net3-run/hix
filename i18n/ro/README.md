# hio_api

Un cadru unificat pentru HTTP (HTTP/1.1, HTTP/2, HTTP/3), stocare dinamică în cache a certificatelor și procesare în loturi prin streaming, construit pe runtime-ul asincron local pe fire de execuție hio și pe codec-ul binar columnar [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Toate cererile RPC utilizează uniform metoda PUT; datele de intrare, cele de ieșire și erorile de business sunt toate codificate cu icode. O singură cerere suportă apeluri concurente multiple și trimitere prin streaming pe partea de server, iar un enum incremental și un modul de apelare pe partea de browser sunt generate automat prin scanare pur convențională, fără macrocomenzi.

## Obiective de proiectare

- Server unificat multi-protocol: HTTP/1.1 este furnizat implicit, în timp ce TLS, HTTP/2 (cu QUIC dezvoltat integral intern) și HTTP/3 sunt activate la cerere prin intermediul unor funcționalități, expunând o abstracție consecventă pentru rutare și răspunsuri prin streaming.
- Arhitectură fără blocări, locală pe fire de execuție: Moștenește modelul hio de buclă de evenimente exclusivă pe fiecare nucleu; căile critice nu introduc blocări între nuclee, operații atomice sau încapsulare prin dispatch dinamic, iar lanțul de middleware este monomorfizat în timpul compilării.
- Procesare în loturi grupată și streaming multipluat: Permite montarea de middleware independent pe rute. Apelurile concurente către aceeași rută sunt împachetate într-un singur PUT; serverul le execută concurent și le trimite înapoi în ordinea finalizării, prin streaming explicit delimitat prin cadre, suportând totodată trimiteri continue din partea serverului pentru un singur apel.
- Mecanism de barieră pentru antetul de scriere: generatorul de cod scanează semnăturile interfețelor în timpul compilării pentru SetCookie sau SetHeader și generează RpcHandler::writes_head. Serverul amână trimiterea antetelor de răspuns până când toate apelurile de scriere a antetului se finalizează, apoi combină anteturile și reia ieșirea prin streaming.
- Cachă dinamică de certificate fără blocări, pe un singur nucleu: încarcă certificatele la cerere pe baza SNI și coalescează cererile concurente, suportând partajarea certificatelor wildcard și callback-uri pentru expirare. Aceeași instanță de cachă emite configurații de server TCP și, respectiv, QUIC, în funcție de ALPN.
- Generare de cod pur convențională, fără macrocomenzi: utilizează parsarea sintaxei Rust pentru a scana directorul de convenții și funcțiile async publice, menținând incremental o enumerare a funcțiilor cu ID-uri nereutilizate și un dispatcher, și generează la cerere module JS care pot fi eliminate prin tree-shaking, precum și declarații complete de tipuri, aliniate la [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Grupare automată fără întreruperi și reîncercare CAPTCHA: mediul de rulare al browserului grupează automat microtask-urile pe fiecare rută; apelurile de streaming de pe partea de server sunt trimise independent și permit anularea. Când este declanșat un cod de stare CAPTCHA, ferestrele pop-up nu sunt fuzionate — fiecare apel este reîncercat individual, cu datele de autentificare returnate prin antetele cererii.
- Repornire fără întreruperi și închidere ordonată: integrează un semnal ShutdownFlag pentru finalizarea operațiunilor în curs și oferă un flux de repornire rapidă fără pierdere de pachete pe Linux, în coordonare cu systemd, acoperind migrarea TCP și rutarea QUIC la nivel de kernel pe baza codificării DCID.

## Structura modulelor

Acest spațiu de lucru conține doar suita RPC de nivel superior:

- core (hio_api_core): nucleul de procesare în loturi prin streaming bazat pe icode, care definește încadrarea explicită a răspunsurilor, codurile de stare State, contextul de cerere Ctx și accesul la proprietăți, cache-ul extractorului per lot, bariera de scriere RpcHandler::writes_head și StreamTx.
- cookie (hio_api_cookie): middleware pentru Cookie-ul dispozitivului și extractorul DeviceId; un singur i Cookie poartă un identificator de lungime fixă și data emiterii.
- captcha (hio_api_captcha): extractorul de date de autentificare pentru reîncercarea Captcha, care decodifică valoarea base64url fără padding din antetul c.
- gen (hio_api_gen / hio-api-gen): un instrument CLI de scanare a sintaxei Rust și generare de cod, care analizează argumentele prin clap_args și produce un enum Func stabil incremental, un dispatcher de partea de server, module de codificare pentru frontend și declarații de tipuri.
- js: mediul de rulare de partea browserului _.js, care oferă o coadă de loturi auto-fuzionantă bazată pe microtask-uri, parsarea cadrelor de streaming, reîncercare independentă a Captcha și hook-uri pentru coduri de stare.

## Ergonomie backend

### Definiție de interfață bazată exclusiv pe convenții, fără macrocomenzi

Urmând convențiile de director din [hpc](https://github.com/i18n-site/hpc), submodulele publice din rădăcină sunt scanate și corespund grupurilor de rute; funcțiile async publice dintr-un submodul sunt expuse direct ca interfețe, fără a necesita adnotări cu macrocomenzi procedurale în funcțiile de business.

De exemplu, maparea directoarelor este următoarea:

- pub mod pub_api din api/mod.rs este expus ca modul de rutare gen::pub_api
- pub async fn signin din api/auth.rs este expus ca o interfață în cadrul acelui grup.

Parametrii sunt clasificați automat în funcție de tip în timpul analizei sintactice:

- Primitivile și handle-urile framework-ului, inclusiv &Ctx, SetCookie, SetHeader și StreamTx, nu sunt incluse în lista de parametri a frontend-ului.
- Extractoarele sunt declarate în mod uniform prin Ext, de ex. Ext(user): Ext<AuthUser>; tipurile de business folosesc căi complete, de ex. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, extrase automat de către contextul de pe partea de server.
- Toți parametrii rămași sunt mapați la argumentele apelului front-end în ordinea declarării, întregul payload fiind transmis ca icode.

Exemplu de funcție de business:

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

// Apel unar: omiteți al doilea parametru generic atunci când nu este necesar un tip de eroare personalizat.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Extractoare personalizate și erori de business puternic tipizate.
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

// Interfață write-head: marcată ca true în writes_head generat atunci când semnătura include SetCookie sau SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Returnează un cod de stare CAPTCHA cu un payload opțional de provocare.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Erorile de business sunt convertite automat în cadre de eroare puternic tipizate prin ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Push prin streaming pe partea de server: emite continuu intrări prin StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Când clientul se deconectează, send returnează o eroare; ieșiți imediat și eliberați sarcina din amonte.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractoare și stocare în cache intra-lot

Apelurile concurente din același lot partajează contextul de cerere Ctx. Odată ce un extractor personalizat implementează Extract, acesta este stocat în cache prin TypeId în contextul local pe firul de execuție din cadrul acelui lot, prevenind ca sub-apeluri concurente multiple să interogheze în mod redundant starea de autentificare sau baza de date.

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
      // Anulează direct subapelul curent cu un cod de stare al framework-ului.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Bariera Write-Header și execuția concurentă

Antetul răspunsului HTTP trebuie trimis înainte de primul fragment de corp; altfel, serverul nu mai poate emite Set-Cookie.

Generatorul de cod produce RpcHandler::writes_head(&self, func_id: u32) -> bool pe baza semnăturilor funcțiilor de business; serverul comută modul de ieșire în funcție de prezența apelurilor write-head în lot:

- Pentru un lot normal fără interfețe write-head, middleware-ul cel mai extern golește antetul răspunsului HTTP imediat după scrierea acestuia; subapelurile se execută concurent și trimit cadrele înapoi în ordinea finalizării.
- Când lotul conține interfețe write-head, toate subapelurile se lansează tot concurent, dar golirea antetului răspunsului HTTP este amânată până la finalizarea fiecărui apel write-head; cadrele provenite de la apelurile normale finalizate mai devreme sunt stocate într-un buffer de memorie. Când ultimul apel write-head se termină sau se întrerupe prematur, antetele răspunsului sunt fuzionate și trimise imediat, bufferul este golit, iar ieșirea în flux direct se reia.

### Rutare, middleware și pornire

Rutarea folosește o asamblare generică bazată pe lanțuri, permițând coexistența rutelor HTTP simple și a rutelor de procesare în loturi grupate; toate rutele și middleware-urile sunt monomorfizate la compilare, fără overhead de dispatch dinamic. Straturile sunt învelite de la interior spre exterior, în ordinea înregistrării; straturile înregistrate ulterior se află în exterior și primesc cererile primele.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grup public: montează middleware-ul Cookie pentru identificatorul dispozitivului
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grup de autentificare: atașează opțional middleware independent înainte de fuziunea cu ruta principală
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Rută HTTP obișnuită.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware extern partajat.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Cookie-urile de dispozitiv cross-origin necesită ca datele de autentificare să fie activate în mod explicit
        .with_credential(true)
        // Antetul de reîncercare a captcha necesită adăugarea explicită pe lista de permisiuni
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

Serverul subiacent hio_srv::Server oferă puncte de intrare explicite pentru driver, Server::on(core, addr) și Server::with_listener(listener); când funcționalitatea h3 este activată, with_alt_svc și serve_h3(app, h3_cfg) permit servirea simultană a HTTP/1.1, HTTP/2 și HTTP/3 pe același port, partajând aceeași rutare, middleware și indicator de închidere.

### Middleware și utilitare pentru cereri

Distilate din [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) și [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) în middleware și extractoare locale firului de execuție. Cookie-urile de dispozitiv sunt furnizate de `hio_api_cookie`, middleware-ul HTTP de uz general de `hio_srv_mw`, iar datele de autentificare pentru captcha de `hio_api_captcha`:

- CookieI: utilizează un singur cookie i a cărui valoare este un identificator de dispozitiv de șaisprezece octeți plus o dată de emitere fixă de patru caractere; când lipsește sau este formatat incorect, se generează octeți aleatorii și se transmit codificați în base64url, cu atributele HttpOnly, Secure, Path=/, Partitioned și o perioadă maximă de valabilitate de patru sute de zile.
- Reînnoire automată: când data de emitere depășește intervalul implicit de reînnoire de ~12 zile sau se află în viitor, același i este reemis cu o dată de emitere actualizată; niciun antet de răspuns nu se scrie pentru cererile din interiorul intervalului. Proxii de la marginea rețelei folosesc primele 22 de caractere ca cheie stabilă de rutare.
- Politica de domeniu: implicit se folosește CookieDomain::AUTO_TLD, care extrage eticheta sufixului public de la finalul Host-ului din cerere (ajustabilă prin with_tld_level); sunt suportate, de asemenea, CookieDomain::fixed pentru un domeniu fix specificat și CookieDomain::HOST_ONLY pentru a limita domeniul la Host-ul curent.
- RealIp: antetele de proxy nu sunt considerate de încredere implicit; după apelarea .trusted(), adresa reală a clientului se determină în ordinea de prioritate CF-Connecting-IP, X-Real-IP, X-Forwarded-For, revenind la adresa de conexiune peer când niciun antet nu corespunde sau când încrederea nu este activată.
- CaptchaToken: citește datele de autentificare captcha codificate în base64url din antetul de reîncercare c și le injectează în context pentru verificarea API-ului.
- Cors: suportă CorsOrigin::Any, CorsOrigin::Echo și CorsOrigin::Fixed; interceptează automat cererile preflight OPTIONS și returnează 204; implicit se permite doar content-type, iar antetul captcha este adăugat prin allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: validează limita de lungime în octeți a corpului cererii la nivelul middleware-ului și returnează 413 Payload Too Large când este depășită.
- TraceLog: când obiectivul de jurnalizare Info corespunzător este activat, înregistrează pentru fiecare cerere metoda, calea, codul de statut, adresa peer și durata în microsecunde.

## Protocol Wire și coduri de statut

### Framing-ul cererii și răspunsului

Metoda cererii este fixată la PUT; corpul este un CallLi codificat în icode:

- id_li: o listă de numere de secvență ale apelurilor; numerele de secvență sunt unice în cadrul aceluiași lot.
- func_li: Listă de ordonale ale enum-ului de funcții
- arg_li: Listă de payload-uri de octeți codificate în icode pentru argumentele corespunzătoare

Răspunsul returnează HTTP 200, folosind un framing explicit bazat pe lungime în cadrul HTTP/1.1 Transfer-Encoding: chunked sau al fluxului DATA din HTTP/2 și HTTP/3; parsarea este independentă de granițele de segmentare ale stratului de transport:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

În cadrul aceluiași lot, diferite call_id-uri sunt scrise înapoi în ordinea reală de finalizare; un endpoint de streaming pe server emite mai multe cadre StreamItem consecutive pentru același call_id, urmate de un cadru StreamEnd sau de eroare. Când call_id este 0, indică o eroare de framing la nivelul lotului, cum ar fi eșecul la decodare, depășirea limitelor de număr sau de dimensiune.

### Definiții de coduri de statut

Reprezentarea de bază folosește u8 pentru statutul individual al apelului; cadrul de programare rezervează următoarele semantici:

- Ok: Apel unar reușit; payload este octeții icode ai valorii returnate
- StreamItem: Element individual de streaming; payload este octeții icode ai tipului elementului
- StreamEnd: Streaming încheiat normal; payload este gol
- Err: Eroare la nivel de business returnată; payload este octeții icode ai tipului de eroare al endpoint-ului
- Captcha: Necesită verificare umană; payload este datele opționale ale provocării captcha
- NeedSignin: Nu este autentificat sau sesiunea a expirat
- NoPermission: Permisiuni insuficiente
- RateLimit: Limita de rată a fost declanșată
- MissFunc: Ordinalul funcției nu a fost găsit sau a fost retras
- ArgsInvalid: eșec la decodarea corpului cererii, a argumentelor de intrare sau a antetului de cerere captcha.
- BatchLimit: Numărul de apeluri sau dimensiunea payload per lot a depășit limita
- Internal: Eroare internă neașteptată a serverului
- MiddlewareErr: Middleware-ul a respins sau a eșuat la execuție

### Mecanism de reîncercare a Captcha

Când mai multe sub-apeluri simultane declanșează simultan Captcha, interfața frontend nu combină solicitările de Captcha; în schimb, invocă independent funcția async de Captcha înregistrată de utilizator pentru fiecare call_id, apoi retrimite o singură cerere PUT care transportă acreditarea codificată în base64url în antetul de cerere HTTP `c` direct către server.

## Generarea de cod și evoluția incrementală

### Scanarea și argumentele CLI

Instrumentul CLI analizează argumentele prin clap_args și scanează modulele și funcțiile publice dintr-un director sursă specificat:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argument pozițional: calea către directorul sursă al API-ului Rust (care conține mod.rs sau lib.rs).
- --rs: Directorul de ieșire pentru enum-urile, legăturile de rutare și dispatcher-ul generate
- --js: Directorul de ieșire pentru codec-urile frontend, funcțiile de endpoint și declarațiile de tip generate
- --runtime: Calea de import pentru runtime-ul frontend în codul generat; implicit este ./_.js
- --icode-pkg: numele pachetului de import pentru runtime-ul de bază icode în codul generat; implicit este @i18n.site/icode.
- --bigint-type: mapează un alias de tip specificat la codec-ul BigInt (u64n sau i64n); acceptă valori separate prin virgulă sau flag-uri repetate.

### Generarea de enum-uri stabile incremental și a structurilor de argumente

Fiecare scanare citește mai întâi fișierele generate existente și aliniază numerotarea după numele complet al funcției; funcțiile noi primesc următorul număr secvențial, funcțiile șterse își păstrează numărul ca placeholder comentat care nu este niciodată refolosit, iar o funcție restaurată cu același nume continuă să folosească numărul său original, asigurând compatibilitatea protocolului între versiuni în timpul lansărilor gri și repornirilor rapide:

```rust
// NU EDITAȚI, GENERAT DE hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Pentru argumentele funcțiilor de business (excluzând parametrii de framework), se aplică automat următoarele reguli:

- Fără argumente de business: se trimite direct un payload gol; nu se generează nicio structură.
- Un singur argument de business care este deja o structură personalizată: se reutilizează direct acea structură.
- Parametrii de intrare scalar, de container sau de tip enum, precum și funcțiile cu mai mulți parametri, sintetizează automat o structură de intrare ascunsă în fișierul generat pentru a transporta adnotările de metadate icode, facilitând adăugarea ulterioară de parametri opționali la final fără a întrerupe compatibilitatea cu clienții vechi.
- Dacă o funcție de business acceptă argumente ca &str sau &[u8], structura de argumente generată include automat parametri de viață și preia date din buffer-ul de cerere prin decodare fără copiere; parametrii Option consecutivi de la final sunt adnotați automat cu marcaje de valoare implicită icode.

### Urmărirea și validarea accesibilității tipurilor

Scannerul pornește de la tipurile de interfață rădăcină expuse de fiecare rută și urmărește în jos prin argumente, valori returnate, elemente StreamTx și erori de business pentru a urmări structuri personalizate, enum-uri și alias-uri de tip referite în module și în spațiul de lucru:

- Sunt generate doar tipurile efectiv accesibile din interfață; structurile de date interne private nu sunt expuse interfeței frontend.
- Structurile generice sunt monomorfizate pentru fiecare set de argumente de tip al interfeței; alias-urile de tip sunt rezolvate transparent.
- Atributele de nivel de câmp pentru omitere și valoare implicită const sunt sincronizate; dacă o valoare implicită conține o expresie complexă ce nu poate fi evaluată pe partea statică, este raportată o eroare la momentul scanării.
- Pentru tipurile întregi care necesită precizie completă de șaizeci și patru de biți, --bigint-type mapează un alias specificat la codec-ul BigInt pentru a evita pierderea de precizie cauzată de numerele în virgulă mobilă cu precizie dublă ale browserului.
- Dacă un tip personalizat accesibil nu are derive-urile icode Encode sau Decode, faza de scanare raportează o eroare cu calea exactă a fișierului.

### Structura artefactelor JS și transmiterea comentariilor

Urmând stilul de compilare statică al [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), generarea codului frontend este implementată în Rust pur, fără dependență de un runtime gazdă Node sau Bun:

- Structurile și tuplurile își păstrează reprezentarea compactă de tip tabel pozițional; la compilare, combinatorii nativi utilizați în mod repetat sunt extrase în fișierele partajate _e.js și _d.js; tipurile cu aceeași semnătură de fir sunt re-exportate automat pentru reutilizare, permițând bundler-ului să elimine codul nefolosit la cerere.
- Pentru fiecare structură este generat sincron un obiect constant cu indici de câmp, care suportă atât destructurarea în tabel, cât și accesul la câmpuri pe bază de nume prin constante de index, fără overhead de încapsulare în obiect.
- Enum-urile fără payload generează obiecte constante de întregi cu nume; enum-urile cu payload generează uniuni de tupluri discriminate; enum-urile și structurile de erori de business sunt legate automat de decodorul de erori al apelului corespunzător.
- Fiecare fișier de interfață importă primitivele de bază pentru invocare din ./_.js, legând automat ID-ul funcției, codificatorul de intrare, decodorul de ieșire și decodorul de erori.
- De asemenea, generează sincron fișiere complete de declarații .d.ts, folosind tupluri numite TypeScript pentru a păstra toate numele de câmpuri, tipurile constante ale indicilor de câmp și definițiile variantelor de enum.
- Extrage comentariile de documentare din sursa Rust și le transmite automat funcțiilor, parametrilor, structurilor, câmpurilor și variantelor de enum din fișierele .js și .d.ts generate.

## Ergonomie frontend

### Configurare runtime

Runtime-ul frontend ./_.js exportă State, StatusError și următoarele hook-uri de configurare a mediului:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Setează adresa de bază a API-ului sau prefixul de rută
setBase('/api')

// Opțional: ajustează limita de batch (implicit: până la 64 de elemente și 256 KiB per batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Înregistrează logica asincronă pentru pop-up-ul CAPTCHA; fiecare declanșare o invocă separat, fără fuziune
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Înregistrează un hook global pentru codurile de stare; valoarea returnată poate fi folosită pentru dezabonare.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Apeluri de business și batchare automată

Funcțiile frontend generate se comportă identic cu funcțiile asincrone obișnuite; runtime-ul menține o coadă de așteptare per rută și permite transmiterea semnalului și antetelor printr-un parametru opțional final:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Apelurile către aceeași rută în cadrul aceluiași event loop sunt fuzionate automat într-un singur PUT prin microtask-uri
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Câmpurile pot fi accesate prin deconstrucție sau prin constantele de index ale structurii, fără obiecte wrapper suplimentare
const [uid, name] = user
console.log(uid, name, user[User.name])

// Erorile de business puternic tipizate sunt decodate automat și apoi aruncate
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Push-urile de streaming de pe server returnează un AsyncIterable și suportă anularea activă prin AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Reguli de batchare și trimitere directă:

- Apelurile unare pe aceeași rută sunt puse în coadă, iar un microtask este programat pe primul element pentru a goli coada în bloc; când numărul de elemente din coadă sau numărul de octeți codificați atinge limita, batch-ul este trimis imediat.
- Apelurile de reîncercare care transportă antetul captcha c, payload-urile supradimensionate care depășesc pragul de octeți pentru un singur lot și apelurile de streaming de pe partea de server ocolesc automat coada de procesare în loturi și emit cereri PUT independente, prevenind ca anularea unei cereri de streaming din partea frontend-ului să întrerupă accidental apelurile scurte din același lot.

## Cache dinamic de certificate

Pentru scenarii TLS și QUIC cu domenii multiple, oferă un contract de încărcare a certificatelor și un cache fără blocări, pe un singur nucleu:

- Adaptare decuplată a stocării: hio_cert_trait::CertLoader nu impune legătura Send, astfel încât stratul subiacent poate deține direct un grup de conexiuni local firului de execuție; load acceptă un SNI opțional (returnează CertScope::Default când SNI lipsește) și suportă domeniile Exact și Wildcard.
- Coalesceri și eliminări concurente: hio_cert::CertStore este partajat printr-un Rc per-nucleu; încărcările concurente „la rece" pentru același domeniu sunt coalesceate într-o singură preluare de la sursă, cu control al timpului de așteptare; suportă politicile de eliminare S3-FIFO și LRU, cache-ul negativ pentru rezultate goale și erori, precum și curățarea periodică în fundal.
- Eliminare sigură la expirare: atunci când este detectat un certificat expirat, un obiect ExpiredCert care conține amprenta SHA-256 a certificatului frunză este transmis către CertLoader::remove, prevenind ștergerea accidentală a unui certificat nou emis în timpul unei reînnoiri concurente.
- Reutilizare între protocoale: același CertStore generează și stochează în cache configurații de server TCP și QUIC prin intermediul metodelor resolve_tcp și resolve_quic, în funcție de listele ALPN configurate, și implementează interfața SniResolve pentru integrarea directă cu procesul de handshake TLS.

## Închidere ordonată și reporniri fără întreruperi

### Semnale de închidere și drenarea conexiunilor

Serverul monitorizează semnalele de întrerupere și de terminare prin intermediul hio_signal::ShutdownFlag (Server::with_shutdown_flag sau fațada Server::with_ctrl_c):

- La primirea semnalului, oprește imediat acceptarea de noi conexiuni, trezește și închide conexiunile inactive de lungă durată; simultan, trimite cadre GOAWAY către conexiunile active HTTP/2 și HTTP/3 pentru a notifica clienții să migreze.
- Așteaptă ca cererile în curs de execuție și fluxurile active să se finalizeze în mod natural în intervalul drain_timeout, apoi recuperează ordonat conexiunile rămase și termină procesul la expirarea timpului de așteptare.

### Repornire la cald pe Linux și integrare cu systemd

Țintind o arhitectură Linux cu bucle de evenimente independente per nucleu, hio_restart și hio_quic_dcid lucrează împreună pentru a realiza o repornire la cald fără pierderi de pachete:

- Împărțirea traficului la nivel de kernel și migrarea TCP: fiecare nucleu de lucru ascultă pe port prin intermediul SO_REUSEPORT; pe Linux, KernelRouter creează o hartă partajată și atașează un BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Odată ce noua instanță este pregătită, generația active_gen este comutată pentru a direcționa noile conexiuni către noul proces, în timp ce net.ipv4.tcp_migrate_req migrează conexiunile aflate în curs de handshake care nu au fost încă preluate prin accept.
- Routarea QUIC bazată pe DCID: serverul QUIC codifică versiunea magică, numărul generației și ID-ul nucleului de lucru în identificatorul de conexiune de destinație DcidRoute. În timpul ferestrei de upgrade, programul eBPF direcționează pachetele de handshake cu antet lung către noua generație și pachetele de date cu antet scurt care poartă generația veche înapoi către nucleul corespunzător al procesului vechi, care cooperează emițând HTTP/3 GOAWAY pentru a ghida migrarea clientului.
- Fluxul de coordonare systemd: unitatea de serviciu utilizează modul Type=notify; SdNotify raportează stările Ready, Reloading și Stopping către systemd și transferă descriptorul de fișier al hărții BPF printr-un socket de domeniu Unix înainte de a notifica instanța veche să finalizeze drenarea.
- Mașină de dezvoltare și fallback pentru medii restricționate: pe macOS sau în medii care nu dispun de privilegiile CAP_BPF / CAP_NET_ADMIN, sistemul revine automat la transferul descriptorului de fișier de ascultare printr-un socket de domeniu Unix SCM_RIGHTS (handoff_listener) și finalizează drenarea conexiunilor în colaborare cu GOAWAY.

## Construirea acestui spațiu de lucru

Crate-urile depind de runtime printr-o cerință `path` alături de o `version` din registru, astfel încât o copie a [hio](https://atomgit.com/net3/hio) trebuie să se afle alături de acest depozit. `cargo publish` elimină calea și păstrează cerința de versiune, deci structura locală nu modifică versiunea de lansare.
