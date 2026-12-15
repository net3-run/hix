# hio_api

Jednotný framework pro HTTP (HTTP/1.1, HTTP/2, HTTP/3), dynamickou mezipaměť certifikátů a streamované dávkové zpracování, postavený na asynchronním runtime hio s daty vázanými na vlákno a sloupcovém binárním kodeku [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Všechny požadavky RPC jednotně používají metodu PUT; vstupy, výstupy i obchodní chyby se kódují pomocí icode. Jeden požadavek podporuje multiplexovaná souběžná volání i streamované odesílání ze strany serveru. Přirůstkový výčet a modul pro volání na straně prohlížeče se automaticky generují čistě na základě konvence, bez maker, skenováním.

## Cíle návrhu

- Jednotný vícepatnostní server: HTTP/1.1 je k dispozici ve výchozím nastavení, zatímco TLS, HTTP/2 (s kompletně interní implementací QUIC) a HTTP/3 lze aktivovat podle potřeby pomocí funkcí, přičemž všechny vystavují konzistentní abstrakci směrování a streamovaných odpovědí.
- Bezzámková architektura vázaná na vlákno: Navazuje na model hio s výhradnými eventovými smyčkami pro každé jádro; kritické cesty neuvádějí žádné zámky mezi jádry, atomické operace ani balíkování přes dynamickou dispečerovou tabulku, a řetězec middleware se monomorfizuje již v době kompilace.
- Skupinové dávkové zpracování a multiplexované streamování: Umožňuje připojovat nezávislé middleware k jednotlivým trasám. Souběžná volání stejné trasy se sbalí do jediného požadavku PUT; server je provede paralelně a odešle zpět v pořadí dokončení prostřednictvím explicitního streamování s oddělením rámci. Současně podporuje i průběžné odesílání ze strany serveru pro jedno volání.
- Mechanismus bariéry zápisu hlavy: Generátor kódu během kompilace skenuje signatury rozhraní a vyhledává SetCookie nebo SetHeader, čímž vytváří RpcHandler::writes_head. Server odkládá odeslání záhlaví odpovědi až do dokončení všech volání zapisujících hlavu, poté záhlaví sloučí a obnoví streamovaný výstup.
- Bezzámková dynamická mezipaměť certifikátů pro jedno jádro: Certifikáty se načítají podle potřeby na základě SNI a souběžné požadavky se slučují; podporuje sdílení zástupných znaků i zpětná volání při vypršení platnosti. Stejná instance mezipaměti generuje konfigurace serveru pro TCP a QUIC podle ALPN.
- Generování kódu čistě podle konvence, bez maker: Pomocí analýzy syntaxe Rustu skenuje adresář s konvencemi a veřejné asynchronní funkce, postupně udržuje výčet funkcí s nikdy neopakujícími se ID a dispečer a podle potřeby generuje stromově optimalizovatelné moduly JS i úplná prohlášení typů v souladu s [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Bezproblémové automatické dávkování a opakování CAPTCHA: Provozní prostředí prohlížeče automaticky seskupuje mikroúlohy podle tras; volání se streamováním na straně serveru jsou odesílána nezávisle a podporují zrušení. Když je spuštěn stavový kód CAPTCHA, vyskakovací okna se neslučují – každé volání se opakuje samostatně a přihlašovací údaje jsou vráceny prostřednictvím hlaviček požadavku.
- Restart bez přerušení a plynulé vypnutí: integruje signál ShutdownFlag pro dokončování probíhajících operací a zajišťuje restart za provozu bez ztráty paketů v systému Linux ve spolupráci se systemd, včetně migrace TCP a směrování QUIC na úrovni jádra založeného na kódování DCID.

## Rozložení modulů

Tento pracovní prostor obsahuje pouze nadřazený soubor RPC:

- core (hio_api_core): Jádrem pro streamové dávkové zpracování založené na icode, které definuje explicitní orámování odpovědí, kódy stavu State, kontext požadavku Ctx a přístup k vlastnostem, mezipaměť extraktorů pro každou dávku, bariéru RpcHandler::writes_head pro zápis počáteční hlavičky a StreamTx.
- cookie (hio_api_cookie): Middleware pro zařízeníové soubory Cookie a extraktor DeviceId; jednotlivý soubor i Cookie nese identifikátor pevné délky a datum vydání.
- captcha (hio_api_captcha): Extraktor přihlašovacích údajů pro opakování Captcha, dekóduje nevyplněný base64url v hlavičce c.
- gen (hio_api_gen / hio-api-gen): nástroj CLI pro skenování syntaxe Rustu a generování kódu, který analyzuje argumenty pomocí clap_args a vytváří postupně stabilní výčet Func, serverový dispatcher, moduly kodeků pro front-end a deklarace typů.
- js: runtime na straně prohlížeče _.js, poskytující frontu dávek s automatickým slučováním mikroúloh, analýzu streamovaných rámců, nezávislé opakování captcha a hooky pro stavové kódy.

## Ergonomie backendu

### Definice rozhraní založená výhradně na konvencích, bez makr

V souladu s konvencemi adresářů [hpc](https://github.com/i18n-site/hpc) se skenují veřejné podmoduly v kořenovém adresáři, které odpovídají skupinám tras; veřejné async funkce v podmodulu jsou přímo vystaveny jako rozhraní, aniž by vyžadovaly anotace procedurálních makel ve firemních funkcích.

Mapování adresářů například vypadá takto:

- pub mod pub_api v api/mod.rs je vystaven jako modúl směrování gen::pub_api
- pub async fn signin v api/auth.rs je vystaven jako rozhraní v rámci této skupiny.

Parametry jsou během analýzy syntaxe automaticky klasifikovány podle typu:

- Rámcové primitivy a handle, včetně &Ctx, SetCookie, SetHeader a StreamTx, nejsou zahrnuty do seznamu parametrů front-endu.
- Extraktory jsou jednotně deklarovány pomocí Ext, např. Ext(user): Ext<AuthUser>; obchodní typy používají úplné cesty, např. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, a jsou automaticky extrahovány kontextem na straně serveru.
- Všechny zbývající parametry jsou mapovány na argumenty volání front-endu v pořadí deklarace, přičemž celá užitečná data jsou přenesena jako icode.

Příklad obchodní funkce:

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

// Jednotné volání: druhý generický parametr vynechte, pokud není potřeba vlastní typ chyby.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Vlastní extraktory a silně typizované obchodní chyby.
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

// Rozhraní pro zápis hlaviček: v generovaném writes_head je označeno jako true, pokud podpis obsahuje SetCookie nebo SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Vrací stavový kód CAPTCHA s volitelnou užitečnou datovou částí výzvy.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Obchodní chyby jsou automaticky převáděny na silně typizované chybové snímky pomocí ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Strouhání na straně serveru: průběžně odesílejte záznamy prostřednictvím StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Když se klient odpojí, odeslání vrátí chybu; okamžitě ukončete a uvolněte úlohu v upstreamu.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extraktory a mezikrokové vyrovnávací paměti

Souběžná volání ve stejné dávce sdílejí kontext požadavku Ctx. Jakmile vlastní extraktor implementuje Extract, je v rámci této dávky uložen do vyrovnávací paměti podle TypeId v místním kontextu vlákna, což brání tomu, aby více souběžných podvolání zbytečně opakovaně načítalo přihlašovací stav nebo databázi.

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
      // Bezprostředně ukončete aktuální podvolání pomocí stavového kódu frameworku.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Bariéra pro zápis hlaviček a souběžné provádění

Hlavičky odpovědi HTTP musí být odeslány před prvním blokem těla; jinak server již nemůže odeslat Set-Cookie.

Generátor kódu vytváří RpcHandler::writes_head(&self, func_id: u32) -> bool na základě podpisů obchodních funkcí; server přepíná režim výstupu podle toho, zda dávka obsahuje volání write-head:

- U běžné dávky bez rozhraní write-head vnější middleware okamžitě odesílá hlavičky odpovědi HTTP po jejich zapsání; podvolání se provádějí souběžně a rámce vrací zpět v pořadí dokončení.
- Obsahuje-li dávka rozhraní write-head, všechna podvolání se stále spouštějí souběžně, ale odeslání hlaviček odpovědi HTTP se odkládá až do dokončení všech volání write-head; rámce z dříve dokončených běžných volání se ukládají do paměťového bufferu. Jakmile poslední volání write-head skončí nebo předčasně vyjde, hlavičky odpovědi se sloučí a okamžitě odešlou, buffer se vyprázdní a přímý streamovaný výstup se obnoví.

### Směrování, middleware a spuštění

Směrování využívá generickou sestavu založenou na řetězci, podporuje souběžné používání běžných tras HTTP i seskupených tras pro dávkové zpracování; všechny trasy a middleware jsou monomorfizovány v době kompilace bez příměsi dynamického dispatchu. Vrstvy se obalují zevnitř ven podle pořadí registrace; později registrované vrstvy se nacházejí na vnější straně a přijímají požadavky jako první.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Veřejná skupina: namontujte middleware pro Cookie s identifikátorem zařízení
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Skupina ověření: volitelně přidejte nezávislý middleware před sloučením s hlavní trasou
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Běžná trasa HTTP.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Sdílený vnější middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Soubory cookie zařízení napříč původem vyžadují explicitní povolení přihlašovacích údajů
        .with_credential(true)
        // Záhlaví pro opakování ověření captcha vyžaduje explicitní povolení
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

Podkladový server hio_srv::Server poskytuje ovladači explicitní vstupní body Server::on(core, addr) a Server::with_listener(listener); je-li povolena funkce h3, umožňují s with_alt_svc a serve_h3(app, h3_cfg) současně obsluhovat HTTP/1.1, HTTP/2 a HTTP/3 na stejném portu, přičemž sdílejí stejnou směrovací logiku, meziprogramové prvky i příznak ukončení.

### Meziprogramové prvky a nástroje pro zpracování požadavků

Z [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) a [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) byly vytvořeny meziprogramové prvky a extraktory s vazbou na vlákno. Soubory cookie zařízení poskytuje `hio_api_cookie`, obecně účelové meziprogramové prvky pro HTTP `hio_srv_mw` a přihlašovací údaje pro captcha `hio_api_captcha`:

- CookieI: používá jediný soubor cookie i, jehož hodnotou je šestnáctibytový identifikátor zařízení doplněný o pevně dané čtyřznakové datum vydání; pokud soubor cookie chybí nebo má nesprávný tvar, vygenerují se náhodné bajty a odešlou se v kódování base64url s atributy HttpOnly, Secure, Path=/, Partitioned a maximální dobou platnosti čtyř set dnů.
- Automatické obnovení: překročí-li datum vydání výchozí interval obnovení přibližně 12 dnů nebo je-li uvedeno v budoucnosti, vydá se tentýž soubor cookie i s aktualizovaným datem vydání; pro požadavky v rámci intervalu se žádné záhlaví odpovědi nezapisuje. Okrajové proxy používají prvních 22 znaků jako stabilní klíč pro směrování.
- Pravidla domény: výchozí nastavení je CookieDomain::AUTO_TLD, které z hodnoty Host v požadavku extrahuje koncovou značku veřejné domény (lze upravit pomocí with_tld_level); podporovány jsou rovněž CookieDomain::fixed pro zadanou pevnou doménu a CookieDomain::HOST_ONLY pro omezení na aktuální hodnotu Host.
- RealIp: proxy záhlaví nejsou ve výchozím nastavení důvěryhodná; po volání .trusted() se skutečná adresa klienta určí v prioritním pořadí CF-Connecting-IP, X-Real-IP, X-Forwarded-For, přičemž pokud žádné záhlaví neodpovídá nebo není důvěra povolena, použije se adresa uzlového připojení.
- CaptchaToken: přečte přihlašovací údaj captcha v kódování base64url ze záhlaví pro opakování c a vloží jej do kontextu pro ověření API.
- Cors: podporuje CorsOrigin::Any, CorsOrigin::Echo a CorsOrigin::Fixed; automaticky zachycuje předletové požadavky OPTIONS a vrací 204; ve výchozím nastavení je povolena pouze hlavička content-type a hlavička captcha je přidána prostřednictvím allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: ověřuje limit délky bajtů těla požadavku ve fázi middleware a po překročení vrací 413 Payload Too Large.
- TraceLog: je-li povolen příslušný cíl protokolu Info, zaznamenává metodu, cestu, kód stavu, adresu peeru a dobu trvání každého požadavku v mikrosekundách.

## Protokol Wire a kódy stavu

### Rámcování požadavků a odpovědí

Metoda požadavku je pevně stanovena na PUT; tělo tvoří jediný icode-kódovaný CallLi:

- id_li: seznam čísel sekvencí volání; čísla sekvencí jsou jedinečná v rámci stejné dávky.
- func_li: Seznam číselných hodnot výčtu funkcí
- arg_li: Seznam icode-kódovaných bajtových dat odpovídajících argumentů

Odpověď vrací HTTP 200 a používá explicitní rámcování založené na délce v rámci HTTP/1.1 Transfer-Encoding: chunked nebo datového toku HTTP/2 a HTTP/3; zpracování je nezávislé na hranicích segmentace transportní vrstvy:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

V rámci stejné dávky jsou různé call_id zapisovány zpět ve skutečném pořadí dokončení; koncový bod se streamováním na straně serveru vysílá několik po sobě jdoucích rámů StreamItem pro stejné call_id, následovaných rámem StreamEnd nebo chybovým rámem. Je-li call_id 0, označuje to chybu rámcování na úrovni dávky, například selhání dekódování, překročení počtu nebo překročení limitu velikosti.

### Definice kódů stavu

Podkladová reprezentace používá pro stav jednotlivých volání u8; rámec rezervuje následující sémantiku:

- Ok: Unární volání bylo úspěšné; obsahem jsou icode bajty návratové hodnoty
- StreamItem: Jedna položka streamovaných dat; obsahem jsou icode bajty typu položky
- StreamEnd: Streamování bylo normálně dokončeno; obsah je prázdný
- Err: Vrácena chyba obchodní vrstvy; obsahem jsou icode bajty typu chyby koncového bodu
- Captcha: Je vyžadováno ověření člověka; obsahem jsou volitelná data výzvy captcha
- NeedSignin: Uživatel není přihlášen nebo relace vypršela
- NoPermission: Nedostatečná oprávnění
- RateLimit: Spuštěn limit rychlosti
- MissFunc: Číselná hodnota funkce nebyla nalezena nebo byla vyřazena z provozu
- ArgsInvalid: selhání dekódování těla požadavku, vstupních argumentů nebo hlavičky požadavku captcha.
- BatchLimit: Počet volání nebo velikost obsahu na dávku překročily limit
- Internal: Neočekávaná interní chyba serveru
- MiddlewareErr: Middleware požadavek odmítla nebo se její provedení nezdařilo

### Mechanismus opětovného pokusu o Captchu

Když více souběžných podvolání současně spustí Captchu, frontend výzvy Captchy neslučuje; namísto toho pro každé call_id nezávisle zavolá uživatelem registrovanou asynchronní funkci Captchy a poté znovu odešle jediný požadavek PUT, který nese pověření v kódu base64url v hlavičce HTTP požadavku `c` přímo na server.

## Generování kódu a inkrementální vývoj

### Skenování a argumenty příkazového řádku

Nástroj příkazového řádku analyzuje argumenty pomocí clap_args a skenuje veřejné moduly a funkce v zadaném adresáři se zdrojovým kódem:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Pozicionální argument: cesta k adresáři se zdrojovým kódem Rust API (obsahujícímu mod.rs nebo lib.rs).
- --rs: Výstupní adresář pro generované Rustové enumy, vazby tras a dispatcher
- --js: Výstupní adresář pro generované frontendové kodeky, funkce koncových bodů a deklarace typů
- --runtime: Importní cesta k frontendovému runtime v generovaném kódu; výchozí hodnota je ./_.js
- --icode-pkg: název importního balíčku pro základní runtime icode v generovaném kódu; výchozí hodnota je @i18n.site/icode.
- --bigint-type: mapuje zadaný alias typu na kodek BigInt (u64n nebo i64n); podporuje hodnoty oddělené čárkami nebo opakované příznaky.

### Inkrementálně stabilní enumy a generování argumentových struktur

Při každém skenování se nejprve přečtou již existující generované soubory a čísla se zarovnají podle úplného názvu funkce; nové funkce získají další po sobě jdoucí číslo, odstraněné funkce si ponechají své číslo jako komentářovou záložku, která se nikdy znovu nepoužije, a obnovená funkce se stejným názvem nadále používá své původní číslo, což zajišťuje kompatibilitu protokolu mezi verzemi během šedých vydání a rychlých restartů:

```rust
// NEUPRAVOVAT, GENEROVÁNO NÁSTROJEM hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Pro argumenty obchodních funkcí (s výjimkou parametrů frameworku) se automaticky aplikují následující pravidla:

- Nula obchodních argumentů: odešlete přímo prázdné tělo; žádná struktura se negeneruje.
- Jediný obchodní argument, který je již vlastní strukturou: tuto strukturu použijte přímo.
- Jednoduché skalární, kontejnerové nebo enumové vstupní parametry, stejně jako funkce s více parametry, automaticky vytvoří skrytou vstupní strukturu v generovaném souboru, která nese koncové anotace metadat icode, což usnadňuje pozdější přidávání volitelných parametrů na konec bez narušení kompatibility se starými klienty.
- Pokud obchodní funkce přijímá argumenty jako &str nebo &[u8], vygenerovaná struktura argumentů automaticky nese parametry životnosti a provádí půjčování z požadavkového bufferu pomocí dekódování bez kopírování; koncové po sobě jdoucí parametry typu Option jsou automaticky opatřeny značkami výchozích hodnot icode.

### Sledování a ověřování dosažitelnosti typů

Skener začíná u kořenových typů rozhraní exponovaných jednotlivými trasami a postupuje dolů přes argumenty, návratové hodnoty, položky StreamTx a obchodní chyby, aby sledoval vlastní struktury, výčty a aliasy typů odkazované napříč moduly a celým pracovním prostorem:

- Generovány jsou pouze typy, které jsou skutečně dosažitelné z rozhraní; interní soukromé datové struktury nejsou zpřístupněny frontendu.
- Generické struktury jsou pro argumenty jednotlivých typů rozhraní monomorfizovány; aliasy typů jsou transparentně rozřešeny.
- Atributy přeskočení a konstantní výchozí hodnoty na úrovni polí jsou synchronizovány; pokud výchozí hodnota obsahuje složitý výraz, který nelze vyhodnotit ve statické fázi, je během skenování nahlášena chyba.
- Pro celočíselné typy vyžadující plnou šedesátčtyřbitovou přesnost mapuje --bigint-type zadaný alias na kodek BigInt, aby se zabránilo ztrátě přesnosti způsobené dvojitou přesností čísel s pohyblivou řádovou čárkou v prohlížeči.
- Pokud dosažitelnému vlastnímu typu chybí odvozování icode Encode nebo Decode, fáze skenování nahlásí chybu s přesnou cestou k souboru.

### Struktura artefaktů JS a průchod komentářů

V návaznosti na styl statické kompilace [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) je generování frontendového kódu implementováno čistě v Rustu, bez závislosti na hostitelském prostředí Node nebo Bun:

- Struktury a n-tice si zachovávají kompaktní reprezentaci v podobě pozičních polí; v době kompilace jsou opakovaně používané nativní kombinátory extrahovány do sdílených souborů _e.js a _d.js; typy se stejnou signaturou na úrovni datového toku jsou automaticky znovu exportovány pro opětovné použití, což balíčku umožňuje provádět tree-shaking podle potřeby.
- Pro každou strukturu je synchronně vygenerován objekt konstant indexů polí, který podporuje jak destrukci pomocí polí, tak přístup k polím podle názvu prostřednictvím indexových konstant, bez jakékoli zátěže spojené s obalením do objektu.
- Výčty bez payloadu generují pojmenované objekty celočíselných konstant; výčty s payloadem generují diskriminované unie n-tic; výčty a struktury obchodních chyb jsou automaticky svázány s dekódovačem chyb odpovídajícího volání.
- Každý soubor rozhraní importuje základní prvky pro vyvolání z ./_.js a automaticky svazuje ID funkce, enkodér vstupu, dekodér výstupu a dekodér chyb.
- Současně synchronně generuje kompletní deklarativní soubory .d.ts, pomocí pojmenovaných tuple typů v TypeScriptu zachovává všechny názvy polí, konstantní typy indexů polí i definice variant výčtových typů.
- Extrahuje dokumentační komentáře ze zdrojového kódu v Rustu a automaticky je předává funkcím, parametrům, strukturám, polím a variantám výčtových typů ve vygenerovaných souborech .js a .d.ts.

## Ergonomie frontendu

### Konfigurace runtime

Frontendový runtime ./_.js exportuje State, StatusError a následující hooky pro konfiguraci prostředí:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Nastavte základní adresu API nebo prefix trasy
setBase('/api')

// Volitelně: upravte limit dávky (výchozí: až 64 položek a 256 KiB na dávku).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Zaregistrujte asynchronní logiku vyskakovacího okna CAPTCHA; každý spouštěč ji vyvolá samostatně bez slučování
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Zaregistrujte globální hook pro stavy; návratovou hodnotu lze použít k odhlášení.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Obchodní volání a automatické dávkování

Vygenerované frontendové funkce se chovají stejně jako běžné asynchronní funkce; runtime udržuje frontu čekajících požadavků pro každou trasu a umožňuje předávat signál i hlavičky prostřednictvím volitelného závěrečného parametru:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Volání do stejné trasy v rámci stejné smyčky událostí se automaticky sloučí do jediného požadavku PUT pomocí mikroúloh
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// K polím lze přistupovat pomocí destrukce nebo konstantních indexů struktury, bez dalších obalových objektů
const [uid, name] = user
console.log(uid, name, user[User.name])

// Silně typizované obchodní chyby se automaticky dekódují a následně vyvolají
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Nesprávné heslo')
  }
}

// Streamování ze strany serveru vrací AsyncIterable a podporuje aktivní zrušení přes AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Pravidla dávkování a přímého odesílání:

- Unární volání do stejné trasy se řadí do fronty a u první položky se naplánuje mikroúloha pro hromadné vyprazdění fronty; když počet položek ve frontě nebo počet zakódovaných bajtů dosáhne limitu, dávka se odešle okamžitě.
- Opětní volání s hlavičkou captcha c, nadměrné payloady překračující byteový práh jedné dávky a serverová streamovací volání automaticky obcházejí frontu dávek a vydávají nezávislé PUT požadavky, čímž se zabrání tomu, aby zrušení streamovacího požadavku ze strany frontendu nechtěně přerušilo krátká volání ve stejné dávce.

## Dynamická mezipaměť certifikátů

Pro scénáře s více doménami v TLS a QUIC poskytuje smluvu o načítání certifikátů a bezuzamkovou mezipaměť na jedno jádro:

- Oddělená adaptace úložiště: hio_cert_trait::CertLoader nevyžaduje vazbu Send, takže podkladová vrstva může přímo držet vláknomístní pool spojení; load přijímá volitelné SNI (při absenci SNI vrací CertScope::Default) a podporuje rozsahy Exact a Wildcard.
- Souběžné slučování a vyhazování: hio_cert::CertStore je sdílen pomocí Rc na každé jádro; souběžná studená načtení pro stejnou doménu jsou sloučena do jednoho nadřazeného stažení s ovládáním časového limitu; podporuje politiky vyhazování S3-FIFO a LRU, zápornou mezipaměť pro prázdné výsledky a chyby a periodické čištění na pozadí.
- Odstranění bezpečné vůči vypršení platnosti: při zjištění certifikátu s vypršenou platností je do CertLoader::remove předán objekt ExpiredCert obsahující otisk SHA-256 listového certifikátu, což brání náhodnému odstranění nově vydaného certifikátu při souběžném obnovení.
- Opakované použití napříč protokoly: stejný CertStore generuje a ukládá do mezipaměti konfigurace serveru TCP a QUIC prostřednictvím resolve_tcp a resolve_quic podle nakonfigurovaných seznamů ALPN a implementuje rozhraní SniResolve pro přímou integraci s handshakem TLS.

## Bezpečné vypnutí a restarty bez přerušení

### Signály vypnutí a odčerpávání spojení

Server monitoruje signály přerušení a ukončení prostřednictvím hio_signal::ShutdownFlag (Server::with_shutdown_flag nebo obálka Server::with_ctrl_c):

- Při přijetí signálu okamžitě přestane přijímat nová spojení, probudí a uzavře nečinná dlouhodobě udržovaná spojení; současně odešle rámce GOAWAY aktivním spojením HTTP/2 a HTTP/3, aby klienty informoval o migraci.
- Počká, až se běžící požadavky a aktivní streamy přirozeně dokončí během okna drain_timeout, poté bezpečně uvolní zbývající spojení a po uplynutí časového limitu ukončí proces.

### Teplý restart v Linuxu a integrace se systemd

Cílením na architekturu nezávislých eventových smyček na každé jádro v Linuxu, hio_restart a hio_quic_dcid spolupracují pro dosažení teplého restartu bez ztráty paketů:

- Rozdělování provozu na úrovni jádra a migrace TCP: každé pracovní jádro naslouchá na portu pomocí SO_REUSEPORT; na Linuxu KernelRouter vytvoří sdílenou mapu a připojí BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Jakmile je nová instance připravena, generace active_gen se přepne tak, aby nové spojení směřovala do nového procesu, zatímco net.ipv4.tcp_migrate_req migruje spojení v průběhu handshake, která ještě nebyla vyžadována pomocí accept.
- Směrování QUIC na základě DCID: server QUIC zakóduje do identifikátoru cílového spojení DcidRoute magickou verzi, číslo generace a ID pracovního jádra. Během přechodového období eBPF program směruje pakety handshake s dlouhou hlavičkou do nové generace a pakety dat s krátkou hlavičkou nesoucí starou generaci zpět do odpovídajícího jádra starého procesu, který spolupracuje odesláním HTTP/3 GOAWAY a usměrňuje tak migraci klienta.
- Koordinační tok systemd: servisní jednotka používá režim Type=notify; SdNotify hlásí stavy Ready, Reloading a Stopping do systemd a předává deskriptor souboru BPF mapy prostřednictvím Unixové doménové sokety, než upozorní starou instanci na dokončení vypuštění.
- Rezervní řešení pro vývojové stroje a omezená prostředí: na macOS nebo v prostředích bez oprávnění CAP_BPF / CAP_NET_ADMIN systém automaticky přejde na předání deskriptoru souboru naslouchání prostřednictvím Unixové doménové sokety SCM_RIGHTS (handoff_listener) a dokončí vypuštění spojení ve spojení s GOAWAY.

## Budování tohoto pracovního prostoru

Crates závisí na runtime přes požadavek `path` vedle registry `version`, takže checkout [hio](https://atomgit.com/net3/hio) musí být umístěn vedle tohoto repozitáře. `cargo publish` odstraní cestu a ponechá požadavek na verzi, takže lokální uspořádání nezmění vydání.
