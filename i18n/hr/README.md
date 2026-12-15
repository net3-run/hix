# hio_api

Objedinjeni okvir za HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamičko predmemoriranje certifikata i grupnu obradu u strujanju, izgrađen na hioovu asinkronom radnom okruženju s podacima vezanima za nit te [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) binarnom kodeku s stupčevima.

Svi RPC zahtijevi ujednačeno koriste PUT; ulazni podaci, izlazni podaci i poslovne pogreške kodirani su pomoću icodea. Jedan zahtjev podržava multipleksirane istodobne pozive i poslužiteljsko strujno slanje, dok se inkrementalni enumeracijski tip i modul za pozivanje na stranici preglednika automatski generiraju isključivo na temelju konvencija, bez makronaredbi i skeniranjem.

## Ciljevi dizajna

- Objedinjeni poslužitelj s više protokola: HTTP/1.1 dostupan je zadano, dok se TLS, HTTP/2 (s potpuno vlastitim QUIC-om) i HTTP/3 omogućuju prema potrebi putem značajki, pružajući dosljednu apstrakciju usmjeravanja i odgovora u strujanju.
- Arhitektura bez zaključavanja vezana uz nit: nasljeđuje hioov model ekskluzivnih petlji događaja za svaku jezgru; kritične staze ne uključuju zaključavanja između jezgri, atomske operacije ni okvire za dinamičko raspoređivanje, a lanac posrednika monomorfizira se tijekom kompilacije.
- Grupirana grupna obrada i multipleksirano strujanje: podržava pridruživanje neovisnih posrednika rutama. Istodobni pozivi istoj ruti spakirani su u jedan PUT; poslužitelj ih izvršava paralelno i vraća rezultate redoslijedom dovršetka putem eksplicitnog strujanja omeđenog okvicima, a podržava i kontinuirano poslužiteljsko slanje za jedan poziv.
- Mehanizam barijere za zapisivanje zaglavlja: generator koda tijekom kompilacije skenira potpise sučelja radi pronalaženja SetCookie ili SetHeader i generira RpcHandler::writes_head. Poslužitelj odgađa slanje zaglavlja odgovora sve dok se svi pozivi za zapisivanje zaglavlja ne dovrše, a zatim spaja zaglavlja i nastavlja strujno slanje izlaza.
- Dinamičko predmemoriranje certifikata bez zaključavanja na jednoj jezgri: certifikati se učitavaju prema potrebi na temelju SNI-ja i objedinjuju istodobne zahtjeve; podržava dijeljenje divljih znakova i povratne pozive za istek. Ista instanca predmemoriranja izdaje zasebne konfiguracije poslužitelja za TCP i QUIC na temelju ALPN-a.
- Generiranje koda isključivo na temelju konvencija, bez makronaredbi: koristi se parsiranje Rustove sintakse za skeniranje direktorija s konvencijama i javnih asinkronih funkcija, pri čemu se inkrementalno održava enumeracija funkcija s ID-ovima koji se nikada ne ponavljaju te dispečer; prema potrebi generiraju se JS moduli koji se mogu ukloniti tijekom optimizacije i potpune deklaracije tipova usklađene s [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Neometano automatsko grupiranje i ponovni pokušaj CAPTCHA-e: vremensko okruženje preglednika automatski grupira mikrotaskove po rutama; pozivi strujanja na strani poslužitelja šalju se neovisno i podržavaju otkazivanje. Kada se aktivira statusni kod CAPTCHA-e, skočni prozori se ne spajaju — svaki se poziv ponovno pokušava zasebno, a vjerodajnice se vraćaju putem zaglavlja zahtjeva.
- Ponovno pokretanje bez prekida i uredno gašenje: integrira signal ShutdownFlag za postupno dovršavanje aktivnosti te pruža tijek vrućeg ponovnog pokretanja bez gubitka paketa na Linuxu, u koordinaciji sa systemd-om, obuhvaćajući migraciju TCP-a i usmjeravanje QUIC-a na razini jezgre na temelju kodiranja DCID-a.

## Raspored modula

Ovaj radni prostor sadrži samo višerazinsku RPC skupinu:

- core (hio_api_core): jezgra za strujnu obradu u grupama na temelju icodea, koja definira eksplicitno okviranje odgovora, statusne kodove State, kontekst zahtjeva Ctx i pristup svojstvima, predmemoriranje izvlačivača po grupi, prepreku RpcHandler::writes_head za zapisivanje početka te StreamTx.
- cookie (hio_api_cookie): srednji sloj za uređajske kolačiće i izvlačivač DeviceId-a; jedan i Cookie nosi identifikator fiksne duljine i datum izdavanja.
- captcha (hio_api_captcha): izvlačivač vjerodajnica za ponovni pokušaj CAPTCHA-e, dekodiranje base64url-a bez dodatka u zaglavlju c.
- gen (hio_api_gen / hio-api-gen): alat za skeniranje Rustove sintakse i generiranje koda s interfejsom naredbenog retka koji analizira argumente putem clap_args te proizvodi postupno stabilnu Func enumeraciju, dispečer na strani poslužitelja, module kodeka za prednju stranu i deklaracije tipova.
- js: vremensko okruženje na strani preglednika _.js koje pruža red za automatsko spajanje grupa na temelju mikrotaskova, analizu okvira strujanja, neovisni ponovni pokušaj CAPTCHA-e i čučnjeve za statusne kodove.

## Ergonomija pozadinskog sustava

### Definicija sučelja na temelju konvencija, bez makronaredbi

U skladu s konvencijama direktorija sustava [hpc](https://github.com/i18n-site/hpc), javni podmoduli unutar korijena skeniraju se i odgovaraju grupama ruta; javne asinkrone funkcije unutar podmodula izravno se izlažu kao sučelja bez potrebe za anotacijama proceduralnih makronaredbi na poslovnim funkcijama.

Primjerice, preslikavanje direktorija izgleda ovako:

- pub mod pub_api u api/mod.rs izlaže se kao modul usmjeravanja gen::pub_api
- pub async fn signin u api/auth.rs izlaže se kao sučelje unutar te grupe.

Parametri se tijekom analize sintakse automatski razvrstavaju prema tipu:

- Osnovni tipovi i rukovatelji okvira, uključujući &Ctx, SetCookie, SetHeader i StreamTx, ne uključuju se u popis parametara prednje strane.
- Ekstraktori se ujednačeno deklariraju putem Ext-a, npr. Ext(user): Ext<AuthUser>; poslovni tipovi koriste pune putanje, npr. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, koje automatski izdvaja kontekst na strani poslužitelja.
- Svi preostali parametri preslikavaju se na argumente poziva prednjeg sučelja redoslijedom deklaracije, pri čemu se cijeli sadržaj prenosi kao icode.

Primjer poslovne funkcije:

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

// Unarni poziv: izostavite drugi generički parametar kada nije potreban vlastiti tip pogreške.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Prilagođeni ekstraktori i snažno tipizirane poslovne pogreške.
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

// Write-head sučelje: označeno kao true u generiranom writes_headu kada potpis sadrži SetCookie ili SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Vraća CAPTCHA statusni kod s opcionalnim opterećenjem izazova.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Poslovne pogreške automatski se pretvaraju u snažno tipizirane okvire pogreške putem ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Streaming push s poslužitelja: kontinuirano emitiranje unosa putem StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Kada se klijent odspoji, send vraća pogrešku; odmah izlazite i oslobodite upstream zadatak.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktori i predmemoriranje unutar paketa

Konkurentni pozivi u istom paketu dijele kontekst zahtjeva Ctx. Čim prilagođeni ekstraktor implementira Extract, pohranjuje se prema TypeId-u u thread-local kontekstu unutar tog paketa, što sprječava višestruke konkurentne potpozive da suvišno upituju prijavno stanje ili bazu podataka.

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
      // Prestane prekida trenutni podpoziv izravno s kodom statusa okvira.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Baza za upis zaglavlja i konkurentno izvršavanje

HTTP zaglavlja odgovora moraju se poslati prije prvog dijela tijela; u suprotnom poslužitelj više ne može izdati Set-Cookie.

Generator koda generira RpcHandler::writes_head(&self, func_id: u32) -> bool na temelju potpisa poslovnih funkcija; poslužitelj prebacuje način izlaza ovisno o tome sadrži li skup pozive za upis zaglavlja:

- Za običan skup bez sučelja za upis zaglavlja, najvanjski posrednički sloj izbacuje HTTP zaglavlja odgovora odmah nakon upisa; podpozivi se izvršavaju konkurentno i natrag upisuju okvire u redoslijedu završavanja.
- Kada skup sadrži sučelja za upis zaglavlja, svi podpozivi i dalje se pokreću konkurentno, ali izbacivanje HTTP zaglavlja odgovora odgađa se dok svaki poziv za upis zaglavlja ne završi; okviri od ranije završenih običnih poziva privremeno se smještaju u memorijski međuspremnik. Kada zadnji poziv za upis zaglavlja završi ili prije vremena izađe, zaglavlja odgovora spajaju se i odmah šalju, međuspremnik se isprazni i izravni strujni izlaz se nastavlja.

### Usmjeravanje, posrednički slojevi i pokretanje

Usmjeravanje koristi lančano općenito sastavljanje, podržavajući koegzistenciju običnih HTTP truda i grupiranih truda za obradu skupova; svi trudi i posrednički slojevi monomorfizirani su u vrijeme kompilacije bez prekomjernosti dinamičke raspodjele. Slojevi obavijaju od unutarnjeg prema vanjskom u redoslijedu registracije; kasnije registrirani slojevi nalaze se na vanjskoj strani i prvi primaju zahtjeve.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Javna grupa: montira posrednički sloj Cookie identifikatora uređaja
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grupa za autenticaciju: po potrebi dodaje neovisne posredničke slojeve prije spajanja s glavnim trudom
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Običan HTTP trud.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Zajednički vanjski posrednički slojevi.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Kolačići uređaja s drugog podrijetla zahtijevaju da se vjerodajnice izričito omoguće
        .with_credential(true)
        // Zaglavlje za ponovni pokušaj provjere Captcha zahtijeva izričito dopuštenje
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

Osnovni hio_srv::Server pruža upravljaču izričite ulazne točke Server::on(core, addr) i Server::with_listener(listener); kada je značajka h3 omogućena, with_alt_svc i serve_h3(app, h3_cfg) omogućuju istodobno pružanje usluga HTTP/1.1, HTTP/2 i HTTP/3 na istoj luci, uz dijeljenje iste rutiranja, međusloja i zastavice za gašenje.

### Međuslojevi i alati za zahtjeve

Sažeto iz [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) i [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) u međuslojeve i izdvajivače koji koriste lokalne podatke niti. Kolačiće uređaja pruža `hio_api_cookie`, općeniti HTTP međusloj `hio_srv_mw`, a vjerodajnice za Captchu `hio_api_captcha`:

- CookieI: koristi jedan kolačić i čija je vrijednost šesnaestobajtni identifikator uređaja plus fiksni četveroznamenkasti datum izdavanja; ako nedostaje ili je neispravan, generiraju se nasumični bajtovi i dostavljaju se kodirani u base64url, uz atribute HttpOnly, Secure, Path=/, Partitioned i maksimalno razdoblje valjanosti od četiristo dana.
- Automatsko obnavljanje: kada datum izdavanja premašuje zadani interval obnavljanja od približno 12 dana ili pada u budućnost, isti se kolačić i ponovno izdaje s ažuriranim datumom izdavanja; za zahtjeve unutar tog intervala ne ispisuje se zaglavlje odgovora. Granični proksi koriste prvih 22 znaka kao stabilnu ključnu vrijednost za rutiranje.
- Politika domene: zadano se koristi CookieDomain::AUTO_TLD, koji izvlači završnu oznaku javnog sufiksa iz zahtjeva Host (može se prilagoditi putem with_tld_level); CookieDomain::fixed za navedenu fiksnu domenu i CookieDomain::HOST_ONLY za ograničavanje na trenutačni Host također su podržani.
- RealIp: zaglavlja proksija nisu zadano pouzdana; nakon poziva .trusted() stvarna adresa klijenta određuje se redoslijedom prioriteta CF-Connecting-IP, X-Real-IP, X-Forwarded-For, a kao posljednja mogućnost koristi se adresa veze s peerom kada nijedno zaglavlje ne odgovara ili pouzdanost nije omogućena.
- CaptchaToken: čita vjerodajnicu Captcha kodiranu u base64url iz zaglavlja za ponovni pokušaj c i ubacuje je u kontekst radi provjere API-ja.
- Cors: podržava CorsOrigin::Any, CorsOrigin::Echo i CorsOrigin::Fixed; automatski preuzima OPTIONS preflight zahtjeve i vraća 204; zadano je dopušten samo content-type, a captcha zaglavlje dodaje se putem allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: na razini middlewarea provjerava ograničenje duljine tijela zahtjeva u bajtovima i vraća 413 Payload Too Large kada se prekorači.
- TraceLog: kada je odgovarajući cilj Info logiranja omogućen, bilježi metodu, putanju, kod statusa, adresu peer-a i trajanje u mikrosekundama svakog zahtjeva.

## Žičani protokol i kodovi statusa

### Okviriranje zahtjeva i odgovora

Metoda zahtjeva fiksirana je na PUT; tijelo je jedan icode-kodirani CallLi:

- id_li: popis rednih brojeva poziva; redni brojevi jedinstveni su unutar iste serije.
- func_li: Popis ordinala funkcija
- arg_li: Popis icode-kodiranih bajtovnih opterećenja za odgovarajuće argumente

Odgovor vraća HTTP 200, koristeći eksplicitno okviriranje temeljeno na duljini unutar HTTP/1.1 Transfer-Encoding: chunked ili DATA toka HTTP/2 i HTTP/3; parsiranje je neovisno o granicama segmentacije transportnog sloja:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Unutar iste serije, različiti call_id-ovi zapisuju se natrag u stvarnom redu dovršetka; poslužiteljska krajnja točka s protokom emitira više uzastopnih StreamItem okvira za isti call_id, nakon čega slijedi StreamEnd ili okvir pogreške. Kada je call_id 0, to označava pogrešku okviriranja na razini serije, poput neuspjeha dekodiranja, prekoračenja broja ili prekoračenja ograničenja veličine.

### Definicije kodova statusa

Temeljna reprezentacija koristi u8 za status pojedinačnog poziva; okvir rezervira sljedeće semantičke značenja:

- Ok: Jednostavni poziv uspio; opterećenje su icode bajtovi povratne vrijednosti
- StreamItem: Pojedinačni element podataka u protoku; opterećenje su icode bajtovi tipa elementa
- StreamEnd: Protok normalno dovršen; opterećenje je prazno
- Err: Vraćena poslovna pogreška; opterećenje su icode bajtovi tipa pogreške krajnje točke
- Captcha: Potrebna je ljudska provjera; opterećenje je opcionalni podatak captcha izazova
- NeedSignin: Nije prijavljeno ili je sesija istekla
- NoPermission: Nedovoljna ovlaštenja
- RateLimit: Aktivirano ograničenje stope
- MissFunc: Ordinal funkcije nije pronađen ili je povučen iz upotrebe
- ArgsInvalid: Neuspjeh dekodiranja tijela zahtjeva, ulaznih argumenata ili captcha zaglavlja zahtjeva.
- BatchLimit: Broj poziva ili veličina opterećenja po seriji prekoračila ograničenje
- Internal: Neočekivana interna pogreška poslužitelja
- MiddlewareErr: Middleware odbio ili nije uspio izvršiti

### Mehanizam ponovnog pokušaja Captche

Kada više istodobnih pod-poziva istovremeno aktivira Captchu, sučelje ne spaja upite za Captchu; umjesto toga, za svaki call_id zasebno poziva asinkronu funkciju Captche koju je registrirao korisnik, a zatim izravno na server šalje jedan PUT zahtjev koji u zaglavlju HTTP zahtjeva `c` prenosi vjerodajnicu kodiranu u formatu base64url.

## Generiranje koda i inkrementalna evolucija

### Skeniranje i argumenti CLI alata

CLI alat analizira argumente putem clap_args te skenira javne module i funkcije unutar navedene izvorne direktorije:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Pozicijski argument: putanja do izvorne direktorije Rust API-ja (koja sadržava mod.rs ili lib.rs).
- --rs: Izlazna direktorija za generirane Rust enumeracije, veze ruta i dispečer
- --js: Izlazna direktorija za generirane frontend kodeke, funkcije krajnjih točaka i deklaracije tipova
- --runtime: Putanja uvoza frontend runtimea u generiranom kodu; zadano je ./_.js
- --icode-pkg: Naziv paketa uvoza za osnovni icode runtime u generiranom kodu; zadano je @i18n.site/icode.
- --bigint-type: Preslikava navedeni alias tipa na BigInt kodek (u64n ili i64n); podržane su vrijednosti odvojene zarezima ili ponovljeni zastori.

### Inkrementalno stabilne enumeracije i generiranje struktura argumenata

Prilikom svakog skeniranja najprije se čitaju postojeće generirane datoteke, a redni brojevi usklađuju prema punom nazivu funkcije; nove funkcije dobivaju sljedeći uzastopni broj, obrisane funkcije zadržavaju svoj broj kao komentarski označivač koji se nikada ne ponovno upotrebljava, a obnovljena funkcija istog naziva nastavlja upotrebljavati svoj prvotni broj, čime se osigurava kompatibilnost protokola između verzija tijekom sivih izdanja i hitnih ponovnih pokretanja:

```rust
// NE UREĐIVATI, GENERIRANO ALATOM hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Za argumente poslovnih funkcija (osim parametara okvira) automatski se primjenjuju sljedeća pravila:

- Nula poslovnih argumenata: izravno se šalje prazan sadržaj; struktura se ne generira.
- Jedan poslovni argument koji je već prilagođena struktura: ta se struktura izravno ponovno upotrebljava.
- Jednostavni ulazni parametri skalarne, kontejnerske ili enumeracijske vrste, kao i funkcije s više parametara, automatski sintetiziraju skrivenu ulaznu strukturu u generiranoj datoteci radi prenošenja icode metapodataka i završnih napomena, što olakšava naknadno dodavanje opcionalnih parametara na kraj bez narušavanja kompatibilnosti sa starim klijentima.
- Ako poslovna funkcija prima argumente kao &str ili &[u8], generirana struktura argumenata automatski nosi parametre životnog vijeka i pozajma iz buffera zahtjeva s dekodiranjem bez kopiranja; završni uzastopni Option parametri automatski se označavaju icode oznakama zadanih vrijednosti.

### Praćenje i validacija dostižnosti tipova

Skener kreće od korijenskih tipova sučelja koje izlaže svaka ruta i prati prema dolje kroz argumente, povratne vrijednosti, StreamTx stavke i poslovne pogreške kako bi pratio prilagođene strukture, enumeracije i alijase tipova referencirane između modula i radnog prostora:

- Generiraju se samo tipovi koji su zaista dostižni iz sučelja; internim privatnim podaci struktura ne izlažu se prednjem kraju.
- Generičke strukture monomorfiziraju se prema tipovskim argumentima sučelja; alijasi tipova transparentno se rješavaju.
- Atributi za preskakanje na razini polja i const zadane vrijednosti sinkronizirani su; ako zadana vrijednost sadrži složeni izraz koji se ne može evaluirati na statičkoj strani, prijavljuje se pogreška tijekom skeniranja.
- Za cijelobrojne tipove koji zahtijevaju punu šezdesetčetkro-bitnu točnost, --bigint-type preslikava navedeni alias na BigInt kodek kako bi se izbjegao gubitak točnosti zbog zbrojivih brojeva dvostruke točnosti u pregledniku.
- Ako dostižni prilagođeni tipu nedostaje icode Encode ili Decode derive, faza skeniranja prijavljuje pogrešku s točnim putem do datoteke.

### Struktura JS artefakta i prolazni prijenos komentara

U skladu s stilom statičke kompilacije [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), generiranje prednjeg koda implementirano je u čistom Rustu, bez ovisnosti o host Node ili Bun okruženju za izvršenje:

- Strukture i koronci zadržavaju svoju kompaktnu pozicijsku predstavu niza; u vrijeme kompilacije, često korišteni nativni kombinatori izdvajaju se u zajedničke _e.js i _d.js; tipovi s istim potpisom žice automatski se ponovno izvoze za ponovnu upotrebu, omogućujući tree-shaking bundlera po potrebi.
- Objekt konstanti s indeksima polja generira se u sinkronizaciji s svakom strukturom, podržavajući i destrukciju niza i pristup polju na temelju naziva putem konstanti indeksa, bez pretpreme ovojnica objekta.
- Enumeracije bez opterećenja generiraju imenovane cjelobrojne konstantne objekte; enumeracije s opterećenjem generiraju diskriminirane unije koronaca; enumeracije i strukture poslovnih pogrešaka automatski se vezuju na dekodere pogreške odgovarajućeg poziva.
- Svaka datoteka sučelja uvozi osnovne primitive pozivanja iz ./_.js, automatski vezujući ID funkcije, enkoder ulaza, dekodere izlaza i dekodere pogreške.
- Također sinhrono generira potpune datoteke deklaracija .d.ts, koristeći TypeScriptove imenovane tuple za očuvanje svih imena polja, konstantnih tipova indeksa polja i definicija varijanti enumeracija.
- Izvlači dokumentacijske komentare iz izvornog koda Rusta i automatski ih prenosi u funkcije, parametre, strukture, polja i varijante enumeracija u generiranim datotekama .js i .d.ts.

## Ergonomija frontenda

### Konfiguracija runtimea

Frontend runtime ./_.js izlučuje State, StatusError i sljedeće hookove za konfiguraciju okruženja:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Postavite osnovnu adresu API-ja ili prefiks rute
setBase('/api')

// Neobavezno: prilagodite granicu paketa (zadano: do 64 stavke i 256 KiB po paketu).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registrirajte asinhronu logiku skočnog prozora za CAPTCHA; svaki pokidač ga poziva zasebno, bez spajanja
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registrirajte globalni hook za kodove statusa; povratna vrijednost može se upotrijebiti za odjavu.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Poslovni pozivi i automatsko grupiranje u pakete

Generirane frontend funkcije ponašaju se jednako kao obične asinhrone funkcije; runtime održava red čekanja po ruti i podržava prijenos signala i zaglavlja putem neobaveznog završnog parametra:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Pozivi istoj ruti unutar iste petlje događaja automatski se spajaju u jedan PUT putem mikrozadataka
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Polja se mogu pristupiti putem destrukture ili konstanti indeksa strukture, bez dodatnih omotačkih objekata
const [uid, name] = user
console.log(uid, name, user[User.name])

// Jako tipizirane poslovne pogreške automatski se dekodiraju, a zatim bacaju
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Pogrešna lozinka')
  }
}

// Strujanje na poslužitelju vraća AsyncIterable i podržava aktivno otkazivanje putem AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Pravila grupiranja u pakete i izravnog slanja:

- Unarni pozivi na istoj ruti stavljaju se u red, a na prvoj stavki raspoređuje se mikrozadatak za masovno pražnjenje reda; kada broj stavki u redu ili broj kodiranih bajtova dosegne granicu, paket se odmah šalje.
- Pozivi za ponavljanje s zaglavljem captcha c, preveliki okviri podataka koji premašuju prag bajtova za jednu seriju te pozivi s protokom na strani poslužitelja automatski zaobilaze red serija i pokreću neovisne zahtjeve PUT, čime se sprječava da otkazivanje zahtjeva s protokom na sučelju slučajno prekinе kratke pozive u istoj seriji.

## Dinamički predmemorijal certifikata

Za scenarije s TLS-om i QUIC-om na više domena pruža ugovor za učitavanje certifikata i bezblokirni predmemorijal s jednom jezgrom:

- Odvojena prilagodba pohrane: hio_cert_trait::CertLoader ne zahtijeva ograničenje Send, pa temeljni sloj može izravno držati lokalni bazen veza za svaku nit; metoda load prihvaća opcionalni SNI (kada SNI nije prisutan vraća CertScope::Default) te podržava opsege Exact i Wildcard.
- Konkurentno objedinjavanje i izbacivanje: hio_cert::CertStore dijeli se putem Rc-a po jezgri; konkurentna učitavanja iz hladnog stanja za isti domen objedinjuju se u jedan upit prema gore s kontrolom vremenskog ograničenja; podržava politike izbacivanja S3-FIFO i LRU, negativno predmemoriranje praznih rezultata i pogrešaka te periodično čišćenje u pozadini.
- Uklanjanje bez rizika od isteka: kada se otkrije certifikat kojem je istekao rok, u CertLoader::remove proslijeđuje se ExpiredCert koji sadržava otisak SHA-256 listnog certifikata, čime se sprječava slučajno brisanje novoutkanog certifikata tijekom konkurentnog obnavljanja.
- Reupotreba između protokola: isti CertStore generira i predmemorira konfiguracije poslužitelja za TCP i QUIC putem metoda resolve_tcp i resolve_quic u skladu s konfiguriranim popisima ALPN-a, te implementira sučelje SniResolve za izravnu integraciju s rukovanjem TLS-om.

## Uređeno gašenje i ponovni pokretaji bez prekida

### Signali gašenja i ispražnjavanje veza

Poslužitelj prati signale prekida i završetka putem hio_signal::ShutdownFlag (Server::with_shutdown_flag ili sučelja Server::with_ctrl_c):

- Nakon primitka signala odmah prestaje prihvaćati nove veze te budi i zatvara neaktivne dugotrajne veze; istodobno šalje okvire GOAWAY aktivnim HTTP/2 i HTTP/3 vezama kako bi obavijestio klijente da se presele.
- Čeka da se zahtjevi u tijeku i aktivni tokovi prirodno dovrše unutar vremenskog okvira drain_timeout, a zatim uredno povlači preostale veze i po isteku vremena završava proces.

### Brzo ponovno pokretanje na sustavu Linux i integracija sa systemd-om

Usmjeren na arhitekturu Linuxa s neovisnim petljama događaja po jezgri, hio_restart i hio_quic_dcid zajedno omogućuju brzo ponovno pokretanje bez gubitka paketa:

- Podjela prometa i migracija TCP-ja na razini jezgre: svako radno jezgro sluša na portu putem SO_REUSEPORT; na Linuxu KernelRouter stvara zajedničku mapu i pridružuje BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Kada nova instanca bude spremna, generacija active_gen se prebacuje kako bi se nove veze usmjeravale na novi proces, dok net.ipv4.tcp_migrate_req migrira veze u fazi rukovanja koje još nije preuzeo poziv accept.
- Usmjeravanje QUIC-a na temelju DCID-a: QUIC poslužitelj kodira magičnu verziju, broj generacije i ID radnog jezgra u identifikator odredišne veze DcidRoute. Tijekom razdoblja nadogradnje, eBPF program usmjerava pakete rukovanja s dugim zaglavljem na novu generaciju, a pakete podataka s kratkim zaglavljem koji nose staru generaciju vraća odgovarajućem jezgru starog procesa, koji surađuje slanjem HTTP/3 GOAWAY kako bi usmjerio migraciju klijenta.
- Tok koordinacije sustava systemd: servisna jedinica koristi način Type=notify; SdNotify izvješćuje sustavu systemd o stanjima Ready, Reloading i Stopping te prepušta datotekni deskriptor BPF mape putem Unixove domenske utičnice prije nego što obavijesti staru instancu da dovrši ispražnjenje.
- Rezervni način na razvojnom računalu i u ograničenom okruženju: na macOS-u ili u okruženjima bez privilegija CAP_BPF / CAP_NET_ADMIN, sustav se automatski prebacuje na prepuštanje datoteknog deskriptora preslušavanja putem Unixove domenske utičnice SCM_RIGHTS (handoff_listener) te u suradnji s GOAWAY dovršava ispražnjenje veza.

## Izgradnja ovog radnog prostora

Krate ovise o runtime-u putem zahtjeva `path` uz registarski `version`, pa se klon [hio](https://atomgit.com/net3/hio) mora nalaziti pokraj ovog spremišta. `cargo publish` uklanja putanju i zadržava zahtjev za verzijom, pa lokalni raspored ne mijenja objavljenu verziju.
