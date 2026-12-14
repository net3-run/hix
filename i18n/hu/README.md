# hio_api

Az hio szál-specifikus aszinkron futtatókörnyezetén és az [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) oszloktárolású bináris kódolási-kódfejtési rendszerén alapuló egységes HTTP- (HTTP/1.1, HTTP/2, HTTP/3), dinamikus tanúsítványgyorsítótár- és folyamatos kötegelt feldolgozási keretrendszer.

Az RPC-kérések egységesen PUT-módot használnak; a bemenet, kimenet és az üzleti hibák egyaránt icode-kódolást alkalmaznak. Egyetlen kérés több párhuzamos meghívást és szerveroldali folyamatos adást támogat, továbbá pusztán konvenciókon alapuló, makrómentes szkenneléssel automatikusan generál inkrementális enumerációkat és böngészőoldali meghívómodulokat.

## Tervezési célok

- Egységes többprotokollás szerver: alapértelmezetten HTTP/1.1-et biztosít; funkciókon keresztül igény szerint aktiválható TLS, HTTP/2, valamint teljesen saját fejlesztésű QUIC és HTTP/3, egységes útvonali és folyamatos válaszabsztrakcióval külső felé.
- Szál-specifikus, zárolásmentes architektúra: az hio maganként dedikált eseményhurok-modelljét követi; a forró útvonalon magok közötti zárolások, atomi műveletek és dinamikus elosztási dobozolás nem jelenik meg, a középszoftver-lánc fordításkor szingletizálódik.
- Csoportos kötegelt feldolgozás és többfolyamos adás: az útvonalakhoz független középszoftverek csatolhatók; az ugyanahhoz az útvonalhoz érkező párhuzamos meghívások egyetlen PUT-kérésbe csomagolva küldhetők, a szerver pedig párhuzamosan hajtja végre őket, és a befejezés sorrendjében explicit keretbontással folyamatosan írja vissza a válaszokat. Egyetlen meghívás esetén is folyamatos szerveroldali adást támogat.
- Válaszfej-írás gátló mechanizmus: a kódgenerátor fordításkor szkenneli, hogy az interfész aláírása tartalmaz-e SetCookie vagy SetHeader elemet, és létrehozza a RpcHandler::writes_head függvényt. A szerver az összes fejírási hívás befejezéséig visszatartja a válaszfejek kiírását; miután minden adat készen áll, egységben küldi el a fejekeket, és folytatja a folyamatos kimenetet.
- Magankénti, zárolásmentes dinamikus tanúsítványgyorsítótár: SNI alapján igény szerint betölti és egyesíti a párhuzamos kérések tanúsítványait, támogatja a helyettesítő karakteres megosztást és a lejárati visszahívást; ugyanaz a gyorsítótár-példány az ALPN szerint külön TCP- és QUIC-szerverkonfigurációt állít ki.
- Pusztán konvenciókon alapuló, makrómentes kódgenerálás: Rust-szintaxis-alapú szkenneléssel olvassa be a konvencionális könyvtárakat és a nyilvános aszinkron függvényeket; inkrementálisan karbantartja a sorszámaik soha meg nem ismétlődő függvényenumerációit és elosztóikat, továbbá az [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) rendszeréhez igazodva igény szerinti fadarabolású JS-modulokat és teljes típusdeklarációkat állít elő.
- Megszakítás-érzékelés nélküli automatikus kötegelés és CAPTCHA-újrapróbálás: a böngésző futtatókörnyezete az útvonalak szerint mikrofolyamatokkal automatikusan kötegel; a szerveroldali folyamatos meghívások külön-külön küldhetők, és megszakíthatók. CAPTCHA-állapottá kód aktiválása esetén a felugró ablak nem kerül kötegelésbe: az egyes meghívások önállóan újrapróbálhatók, a hitelesítő adatokat a kérésfejek adják vissza.
- Zéró megszakítású újraindítás és elegáns leállítás: a ShutdownFlag jel integrálása üríti a várakozó műveleteket leálláskor; Linuxra systemd-vel együttműködő, csomagveszteségmentes forró újraindítási folyamatot biztosít, amely lefedi a TCP-migrációt és a DCID-kódoláson alapuló QUIC-magútvonalazást.

## Modulfelosztás

Az api könyvtár kizárólag a felső szintű RPC-eszközkészletet tartalmazza:

- core (hio_api_core): icode-alapú folyamatos kötegelt feldolgozás magja; definiálja az explicit válasz-keretbontást, a State állapotkódokat, a Ctx kérés-kontextust és az attribútum-leolvasást, az azonos köteghez tartozó kinyerők gyorsítótárát, a RpcHandler::writes_head válaszfej-írás gátlót, valamint a StreamTx-t.
- cookie (hio_api_cookie): eszközi Cookie-középszoftver és DeviceId-kinyerő; egyetlen i Cookie rögzített hosszúságú azonosítót és kibocsátási dátumot tartalmaz.
- captcha (hio_api_captcha): CAPTCHA-újrapróbálási hitelesítő-kinyerő; dekódolja a c fejben található, kitöltés nélküli base64url-adatot.
- gen (hio_api_gen / hio-api-gen): Rust-szintaxis-alapú szkennelő és kódgeneráló parancssori eszköz; a clap_args segítségével értelmezi a paramétereket, és inkrementálisan stabil Func-enumerációkat, szerveroldali elosztókat, front-end kódolási-kódfejtő modulokat, valamint típusdeklarációkat állít elő.
- js: böngészőoldali futtatókörnyezeti _.js; mikrofolyamat-alapú automatikus kötegelési sort, folyamatos keretbontás-dekódolást, önálló CAPTCHA-újrapróbálást és állapotkód-horgonyokat biztosít.

## Backend-ergonómia

### Pusztán konvenciókon alapuló, makrómentes interfészdefiníció

A [hpc](https://github.com/i18n-site/hpc) könyvtárkonvencióit követve a gyökérkönyvtár nyilvános almoduljainak szkennelése az útvonalcsoportoknak felel meg; az almodulok nyilvános aszinkron függvényei közvetlenül interfészként kerülnek bemutatásra, így az üzleti függvényeken nem szükséges folyamatmakrókat megjelölni.

A könyvtárak hozzárendelése például a következő:

- Az api/mod.rs fájl pub mod pub_api eleme gen::pub_api útvonalmodulként kerül bemutatásra
- Az api/auth.rs fájl pub async fn signin eleme az adott csoporton belüli interfészként kerül bemutatásra

A paramétereket típusuk alapján automatikusan megkülönböztetik a szintaktikus elemzés szakaszában:

- A keretrendszer alapvető elemei és kezelői, köztük a &Ctx, a SetCookie, a SetHeader és a StreamTx, nem kerülnek be a front-end paraméterlistájába.
- A kinyerők egységesen Ext-nyilvánítással deklarációval használhatók, például Ext(user): Ext<AuthUser>; az üzleti típusoknál a teljes elérési utat kell megadni, pl. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, amelyeket a szerveroldali kontextus automatikusan kinyer.
- Minden egyéb paramétert a deklarációs sorrendnek megfelelően front-end meghívóparaméterekhez rendelnek; az egész adatcsomag icode-kódolással kerül továbbításra.

Példa az üzleti függvények írására:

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

// Egyszemélyes meghívás: ha nincs szükség egyéni hibatípusra, a második generikus paraméter elhagyható
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Egyéni kinyerő és erősen típusos üzleti hiba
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

// Válaszfejet író interfész: ha az aláírás SetCookie vagy SetHeader elemet tartalmaz, a generált kód writes_head mezője true értéket kap
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // CAPTCHA-állapottá kód visszaadása opcionális challenge-adattartalommal
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Az üzleti hibák a ? operátor segítségével automatikusan erősen típusos hibakeretekké alakulnak
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Szerveroldali folyamatos adás: a StreamTx segítségével sorozatosan küldhetők az elemek
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Ha az ügyfél megszakítja a kapcsolatot, a send hibaüzenetet ad vissza; ekkor a függő feladat azonnal kilép és felszabadítja az erőforrásokat
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Kinyerők és azonos kötegbeli gyorsítótárazás

Az azonos köteg párhuzamos meghívásai megosztják a Ctx kérés-kontextust. Miután egy egyéni kinyerő megvalósítja az Extract traitet, az azonos kötegen belül TypeId-azonosító szerint szál-specifikus kontextusban gyorsítótárazódik, így a párhuzamos almeghívások nem ismételten kérdezik a bejelentkezési állapotot vagy az adatbázist.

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
      // A jelenlegi almeghívás közvetlen megszakítása a keretrendszer állapotkódjával
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Válaszfej-írás gátló és párhuzamos végrehajtás

Az HTTP-válaszfejet az első választest-keret elküldése előtt ki kell adni, különben a szerver többé nem tud Set-Cookie fejet továbbítani.

A kódgenerátor az üzleti függvény aláírása alapján létrehozza a RpcHandler::writes_head(&self, func_id: u32) -> bool függvényt; a szerver a kötegen belüli fejírási hívások jelenlétének megfelelően vált kimeneti módot:

- Ha egy hagyományos köteg nem tartalmaz fejírási interfészt, a külső középszoftver a fejekek megírása után azonnal kiadja az HTTP-válaszfejet; az almeghívások párhuzamosan futnak, és a befejezés sorrendjében írják vissza a kereteket.
- Amikor egy köteg fejléckírási interfészeket tartalmaz, az összes alhívás továbbra is párhuzamosan, egyidejűleg indul; mindaddig, amíg az összes fejléckírási interfész be nem fejeződik, az HTTP-válaszfejek kiírása felfüggesztve marad. A korábban befejeződött hagyományos hívásframeket ideiglenesen memóriapufferben tárolja; az utolsó fejléckírási interfész befejeződésekor vagy előre történő kilépésekor a válaszfejeket egyesíti, azonnal elküldi, majd kiüríti a pufferet és visszaállítja a közvetlen folyamatos kiírást.

### Útvonalak, középszoftverek és indítás

Az útvonalak láncolt, generikus összeállítást használnak, és lehetővé teszik a hagyományos HTTP-útvonalak és a csoportos kötegelt útvonalak egyidejű meglétét; az összes útvonalat és középszoftvert fordítási időben monomorfizált formában állítanak össze, így nincs dinamikus elosztási költség. A rétegek a regisztráció sorrendjében belülről kifelé burkolódnak: a később regisztrált rétegek kívül helyezkednek el, és ők kapják meg először a kérést.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Nyilvános csoport: eszközazonosító-sütis középszoftver csatolása
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Hitelesítési csoport: szükség szerint független középszoftverek csatolhatók, majd beépíthetők a fő útvonalba
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Hagyományos HTTP-útvonal
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Nyilvános külső középszoftver
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Az eszközsüti cross-origin működéséhez expliciten engedélyezni kell a hitelesítőadatokat
        .with_credential(true)
        // A CAPTCHA-újrapróbálkozási fejet expliciten engedélyezni kell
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

A mélyebb szintű hio_srv::Server explicit meghajtóbelépési pontokat kínál: Server::on(core, addr) és Server::with_listener(listener); az h3 funkció engedélyezésekor a with_alt_svc és a serve_h3(app, h3_cfg) segítségével ugyanazon a porton egyszerre szolgáltatja az HTTP/1.1-et, HTTP/2-t és HTTP/3-at, megosztva ugyanazt az útvonalrendszert, középszoftvereket és leállítási jelzőt.

### Középszoftverek és kéréselemek

A [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) és a [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) alapján szálhelyi középszoftverek és kinyerők készültek. Az eszközsütit a `hio_api_cookie`, az általános HTTP-középszoftvereket a `hio_srv_mw`, a CAPTCHA-hitelesítőadatokat pedig a `hio_api_captcha` biztosítja:

- CookieI: egyetlen i sütit használ, amelynek értéke tizenhat bájtos eszközazonosító és rögzített hosszúságú, négy karakteres kibocsátási dátum; hiánya vagy érvénytelensége esetén véletlen bájtokat generál és base64url-kódolással továbbít. A süti attribútumai: HttpOnly, Secure, Path=//, Partitioned, a maximális érvényességi idő pedig négyszáz nap.
- Automatikus meghosszabbítás: ha a kibocsátási dátum meghaladja az alapértelmezett, körülbelül tizenkét napos meghosszabbítási időszakot, vagy a jövőbe esik, ugyanazt az i-t újra elküldi és frissíti a kibocsátási dátumot; a meghosszabbítási időszakon belüli kérések nem írnak válaszfejet. A peremhálózatú proxyk az első 22 karaktert használják stabil útvonalkulcsként.
- Dómapolitika: alapértelmezés szerint a CookieDomain::AUTO_TLD a kérés Host mezőjéből kinyeri a végén található fődomén-címkéket (a címkék száma with_tld_level segítségével módosítható). Támogatott a CookieDomain::fixed rögzített domén megadására és a CookieDomain::HOST_ONLY, amely csak az aktuális Host-ra érvényes.
- RealIp: alapértelmezés szerint nem bízik meg a proxykérés-fejekben; a .trusted() hívása után a kliens valódi címét CF-Connecting-IP, X-Real-IP, X-Forwarded-For prioritásrendben elemzi. Ha egyik sem található meg, vagy a megbízás nincs engedélyezve, a kapcsolati végpont címére lép vissza.
- CaptchaToken: beolvassa a c újrapróbálkozási kérésfej base64url-kódolt CAPTCHA-hitelesítőadatait, és beszúrja őket a kontextusba az interfész ellenőrzésére.
- Cors: támogatja a CorsOrigin::Any, CorsOrigin::Echo és CorsOrigin::Fixed értékeket; automatikusan elfogja az OPTIONS előzetes ellenőrzési kéréseket, és 204-es választ ad. Alapértelmezés szerint csak a content-type engedélyezett, a CAPTCHA-fejet az allow_header(hio_api_captcha::CAPTCHA_HEADER) segítségével adják hozzá.
- BodyLimit: a középszoftver szakaszában ellenőrzi a kérés testének bájthossz-korlátját; túllépés esetén 413 Payload Too Large választ ad.
- TraceLog: ha az ehhez tartozó Info-naplócélpont engedélyezve van, minden kérésnél feljegyzi a módszert, az útvonalat, a státuszkódot, a végpont címét és a mikromásodperces végrehajtási időt.

## Vonalas protokoll és státuszkódok

### Kérés- és válaszframe-oszthatás

A kérés módszere rögzítetten PUT, a kérés teste egyetlen icode-kódolt CallLi:

- id_li: a hívások sorszámainak listája; ugyanazon a kötegen belül a sorszámok nem ismétlődnek
- func_li: a függvények enumerációs azonosítóinak listája
- arg_li: a megfelelő bemeneti paraméterek icode-kódolt bájtlistája

A válasz HTTP 200-at ad vissza; HTTP/1.1 Transfer-Encoding: chunked esetén vagy HTTP/2, HTTP/3 DATA-folyamon belül explicit hosszúságú frame-eket használ, a párosítás független a szállítási réteg csomagolási határától:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Ugyanazon a kötegen belül a különböző call_id értékeket a tényleges befejezés sorrendjében írják vissza; a szerveroldali folyamatos interfész ugyanahhoz a call_id-hoz több egymást követő StreamItem frame-t küld, végül pedig StreamEnd vagy hibaframe-t. Ha a call_id értéke 0, azt jelzi, hogy a teljes köteg dekódolása sikertelen volt, illetve kötegszintű keretrendszeri hiba történt, például darabszám- vagy méretkorlát túllépése.

### Státuszkód-definíciók

A mélyebb szintű réteg u8-t használ egyetlen hívás státuszának jelölésére; a keretrendszer a következő jelentéseket foglalja le:

- Ok: az egységes hívás sikeres; a terhelés a visszatérési érték icode-bájtjai
- StreamItem: folyamatos adatfeltöltés egyetlen elemmel; a terhelés az elem típusának icode-bájtjai
- StreamEnd: a folyamatos adatfeltöltés normálisan lezárult; a terhelés üres
- Err: az üzleti réteg hibát adott vissza; a terhelés az interfész hibatípusának icode-bájtjai
- Captcha: emberi ellenőrzés szükséges; a terhelés opcionális CAPTCHA-hívásadatai
- NeedSignin: nincs bejelentkezve, vagy a bejelentkezési állapot érvényét vesztette
- NoPermission: nincs megfelelő jogosultság
- RateLimit: sebességkorlátozás érvénybe lépése
- MissFunc: a függvényazonosító nem létezik, vagy már nem érhető el
- ArgsInvalid: a kérés teste, a bemeneti paraméterek vagy a CAPTCHA-kérésfej dekódolása sikertelen
- BatchLimit: az egy kötegben végrehajtott hívások száma vagy a terhelés mérete meghaladta a korlátot
- Internal: váratlan belső hiba a szerveren
- MiddlewareErr: a középszoftver elutasította vagy sikertelenül hajtotta végre a műveletet

### CAPTCHA-újrapróbálkozási mechanizmus

Ha több egyidejű alhívás egyszerre vált ki Captcha-t, a frontend nem egyesíti a CAPTCHA-ablakokat, hanem minden call_id esetén külön elindítja a felhasználó által regisztrált aszinkron CAPTCHA-függvényt. A hitelesítőadatok megszerzése után egy külön PUT-kérést küld újra, és az HTTP-kérés c fejében base64url-kódolt hitelesítőadatokat továbbít közvetlenül a szerverhez.

## Kódgenerálás és inkrementális fejlődés

### Vizsgálat és parancssori paraméterek

A parancssori eszköz a clap_args segítségével értelmezi a paramétereket, és átvizsgálja a megadott forráskódkönyvtár nyilvános moduljait és függvényeit:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Pozíciós paraméter: a Rust API forráskódjának könyvtárútvonala (amely tartalmaz mod.rs vagy lib.rs fájlt)
- --rs: a generált Rust enumerációk, útvonal-kötések és diszpécserkódok kimeneti könyvtára
- --js: a generált frontend-kódolási/decódolási függvények, interfészfüggvények és típusdeklarációk kimeneti könyvtára
- --runtime: a generált kódban a frontend-futásidejű modul importálásának elérési útja, alapértelmezés szerint ./_.js
- --icode-pkg: a generált kódban importált icode-alapfutásidejű csomag neve, alapértelmezés szerint @i18n.site/icode
- --bigint-type: a megadott típusaliasokat BigInt-kódoláshoz/decódoláshoz rendeli (u64n vagy i64n); vesszővel elválasztott vagy ismétlődő beállítások is támogatottak

### Inkrementális, stabil enumerációk és bemeneti paraméterstruktúrák generálása

Minden szkennelés során először betöltjük a meglévő generált fájlokat, és a függvény teljes nevé alapján igazítjuk a korábbi azonosítókat; az új függvények azonosítói sorrendben kerülnek kiosztásra, a törölt függvények azonosítóit pedig megjegyzésként fenntartjuk, így azok soha nem kerülnek újrahasznosításra. Ha később azonos nevű függvény kerül visszaállításra, továbbra is az eredeti azonosítót használja, biztosítva a fokozatos bevezetés és a forró újraindítás során az előző és az új verziók protokollkompatibilitását:

```rust
// DON'T EDIT , GEN BY hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Az üzleti függvények keretrendszeri paramétereken kívüli bemeneti paramétereit az alábbi szabályok szerint kezeljük automatikusan:

- Ha nincs üzleti paraméter, közvetlenül üres terhelést küldünk, és nem generálunk külön struktúrát.
- Ha az egyetlen üzleti paraméter már egyedi struktúra, azt közvetlenül újrahasználjuk.
- Egyetlen skalár, konténer vagy enumerációs bemeneti paraméter, valamint többparaméteres függvény esetén a generált fájlban automatikusan létrehozunk egy rejtett bemeneti paraméterstruktúrát, amely magában hordozza az icode metaadat-lábjegyzetét, így később opcionális paraméterek adhatók hozzá a végéhez a régi kliensek kompatibilitásának megsértése nélkül.
- Ha az üzleti függvény &str vagy &[u8] formában fogad paramétert, a generált bemeneti paraméterstruktúra automatikusan életciklus-paramétert hordoz, és a kérés pufferéből nullakópiásan kölcsönzve dekódolja a bemenetet; a végén sorozatosan megjelenő Option-paraméterekhez automatikusan hozzáadódik az icode alapértelmezett értékjelölése.

### A típusok elérhetőségének nyomon követése és ellenőrzése

A szkennelő az egyes útvonalak által exponált interfész gyökértípusából kiindulva végigköveti a bemeneti paramétereken, visszatérési értékeken, StreamTx-bejegyzéseken és üzleti hibákon keresztül a modulokon és munkaterületeken át hivatkozott egyedi struktúrákat, enumerációkat és típusaliasokat:

- Csak az interfészek által ténylegesen elérhető típusok kerülnek generálásra; a belső, privát adatszerkezetek nem kerülnek exponálásra a frontend számára.
- A generikus struktúrákat az interfész tényleges argumentumai alapján szingularizáljuk és kiterítjük; a type-aliasok automatikusan áttetszően kerülnek feltérképezésre.
- A mezőkön szereplő skip és konstans default tulajdonságok szinkronizálva vannak; ha az alapértelmezett érték olyan összetett kifejezést tartalmaz, amely nem értékelhető ki statikusan, a szkennelés során hiba jelentkezik.
- A teljes hatvanegybites pontosságot igénylő egész típusok esetén a --bigint-type segítségével azonosított aliasok BigInt-kódoláshoz/decódoláshoz rendelhetők, elkerülve a böngészők kettős pontosságú lebegőpontos számainak pontosságvesztését.
- Ha egy elérhető egyedi típushoz hiányzik az icode Encode vagy Decode levezetése, a szkennelés során közvetlenül meghatározzuk a fájl elérési útját, és hibát jelentünk.

### A JS-kimenet struktúrája és a megjegyzések átadása

A [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) statikus fordítási stílusát követve a frontend-kód generálását tisztán Rust-ban valósítjuk meg, így nincs szükség gazda Node- vagy Bun-futásidejű függőségre:

- A struktúrák és tuple-k továbbra is tömör, pozícióalapú tömbökkel vannak kifejezve; a fordítás során az újrahasznált natív kombinatorokat közös _e.js és _d.js fájlokba vonjuk ki, az azonos aláírást használó típusokat pedig automatikusan újraexportáljuk, így a csomagolóeszköz igény szerint elvégezheti a faaprítást.
- A struktúrákhoz szinkronizáltan generálunk mezőindex-konstans objektumokat, amelyek mind a tömbdekonstrukciót, mind a mezők indexkonstansokon keresztüli, név szerinti elérését támogatják, objektumburkolás nélkül.
- A terhelés nélküli enumerációkhoz elnevezett egészkonstans-objektumok, a terheléssel rendelkező enumerációkhoz pedig diszkriminált tuple-egyesülések kerülnek generálásra; az üzleti hibaenumerációk és -struktúrák automatikusan hozzárendelődnek a megfelelő hívás hibadekódolójához.
- Minden interfészfájl a ./_.js modulból importálja az alapvető hívási primitíveket, és automatikusan hozzárendeli a függvényazonosítót, a bemeneti paraméterek kódolóját, a kimeneti paraméterek dekódolóját és a hibadekódolót.
- Teljes .d.ts-deklarációs fájlokat is generálunk, amelyek a TypeScript elnevezett tuple-jeit használva megőrzik az összes mezőnevet, a mezőindex-konstansok típusait és az enumerációvariánsok definícióit.
- A Rust-forráskódban található dokumentációs megjegyzéseket automatikusan átadjuk a generált .js és .d.ts fájlok függvényeinek, paramétereinek, struktúráinak, mezőinek és enumerációvariánsainak.

## Frontend-ergonómia

### Futásidejű konfiguráció

A frontend-futásidejű ./_.js modul exportálja a State-t, a StatusError-t, valamint az alábbi környezetkonfigurációs horogfüggvényeket:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Az interfész alapcímének vagy az útvonal-előtag beállítása
setBase('/api')

// Opcionális: a kötegelési felső határ módosítása (alapértelmezés szerint egy köteg legfeljebb 64 bejegyzést és 256 KiB-t tartalmazhat)
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Aszinkron hitelesítő kód pop-up logikájának regisztrálása; minden aktiválás külön hívást vált ki, és nem kerül összevonásra
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Globális állapotkód-hurok regisztrálása; a visszatérési érték felhasználható az előfizetés megszüntetésére
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Üzleti hívások és automatikus kötegelés

A generált frontend-függvények ugyanúgy működnek, mint a hagyományos aszinkron függvények; a futásidejű rendszer az útvonalak szerint fenntartja a küldésre váró sorokat, és a függvény végén opcionális paraméterként signal és headers is átadhatók:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Ugyanazon eseménycikluson belül az azonos útvonalhoz küldött hívásokat mikrofeladatok segítségével automatikusan egyetlen PUT-kéréssé egyesítjük
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// A mezők dekonstrukcióval vagy struktúraindex-konstansokkal érhetők el, további objektumburkolás nélkül
const [uid, name] = user
console.log(uid, name, user[User.name])

// A szigorúan típusozott üzleti hibák automatikusan dekódolva kerülnek kivételként kidobásra
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Jelszóhiba')
  }
}

// A szerver oldali streamelési push AsyncIterable-t ad vissza, és támogatja az AbortSignal általi aktív megszakítást
const ac = new AbortController()
for await (const chunk of complete('Szia', { signal: ac.signal })) {
  processChunk(chunk)
}
```

A kötegelés és közvetlen küldés szabályai:

- Ugyanazon útvonal egyparaméteres hívásai bekerülnek a sorba, és az első bejegyzés érkezésekor mikrofeladat indításával egyszerre ürítjük ki őket; ha a sorba vett bejegyzések száma vagy a kódolt bájtszám eléri a felső határt, a küldés azonnal megtörténik.
- A hitelesítő kód fejlécet (c) tartalmazó újrapróbálkozási hívások, az egy köteg bájthatárát meghaladó nagy terhelések, valamint a szerver oldali streamelési hívások automatikusan megkerülik a kötegelési sort, és külön PUT-kérést indítanak, így elkerüljük, hogy a frontend által megszakított streamelési kérés véletlenül megszakítsa az azonos kötegben lévő rövid hívásokat.

## Dinamikus tanúsítványgyorsítótár

Többdoménes TLS- és QUIC-forgatókönyvekhez tanúsítványbetöltési szerződést és egymagos, zárolásmentes gyorsítótárat biztosítunk:

- Leválasztott adattároló-illesztés: a hio_cert_trait::CertLoader nem követeli meg a Send-korlátot, így az alsóbb réteg közvetlenül kezelhet szál-specifikus kapcsolati tárolókat; a load fogad egy opcionális SNI-t (SNI hiányában a CertScope::Default értéket adhatja vissza), és támogatja az Exact és Wildcard tartományokat.
- Párhuzamos összevonás és kiszorítás: a hio_cert::CertStore egymagos Rc-n keresztül osztozik; az azonos doménhez érkező, párhuzamos hideg betöltések egyetlen forráslekérdezéssé egyesülnek, és időtúllépés-vezérlés alatt állnak; támogatja az S3-FIFO és LRU kiszorítási stratégiákat, az üres eredmények és hibás válaszok negatív gyorsítótárazását, valamint a háttérben ütemezett tisztítást.
- Biztonságos eltávolítás lejáratkor: ha tanúsítvány-lejáratát észlelünk, a CertLoader::remove módszerhez olyan ExpiredCert objektumot adunk át, amely a levél tanúsítvány SHA-256 lenyomatát tartalmazza; ezzel elkerüljük, hogy párhuzamos újratiltás esetén véletlenül eltávolítsuk az új tanúsítványt.
- Protokollok közötti újrahasználat: ugyanaz a CertStore a resolve_tcp és resolve_quic segítségével, a konfigurált ALPN-listák alapján külön-külön generál és gyorsítótáraz TCP- és QUIC-kiszolgáló-konfigurációkat, továbbá a SniResolve interfészen keresztül közvetlenül csatlakozik a TLS-kezdeti kézfogáshoz.

## Szép leállás és megszakítás nélküli újraindítás

### Leállási jelzés és kapcsolatok kiürítése

A szerver a hio_signal::ShutdownFlag segítségével (Server::with_shutdown_flag vagy a fasádként működő Server::with_ctrl_c) figyeli az INT és a TERM jeleket:

- A jel beérkezte után azonnal leállítja az új csatlakozások fogadását, felébreszti a tétlen hosszú életű csatlakozásokat és bezárja őket; egyúttal GOAWAY kereteket küld az aktív HTTP/2- és HTTP/3-csatlakozásoknak, hogy értesítse az ügyfeleket az áttelepítésről.
- Megvárja, hogy az úton lévő kérések és az aktív streamek a drain_timeout időablakon belül természetes módon befejeződjenek; időtúllépés esetén sorrendben felszabadítja a fennmaradó csatlakozásokat, majd kilép a folyamatból.

### Linuxos forró újraindítás systemd-vel együttműködve

A Linuxon minden magra különálló eseményhurok-architektúrára tervezett megoldást a hio_restart és a hio_quic_dcid valósítja meg együtt, nullacsomagveszteséges forró újraindítást biztosítva:

- Magszintű forgalomelosztás és TCP-áttelepítés: Az egyes munka-magok SO_REUSEPORT-on keresztül figyelik a portot; Linux alatt a KernelRouter létrehoz egy megosztott leképezési táblázatot és csatol a BpfProg-ot (BPF_PROG_TYPE_SK_REUSEPORT). Miután az új példány készen áll, az active_gen generációváltása miatt az új csatlakozások az új folyamatba kerülnek, a net.ipv4.tcp_migrate_req pedig azokat a kézcsatkozó csatlakozásokat telepszti át, amelyeket még nem vett át az accept.
- DCID-alapú QUIC-útválasztás: A QUIC-szerver a mágikus számot, a generációs azonosítót és a munka-magszámot a DcidRoute célcsatlakozási azonosítóba kódolja. A frissítési időablakban az eBPF-program a hosszú fejlécű kézcsomagokat az új generációnak, a régi generációt hordozó rövid fejlécű adagcsomagokat pedig a régi folyamat megfelelő magjájának továbbítja; a régi folyamat HTTP/3 GOAWAY küldésével irányítja az ügyfelek áttelepítését.
- systemd-vel együttműködő folyamat: A szolgáltatási egység Type=notify módot használ; az SdNotify a Ready, Reloading és Stopping állapotot ad be a systemd felé, majd Unix-domain socketen átadja a BPF-leképezési táblázat file-deszktorait, és csak utána értesíti a régi példányt az ürítésről.
- Visszaállás fejlesztői gépeken és korlátozott környezetben: macOS esetén, illetve CAP_BPF vagy CAP_NET_ADMIN jogosultság hiányában a rendszer automatikusan visszalép úgy, hogy Unix-domain socketen SCM_RIGHTS (handoff_listener) révén adja át a figyelő file-deszktorokat, és GOAWAY segítségével fejezi be a csatlakozatok ürítését.
