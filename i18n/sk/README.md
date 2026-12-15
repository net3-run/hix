# hio_api

Jednotný rámec pre HTTP (HTTP/1.1, HTTP/2, HTTP/3), dynamickú medzipamäť certifikátov a streamové dávkové spracovanie, postavený na asynchrónnom runtime hio s vlákno-lokálnymi kontextami a stĺpcovom binárnom kodeku [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Všetky požiadavky RPC jednotne používajú metódu PUT; vstupy, výstupy aj obchodné chyby sa kódujú pomocou icode. Jedna požiadavka podporuje multiplexované súbežné volania a streamové odosielanie na strane servera. Prírastkový výčet a modul pre volanie z prehliadača sa automaticky generujú na základe čistých konvencií a skenovania bez makier.

## Ciele návrhu

- Jednotný viaceroprotokolový server: HTTP/1.1 je k dispozícii predvolene, zatiaľ čo TLS, HTTP/2 (s úplne vlastnou implementáciou QUIC) a HTTP/3 sa aktivujú podľa potreby prostredníctvom funkcií a poskytujú konzistentnú abstrakciu smerovania a streamovaných odpovedí.
- Vlákno-lokálna architektúra bez zámkov: Preberá model exkluzívnych event-loopov pre každé jadro z hio; horúce cesty neobsahujú zámky medzi jadrami, atomárne operácie ani boxovanie dynamického dispatchu a reťazec middleware sa monomorfizuje počas kompilácie.
- Skupinové dávkové spracovanie a multiplexované streamovanie: Podporuje pripájanie nezávislých middleware na trasy. Súbežné volania rovnakej trasy sa zbalia do jedného PUT; server ich vykoná paralelne a výsledky odošle v poradí dokončenia prostredníctvom explicitného streamovania s ohraničením rámčekov. Zároveň podporuje nepretržité odosielanie zo strany servera pre jedno volanie.
- Mechanizmus bariéry zápisu hlavy: Generátor kódu počas kompilácie skenuje signatúry rozhraní a vyhľadáva SetCookie alebo SetHeader, pričom generuje RpcHandler::writes_head. Server odkladá odoslanie hlavičiek odpovede až do dokončenia všetkých volaní zápisu hlavy, následne zlúči hlavičky a obnoví streamovaný výstup.
- Dynamická medzipamäť certifikátov bez zámkov na jednom jadre: Načítava certifikáty podľa potreby na základe SNI a slučuje súbežné požiadavky. Podporuje zdieľanie zástupných mien a spätné volania pri vypršaní platnosti. Rovnaká inštancia medzipamäte poskytuje konfigurácie servera pre TCP a QUIC podľa ALPN.
- Generovanie kódu založené výlučne na konvenciách a bez makier: Pomocou analýzy syntaxe Rustu skenuje adresár konvencií a verejné asynchrónne funkcie, pričom postupne udržiava výčet funkcií s identifikátormi, ktoré sa nikdy neopakovajú, a dispatchér. Podľa potreby generuje JS moduly s možnosťou odstránenia nepoužívaného kódu a úplné deklarácie typov v súlade s [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Plynulé automatické dávkovanie a opakovanie požiadaviek pri CAPTCHA: Runtime prehliadača automaticky zoskupuje mikroúlohy do dávok podľa jednotlivých trás; streamovacie volania na strane servera sa odosielajú nezávisle a podporujú zrušenie. Po aktivácii stavového kódu CAPTCHA sa vyskakovacie okná nezlúčia – každé volanie sa opakuje samostatne s povereniami vrátenými v hlavičkách požiadavky.
- Reštart bez prerušenia a kontrolované ukončenie: integruje signál ShutdownFlag na spracovanie zostávajúcich požiadaviek a v spolupráci so systemd poskytuje v systéme Linux postup reštartu za behu bez straty paketov, ktorý zahŕňa migráciu TCP a smerovanie QUIC na úrovni jadra založené na kódovaní DCID.

## Usporiadanie modulov

Tento pracovný priestor obsahuje iba nadradený balík RPC:

- core (hio_api_core): Jadro streamového dávkového spracovania založené na icode, ktoré definuje explicitné rámcovanie odpovedí, stavové kódy State, kontext požiadavky Ctx a prístup k vlastnostiam, ukladanie extraktorov do medzipamäte pre jednotlivé dávky, bariéru zápisu hlavičky RpcHandler::writes_head a StreamTx.
- cookie (hio_api_cookie): Middleware pre súbor cookie zariadenia a extraktor DeviceId; jediný súbor cookie i obsahuje identifikátor pevnej dĺžky a dátum vydania.
- captcha (hio_api_captcha): Extraktor poverení na opakovanie CAPTCHA, ktorý dekóduje base64url bez doplnenia v hlavičke c.
- gen (hio_api_gen / hio-api-gen): nástroj CLI na skenovanie syntaxe jazyka Rust a generovanie kódu, ktorý analyzuje argumenty pomocou clap_args a vytvára výčet Func stabilný pri inkrementálnom generovaní, dispečer na strane servera, moduly kodekov frontendu a deklarácie typov.
- js: runtime prehliadača _.js, ktorý poskytuje dávkový front s automatickým zlučovaním založeným na mikroúlohách, analýzu rámcov streamu, nezávislé opakovanie CAPTCHA a hooky pre stavové kódy.

## Ergonómia backendu

### Definícia rozhrania založená výhradne na konvenciách, bez makier

Podľa konvencií adresárovej štruktúry projektu [hpc](https://github.com/i18n-site/hpc) sa verejné podmoduly v koreňovom adresári prehľadávajú a zodpovedajú skupinám trás; verejné asynchrónne funkcie v podmodule sa priamo sprístupňujú ako rozhrania bez toho, aby bolo potrebné označovať funkcie obchodnej logiky anotáciami procedurálnych makier.

Mapovanie adresárov vyzerá napríklad takto:

- pub mod pub_api v súbore api/mod.rs sa sprístupňuje ako smerovací modul gen::pub_api
- pub async fn signin v súbore api/auth.rs sa sprístupňuje ako rozhranie v rámci tejto skupiny.

Parametre sa počas analýzy syntaxe automaticky klasifikujú podľa typu:

- Primitívy a popisovače rámca vrátane &Ctx, SetCookie, SetHeader a StreamTx sa nezahŕňajú do zoznamu parametrov frontendu.
- Extraktory sa jednotne deklarujú pomocou Ext, napr. Ext(user): Ext<AuthUser>; obchodné typy používajú úplné cesty, napr. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, ktoré automaticky extrahuje kontext na strane servera.
- Všetky zostávajúce parametre sa mapujú na argumenty volania predného konca v poradí deklarácie a celý náklad sa odosiela ako icode.

Príklad obchodnej funkcie:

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

// Unárne volanie: druhý generický parameter vynechajte, ak nie je potrebný vlastný typ chyby.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Vlastné extraktory a silno typizované obchodné chyby.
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

// Rozhranie na zápis hlavičky: v generovanom writes_head sa označí ako true, ak podpis obsahuje SetCookie alebo SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Vráti stavový kód CAPTCHA s voliteľným nákladom výzvy.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Obchodné chyby sa automaticky prevádzajú na silno typizované rámce chýb pomocou ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Strmý odosielací kanál na strane servera: priebežne odosiela položky cez StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Ak sa klient odpojí, odoslanie vráti chybu; okamžite ukončite a uvoľnite nadradenú úlohu.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extraktory a medzibatchové ukladanie do vyrovnávacej pamäte

Súbežné volania v rovnakom batchi zdieľajú kontext požiadavky Ctx. Keď vlastný extraktor implementuje Extract, uloží sa do vyrovnávacej pamäte podľa TypeId v kontexte vlákna v rámci daného batchu, čím sa zabráni tomu, aby viaceré súbežné podvolania zbytočne znova načítavali prihlasovací stav alebo databázu.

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
      // Priamo prerušte aktuálne podvolanie stavovým kódom rámca.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Bariéra Write-Header a súbežné vykonávanie

Hlavičky HTTP odpovede sa musia odoslať pred prvým blokom tela; inak už server nemôže odosielať Set-Cookie.

Generátor kódu vytvára RpcHandler::writes_head(&self, func_id: u32) -> bool na základe podpisov obchodných funkcií; server prepína režim výstupu podľa toho, či dávka obsahuje volania write-head:

- Pri bežnej dávke bez rozhraní write-head najvonkajší middleware okamžite po zapísaní odošle hlavičky HTTP odpovede; podvolania sa vykonávajú súbežne a rámce sa vracajú v poradí dokončenia.
- Keď dávka obsahuje rozhrania write-head, všetky podvolania sa naďalej spúšťajú súbežne, ale odoslanie hlavičiek HTTP odpovede sa odkladá až do dokončenia každého volania write-head; rámce z predčasne dokončených bežných volaní sa ukladajú do pamäťového vyrovnávacieho zásobníka. Keď sa posledné volanie write-head dokončí alebo predčasne ukončí, hlavičky odpovede sa zlúčia a okamžite odošlú, zásobník sa vyprázdni a priamy streamovaný výstup sa obnoví.

### Smerovanie, middleware a spúšťanie

Smerovanie využíva generickú zostavu založenú na reťazci a podporuje súbežné používanie bežných trás HTTP aj zoskupených trás dávkového spracovania; všetky trasy a middleware sa monomorfizujú počas kompilácie bez záťaže dynamického dispatchu. Vrstvy sa obaľujú od vnútornej po vonkajšiu v poradí registrácie; neskôr zaregistrované vrstvy sa nachádzajú na vonkajšej strane a prijímajú požiadavky ako prvé.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Verejná skupina: namontovať middleware Cookie s identifikátorom zariadenia
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Skupina overenia: voliteľne pripojiť nezávislý middleware pred zlúčením s hlavnou trasou
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Bežná trasa HTTP.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Zdieľaný vonkajší middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Súbory cookie zariadenia naprieč zdrojmi vyžadujú explicitné povolenie poverení
        .with_credential(true)
        // Hlavička opakovania captcha vyžaduje explicitné pridanie do zoznamu povolených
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

Podkladový server hio_srv::Server poskytuje explicitné vstupné body pre ovládače Server::on(core, addr) a Server::with_listener(listener); keď je funkcia h3 povolená, metódy with_alt_svc a serve_h3(app, h3_cfg) umožňujú súčasne obsluhovať HTTP/1.1, HTTP/2 a HTTP/3 na tom istom porte a zdieľajú rovnaké smerovanie, prostriedky a príznak ukončenia.

### Prostriedky a nástroje pre žiadosti

Vyčlenené z [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) a [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) do prostriedkov a extraktorov s platnosťou pre vlákno. Súbory cookie zariadenia poskytuje `hio_api_cookie`, všeobecné prostriedky HTTP `hio_srv_mw` a poverenia captcha `hio_api_captcha`:

- CookieI: používa jediný súbor cookie i, ktorého hodnota pozostáva zo šestnásťbajtového identifikátora zariadenia a pevne daného štvorznakového dátumu vydania; ak chýba alebo je nesprávne formátovaný, vygenerujú sa náhodné bajty a odoslajú v kódovaní base64url s atribútmi HttpOnly, Secure, Path=/, Partitioned a maximálnou platnosťou štyristo dní.
- Automatická obnova: ak dátum vydania prekročí predvolený interval obnovy približne 12 dní alebo je v budúcnosti, rovnaký súbor cookie i sa vydá nanovo s aktualizovaným dátumom vydania; pri žiadostiach v rámci tohto intervalu sa žiadna hlavička odpovede nezapisuje. Okrajové proxy používajú prvých 22 znakov ako stabilný smerovacie kľúč.
- Pravidlá domény: predvolene sa používa CookieDomain::AUTO_TLD, ktorý z hostiteľa žiadosti extrahuje koncovú etiku verejnej domény (možno upraviť pomocou with_tld_level); podporované sú tiež CookieDomain::fixed pre zadanú pevnú doménu a CookieDomain::HOST_ONLY na obmedzenie platnosti na aktuálny hostiteľ.
- RealIp: proxy hlavičky sa predvolene nedôveruje; po zavolaní .trusted() sa skutočná adresa klienta určí v poradí priorít CF-Connecting-IP, X-Real-IP, X-Forwarded-For, pričom v prípade, že žiadna hlavička nezodpovedá alebo dôvera nie je povolená, použije sa adresa peer spojenia.
- CaptchaToken: načíta poverenie captcha v kódovaní base64url z hlavičky opakovania c a vloží ho do kontextu na overenie API.
- Cors: podporuje CorsOrigin::Any, CorsOrigin::Echo a CorsOrigin::Fixed; automaticky zachytáva predbežné požiadavky typu OPTIONS a vráti 204; predvolane je povolená iba hlavička content-type a hlavička captcha sa pridáva prostredníctvom allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: overuje limit bajtovej dĺžky tela požiadavky na úrovni middleware a po prekročení vráti 413 Payload Too Large.
- TraceLog: keď je príslušný cieľ denníka Info povolený, zaznamenáva metódu, cestu, kód stavu, adresu peeru a trvanie každej požiadavky v mikrosekundách.

## Prenosový protokol a kódy stavu

### Rámcovanie požiadaviek a odpovedí

Metóda požiadavky je pevne stanovená na PUT; telom je jediný objekt CallLi kódovaný pomocou icode:

- id_li: zoznam poradových čísel volaní; poradové čísla sú jedinečné v rámci rovnakej dávky.
- func_li: Zoznam číselných hodnôt variánt výčtu funkcií
- arg_li: Zoznam bajtových náplní kódovaných pomocou icode pre príslušné argumenty

Odpoveď vráti HTTP 200 a používa explicitné rámcovanie založené na dĺžke v rámci HTTP/1.1 Transfer-Encoding: chunked alebo prúdu DATA protokolov HTTP/2 a HTTP/3; parsovanie je nezávislé od hraníc segmentácie na transportnej vrstve:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

V rámci rovnakej dávky sa rôzne call_id zapisujú späť v skutočnom poradí dokončenia; koncový bod so serverovým streamovaním vysiela viac po sebe idúcich rámikov StreamItem pre rovnaké call_id, po ktorých nasleduje rámik StreamEnd alebo rámik chyby. Ak je call_id 0, označuje to chybu rámcovania na úrovni dávky, napríklad zlyhanie dekódovania, prekročenie počtu alebo prekročenie limitu veľkosti.

### Definície kódov stavu

Podkladová reprezentácia používa pre stav jednotlivých volaní u8; framework si vyhradzuje nasledujúce významy:

- Ok: Unárne volanie bolo úspešné; náplň je bajtový záznam icode návratovej hodnoty
- StreamItem: Jedna položka streamovaných údajov; náplň sú bajty icode typu položky
- StreamEnd: Streamovanie bolo bežne ukončené; náplň je prázdna
- Err: Vrátene chyby obchodnej vrstvy; náplň sú bajty icode typu chyby koncového bodu
- Captcha: Je potrebné overenie človekom; náplň sú voliteľné údaje výzvy captcha
- NeedSignin: Nie ste prihlásení alebo relácia vypršala
- NoPermission: Nedostatočné oprávnenia
- RateLimit: Spustený limit rýchlosti
- MissFunc: Číselná hodnota funkcie nebola nájdená alebo bola vyradená z prevádzky
- ArgsInvalid: zlyhanie dekódovania tela požiadavky, vstupných argumentov alebo hlavičky captcha požiadavky.
- BatchLimit: Počet volaní alebo veľkosť dátového zaťaženia na jednu dávku prekročil limit
- Internal: Neočakávaná interná chyba servera
- MiddlewareErr: Middleware odmietol alebo zlyhal pri vykonaní

### Mechanizmus opätovného odoslania Captchy

Keď viaceré súbežné podvolania súčasne spustia Captchu, frontend nezlučuje výzvy Captchy; namiesto toho pre každé call_id nezávisle zavolá používateľom zaregistrovanú asynchrónnu funkciu Captchy a následne odošle jedinú požiadavku PUT s overovacími údajmi v kóde base64url v hlavičke HTTP požiadavky `c` priamo na server.

## Generovanie kódu a inkrementálny vývoj

### Skenovanie a argumenty CLI

Nástroj CLI analyzuje argumenty pomocou clap_args a skenuje verejné moduly a funkcie v určenom zdrojovom adresári:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Pozicionálny argument: cesta k zdrojovému adresáru Rust API (obsahujúcemu mod.rs alebo lib.rs).
- --rs: Výstupný adresár pre generované Rust enumy, väzby trás a dispatchér
- --js: Výstupný adresár pre generované frontendové kodeky, funkcie koncových bodov a deklarácie typov
- --runtime: Importná cesta k frontendovému runtime v generovanom kóde; predvolená hodnota je ./_.js
- --icode-pkg: Názov importného balíka pre základný runtime icode v generovanom kóde; predvolená hodnota je @i18n.site/icode.
- --bigint-type: Mapuje určený alias typu na kodek BigInt (u64n alebo i64n); podporuje hodnoty oddelené čiarkami alebo opakované príznaky.

### Inkrementálne stabilné enumy a generovanie štruktúr argumentov

Každý sken najprv prečíta existujúce generované súbory a zarovná číslovanie podľa úplného názvu funkcie; nové funkcie dostanú ďalšie poradové číslo, odstránené funkcie si zachovajú svoje číslo ako komentár-zástupný prvok, ktorý sa nikdy neopakuje, a obnovená funkcia s rovnakým názvom naďalej používa svoje pôvodné číslo, čím sa zabezpečí kompatibilita protokolu medzi verziami počas sivých vydaní a rýchlych reštartov:

```rust
// NEUPRAVOVAŤ, GENEROVANÉ NÁSTROJOM hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Pre argumenty obchodných funkcií (s výnimkou parametrov frameworku) sa automaticky uplatňujú tieto pravidlá:

- Žiadne obchodné argumenty: priamo sa odošle prázdne telo; žiadna štruktúra sa negeneruje.
- Jeden obchodný argument, ktorý je už vlastnou štruktúrou: táto štruktúra sa použije priamo.
- Jednotlivé skalárne, kontajnerové alebo enumové vstupné parametre, ako aj funkcie s viacerými parametrami, automaticky vytvoria skrytú vstupnú štruktúru v generovanom súbore, ktorá nesie koncové anotácie metadát icode, čo umožňuje jednoducho neskôr doplniť voliteľné parametre na koniec bez narušenia kompatibility so starými klientmi.
- Ak obchodná funkcia prijíma argumenty ako &str alebo &[u8], vygenerovaná štruktúra argumentov automaticky obsahuje parametre životnosti a pomocou dekódovania bez kopírovania preberá údaje z vyrovnávacej pamäte požiadavky; koncové po sebe idúce parametre typu Option sa automaticky označujú značkami predvolenej hodnoty icode.

### Sledovanie a overovanie dosiahnuteľnosti typov

Skener začína od koreňových typov rozhraní exponovaných jednotlivými trasami a postupuje nadol cez argumenty, návratové hodnoty, položky StreamTx a obchodné chyby, pričom sleduje vlastné štruktúry, výčty a typové aliasy odkazované naprieč modulmi a celým pracovným priestorom:

- Generujú sa iba typy, ktoré je skutočne možné dosiahnuť z rozhrania; interné súkromné dátové štruktúry nie sú vystavené prednému koncu.
- Generické štruktúry sa monomorfizujú podľa typových argumentov rozhrania; typové aliasy sa transparentne rozoberajú.
- Atribúty preskočenia a konštantnej predvolenej hodnoty na úrovni polí sa synchronizujú; ak predvolená hodnota obsahuje zložitý výraz, ktorý nemožno vyhodnotiť na statickej strane, počas skenovania sa nahlási chyba.
- Pre celočíselné typy vyžadujúce plnú 64-bitovú presnosť mapuje --bigint-type určený alias na kodek BigInt, čím sa predchádza strate presnosti spôsobenej číslami s dvojitou presnosťou v prehliadačoch.
- Ak dosiahnuteľný vlastný typ neobsahuje odvodzovanie icode Encode alebo Decode, fáza skenovania nahlási chybu spolu s presnou cestou k súboru.

### Štruktúra artefaktov JS a prenos komentárov

V súlade so štýlom statickej kompilácie [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) je generovanie kódu predného konca implementované v čistom Ruste bez závislosti od hostiteľského prostredia Node alebo Bun:

- Štruktúry a n-tice si zachovávajú kompaktnú reprezentáciu v podobe pozičných polí; v čase kompilácie sa opakovane používané natívne kombinátory extrahujú do zdieľaných súborov _e.js a _d.js; typy s rovnakou signatúrou na úrovni dátového toku sa automaticky reexportujú na opätovné použitie, čo umožňuje balíkovaciemu nástroju vykonávať tree-shaking podľa potreby.
- Ku každej štruktúre sa synchronizovane generuje objekt konštánt indexov polí, ktorý podporuje deštrukturalizáciu polí aj prístup k poliam podľa názvu prostredníctvom indexových konštánt, bez akéhokoľvek navyšujúceho objektového obalu.
- Výčty bez užitočného zaťaženia generujú pomenované objekty celočíselných konštánt; výčty s užitočným zaťažením generujú diferencované zjednotenia n-tíc; výčty a štruktúry obchodných chýb sa automaticky viažu na dekódovač chýb príslušného volania.
- Každý súbor rozhrania importuje základné primitíva volania zo ./_.js a automaticky viaže identifikátor funkcie, enkoder vstupu, dekódovač výstupu a dekódovač chýb.
- Súčasne synchronne generuje kompletné súbory deklarácií .d.ts, pričom používa pomenované tuply TypeScriptu na zachovanie všetkých názvov polí, konštantných typov indexov polí a definícií variantov enumov.
- Extrahuje dokumentačné komentáre zo zdrojového kódu Rustu a automaticky ich prenáša do funkcií, parametrov, štruktúr, polí a variantov enumov vo vygenerovaných súboroch .js a .d.ts.

## Ergonómia frontendu

### Konfigurácia runtimeu

Frontendový runtime ./_.js exportuje State, StatusError a nasledujúce hooky na konfiguráciu prostredia:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Nastavte základnú adresu API alebo prefix trasy
setBase('/api')

// Voliteľne: upravte limit dávky (predvolene: až 64 položiek a 256 KiB na dávku).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Zaregistrujte asynchrónnu logiku vyskakovacieho okna CAPTCHA; každý spúšťač ju vyvolá samostatne bez spájania
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Zaregistrujte globálny hook pre kódy stavu; návratová hodnota umožňuje odhlásenie.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Obchodné volania a automatické dávkovanie

Vygenerované frontendové funkcie sa správajú identicky ako bežné asynchrónne funkcie; runtime udržiava čakaciu frontu pre každú trasu a umožňuje odovzdávanie signálu a hlavičiek prostredníctvom voliteľného koncového parametra:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Volania do rovnakej trasy v rámci rovnakého event loopu sa automaticky spoja do jediného príkazu PUT pomocou mikroúloh
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Polia možno pristupovať deštrukturalizáciou alebo pomocou konštánt indexov štruktúr, bez dodatočných obalových objektov
const [uid, name] = user
console.log(uid, name, user[User.name])

// Silne typizované obchodné chyby sa automaticky dekódujú a následne vyvolajú
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Nesprávne heslo')
  }
}

// Server-side streaming push vracajú AsyncIterable a podporujú aktívne zrušenie prostredníctvom AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Pravidlá dávkovania a priameho odosielania:

- Unitárne volania na tej istej trase sa zaradia do fronty a pri prvom prvku sa naplánuje mikroúloha na hromadné vyprázdnenie fronty; keď počet prvkov vo fronty alebo počet zakódovaných bajtov dosiahne limit, dávka sa okamžite odosla.
- Volania na opätovné vyskúšanie s hlavičkou captcha c, nadmerne veľké záťaže presahujúce prahovú hodnotu bajtov pre jednu dávku a serverové streamovacie volania automaticky obchádzajú dávkové frontové pole a vydávajú nezávislé požiadavky PUT, čím sa zabráni tomu, aby zrušenie streamovacej požiadavky na strane frontendu neúmyselne predčasne ukončilo krátke volania v rovnakej dávke.

## Dynamická vyrovnávacia pamäť certifikátov

Pre scenáre TLS a QUIC s viacerými doménami poskytuje rozhranie na načítavanie certifikátov a bezblokovaciu vyrovnávaciu pamäť na jednom jadre:

- Oddelená adaptácia úložiska: hio_cert_trait::CertLoader nevyžaduje väzbu Send, takže podkladová vrstva môže priamo držať lokálny pre vlákna bazén pripojení; load prijíma voliteľné SNI (pri neprítomnosti SNI vracia CertScope::Default) a podporuje rozsahy Exact a Wildcard.
- Súbežné slučovanie a odstraňovanie: hio_cert::CertStore sa zdieľa prostredníctvom Rc na každé jadro; súbežné načítavania z chladného stavu pre rovnakú doménu sa slučujú do jediného získavania z nadradenej vrstvy s riadením časového limitu; podporuje politiky odstraňovania S3-FIFO a LRU, negatívne ukladanie do vyrovnávacej pamäte pre prázdne výsledky a chyby a periodické čistenie na pozadí.
- Odstránenie bezpečné z hľadiska expirácie: pri zistení expirovaného certifikátu sa do CertLoader::remove odovzdá ExpiredCert obsahujúci odtlačok SHA-256 listového certifikátu, čím sa zabráni náhodnému odstráneniu newly vydaného certifikátu počas súbežnej obnovy.
- Opätovné použitie medzi protokolmi: rovnaký CertStore generuje a ukladá do vyrovnávacej pamäte konfigurácie servera pre TCP a QUIC prostredníctvom resolve_tcp a resolve_quic podľa nakonfigurovaných zoznamov ALPN a implementuje rozhranie SniResolve na priamu integráciu s procesom TLS handshake.

## Plynulé ukončenie a reštarty bez prerušenia

### Signály ukončenia a odčerpávanie pripojení

Server monitoruje signály prerušenia a ukončenia prostredníctvom hio_signal::ShutdownFlag (Server::with_shutdown_flag alebo rozhranie Server::with_ctrl_c):

- Pri prijatí signálu okamžite prestane prijímať nové pripojenia, prebudí a uzavrie nečinné dlhodobé pripojenia; súčasne odošle rámce GOAWAY aktívnym pripojeniam HTTP/2 a HTTP/3, aby klientov upozornil na migráciu.
- Počkať, kým sa rozbiehajúce požiadavky a aktívne streamy prirodzene dokončia počas časového okna drain_timeout, potom plynulo uvoľniť zostávajúce pripojenia a po uplynutí časového limitu ukončiť proces.

### Horúci reštart v Linuxe a integrácia so systemd

V architektúre Linuxu s nezávislými eventovými slučkami pre každé jadro spolupracujú hio_restart a hio_quic_dcid na dosiahnutí horúceho reštartu bez straty jediného paketu:

- Rozdeľovanie prevádzky na úrovni jadra a migrácia TCP: každé pracovné jadro počúva na porte prostredníctvom SO_REUSEPORT; v systéme Linux KernelRouter vytvorí zdieľanú mapu a pripojí BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Keď je nová inštancia pripravená, generácia active_gen sa prepne tak, aby nové spojenia smerovala do nového procesu, zatiaľ čo net.ipv4.tcp_migrate_req migruje spojenia v štádiu rukoväťovania, ktoré ešte neboli prijaté volaním accept.
- Routovanie QUIC na základe DCID: server QUIC zakóduje do identifikátora cieľového spojenia DcidRoute magickú verziu, číslo generácie a ID pracovného jadra. Počas obdobia prechodu eBPF program smeruje pakety rukoväťovania s dlhou hlavičkou do novej generácie a pakety údajov s krátkou hlavičkou obsahujúce starú generáciu späť do príslušného jadra starého procesu, ktoré spolupracuje tým, že vydá HTTP/3 GOAWAY a usmerní tým migráciu klienta.
- Koordinačný tok systemd: servisná jednotka používa režim Type=notify; SdNotify hlási do systemd stavy Ready, Reloading a Stopping a odovzdá popisovač súboru BPF mapy prostredníctvom Unixovej doménovej zásuvky pred tým, než upozorní starú inštanciu, aby dokončila odčerpanie.
- Náhradný postup pre vývojový počítač a obmedzené prostredie: v systéme macOS alebo v prostrediach bez oprávnení CAP_BPF / CAP_NET_ADMIN systém automaticky prejde na odovzdanie počúvacieho popisovača súboru prostredníctvom Unixovej doménovej zásuvky SCM_RIGHTS (handoff_listener) a dokončí odčerpanie spojení v spolupráci s GOAWAY.

## Budovanie tohto pracovného priestoru

Krabice závisia od runtime prostredníctvom požiadavky `path` vedľa registricovej `version`, preto musí byť kópia [hio](https://atomgit.com/net3/hio) umiestnená vedľa tohto úložiska. `cargo publish` odstráni cestu a ponechá požiadavku na verziu, takže miestna štruktúra sôborov nezmení výsledné vydanie.
