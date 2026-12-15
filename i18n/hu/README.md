# hio_api

Egységes HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamikus tanúsítványpufferezetet és folyamatos batch-feldolgozást biztosító keretrendszer, amely a hio szál-specifikus aszinkron futtatókörnyezetén és az [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) oszloporientált bináris kodekján alapul.

Minden RPC-kérés egységesen PUT-ot használ; a bemenetek, kimenetek és üzleti hibák valamennyije icode-kódolású. Egyetlen kérés multiplexált párhuzamos hívásokat és szerveroldali folyamatos push-ot is támogat, valamint a tiszta konvencióalapú, nullamakrós szkenneléssel automatikusan generálható inkrementális enum és böngészőoldali hívó modul is létrejön.

## Tervezési célok

- Egységes multi-protokolos szerver: az HTTP/1.1 alapértelmezés szerint elérhető, míg a TLS, HTTP/2 (teljesen saját fejlesztésű QUIC) és HTTP/3 feature-kapcsolóval igény szerint aktiválható, következetes útválasztási és folyamatos válasz absztrakciót biztosítva.
- Szál-specifikus zárszómentes (lock-free) architektúra: Örvendez a hio magonkénti exkluzív event-loop modelljét; a kritikus útvonalakon nincs magok közötti zár, atomművelet, vagy dinamikus dispatch-olás miatti boxing, a middleware-lánc pedig fordítási időben monomorfizálódik.
- Csoportos batch-feldolgozás és multiplexált áramlás: Független middleware-fiókzást tesz lehetővé az útvonalakon. Ugyanazon útvonalra érkező párhuzamos hívások egyetlen PUT-be csomagolva kerülnek továbbításra; a szerver párhuzamosan hajtja végre őket, és a befejezési sorrendben, explicit keret-elválasztású folyamatos kimenettel írja vissza az eredményeket, miközben egyetlen hívás esetén folyamatos szerveroldali push-ot is támogat.
- Write-head barrier mechanizmus: a kódgenerátor a fordítási időben szkennálja az interfész-aláírásokat SetCookie vagy SetHeader használatra, és generálja a RpcHandler::writes_head-ot. A szerver minden write-head hívás befejeződéséig halasztja a válaszfejbek kiírását, majd egyesíti a fejekeket és folytatja a folyamatos kimenetet.
- Egymagosos, zárszómentes dinamikus tanúsítványpufferegység: SNI alapján igény szerint tölt, és csoportosítja a párhuzamos kéréseket, wildcard-megosztást és lejárati visszahívásokat támogat. Ugyanaz a pufferegység-példány az ALPN alapján külön-külön TCP- és QUIC-szerver-konfigurációt állít elő.
- Tiszta konvencióalapú, nullamakrós kódgenerálás: Rust szintaktikai elemzést használ a konvenciókönyvtár és a nyilvános aszinkron függvények szkennálására, inkrementálisan fenntartva egy soha nem újrahasznált azonosítókkal rendelkező függvény-enumot és dispatchert, igény szerint tree-shakable JS-modulokat és [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js)-szel összhangban álló teljes típusdeklarációkat generálva.
- Zökkenőmentes automatikus csoportosítás és CAPTCHA-újrapróbálás: A böngésző futtatókörnyezete útvonalanként automatikusan csoportosítja a mikrofeladatokat; a szerveroldali streamhívásokat függetlenül küldik, és támogatják a megszakítást. CAPTCHA-állapotkód esetén a felugró ablakok nem egyesülnek — minden hívást külön-külön újrapróbálnak, a hitelesítő adatokat pedig a kérés fejlécein keresztül adják vissza.
- Megszakítás nélküli újraindítás és szabályos leállítás: integrál egy ShutdownFlag jelzést a leürítéshez, valamint Linux alatt, a systemd-vel összehangolva, zéró csomagvesztésű forró újraindítási folyamatot biztosít, amely lefedi a TCP-migrációt és a DCID-kódoláson alapuló, kernel szintű QUIC-útválasztást.

## Modulok elrendezése

Ez a munkaterület kizárólag a felső szintű RPC-csomagot tartalmazza:

- core (hio_api_core): Az icode-alapú, streamelő kötegfeldolgozó mag, amely meghatározza a válaszok explicit keretezését, a State állapotkódokat, a Ctx kérés-kontextust és a tulajdonságok elérését, a kötegenkénti kinyerő gyorsítótárazását, az RpcHandler::writes_head írási fejsorompót, valamint a StreamTx-t.
- cookie (hio_api_cookie): Eszköz-Cookie middleware és DeviceId-kinyerő; egyetlen i Cookie rögzített hosszúságú azonosítót és kibocsátási dátumot hordoz.
- captcha (hio_api_captcha): CAPTCHA-újrapróbálási hitelesítőadat-kinyerő, amely dekódolja a c fejlécben található, padding nélküli base64url-t.
- gen (hio_api_gen / hio-api-gen): Rust-szintaxist olvasó és kódgeneráló parancssori eszköz, amely a clap_args segítségével elemzi az argumentumokat, és fokozatosan stabil Func enumot, szerveroldali diszpécsert, frontend-kodek modulokat, valamint típusdeklarációkat állít elő.
- js: a böngészőoldali futtatókörnyezet, a _.js, amely mikrofeladatokon alapuló, automatikusan egyesítő kötegsort, streamelő keretfeldolgozást, független CAPTCHA-újrapróbálást és állapotkód-horgokat biztosít.

## Backend-ergonómia

### Pusztán konvencióalapú, makrómentes interfészdefiníció

A [hpc](https://github.com/i18n-site/hpc) könyvtárkonvencióit követve a gyökér alatti nyilvános almodulokat beolvassák, és azok útvonalcsoportoknak felelnek meg; egy almodulon belüli nyilvános async függvények közvetlenül interfészként kerülnek közzétételre, anélkül hogy az üzleti függvényekhez procedurális makró-annotációkra lenne szükség.

Például a könyvtármegfeleltetés a következő:

- Az api/mod.rs fájlban lévő pub mod pub_api a gen::pub_api útválasztási modulként kerül közzétételre
- Az api/auth.rs fájlban lévő pub async fn signin interfészként jelenik meg az adott csoporton belül.

A paramétereket a szintaxiselemzés során automatikusan típusuk szerint osztályozzák:

- A keretrendszer alapvető típusai és kezelői — köztük a &Ctx, a SetCookie, a SetHeader és a StreamTx — nem szerepelnek a frontend paraméterlistájában.
- Az extraktorok egységesen az Ext segítségével kerülnek deklarálásra, pl. Ext(user): Ext<AuthUser>; az üzleti típusok teljes elérési utakat használnak, pl. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, amelyeket a szerveroldali kontextus automatikusan kinyer.
- A fennmaradó összes paraméter a deklarálási sorrendben a front-end hívási argumentumokhoz van leképezve, miközben a teljes payload icode-ként kerül továbbításra.

Példa üzleti függvényre:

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

// Unáris hívás: hagyd el a második generikus paramétert, ha nincs szükség egyéni hibatípusra.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Egyéni extraktorok és erősen típusozott üzleti hibák.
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

// Write-head interfész: a generált writes_head-ben true értékkel jelölve, ha az aláírás tartalmaz SetCookie-t vagy SetHeader-t
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // CAPTCHA státuszkódot ad vissza opcionális kihívás-adattal.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Az üzleti hibák a ? segítségével automatikusan erősen típusozott hibakeretekké alakulnak.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Szerveroldali streamelő push: folyamatosan bocsát ki bejegyzéseket a StreamTx segítségével.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Amikor az ügyfél leválik, a send hibát ad vissza; azonnal lépj ki, és szabadítsd fel a felsőbb szintű feladatot.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extraktorok és kötegen belüli gyorsítótárazás

Az ugyanabban a kötegben futó egyidejű hívások megosztják a kéréskontextust (Ctx). Amint egy egyéni extraktor implementálja az Extract traitet, a TypeId alapján a szál-lokális kontextusban, az adott kötegen belül gyorsítótárazódik, megakadályozva, hogy több egyidejű alhívás feleslegesen lekérdezze a bejelentkezési állapotot vagy az adatbázist.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    Ha a load_session(device.bin()).await? eredménye Some(user), akkor folytassuk, ellenkező esetben:
      // A jelenlegi alhívást közvetlenül egy keretrendszeri státuszkóddal megszakítjuk.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Fejlécírási gát és egyidejű végrehajtás

Az HTTP-válaszfejléceket az első testrészlet előtt kell elküldeni; ellenkező esetben a szerver már nem tudja elküldeni a Set-Cookie-t.

A kódgenerátor az üzleti funkciók aláírásai alapján létrehozza az RpcHandler::writes_head(&self, func_id: u32) -> bool függvényt; a szerver a kimeneti módot a tömeges hívásokban található fejlécírási hívások jelenlétének függvényében váltja:

- Normál tömeges hívásoknál, amelyek nem tartalmaznak fejlécírási interfészeket, a legkülső közvetítő réteg az HTTP-válaszfejléceket azonnal kiüríti a kiírás után; az alhívások egyidejűleg futnak, és a kereteket a befejezés sorrendjében írják vissza.
- Amikor a tömeges hívás fejlécírási interfészeket tartalmaz, az összes alhívás továbbra is egyidejűleg indul, de az HTTP-válaszfejlécek kiürítése addig elhalasztódik, amíg minden fejlécírási hívás be nem fejeződik; a korábban befejeződött normál hívások keretei egy memóriabuffert töltik meg. Amikor az utolsó fejlécírási hívás befejeződik vagy korán kilép, a válaszfejléceket összevonják és azonnal elküldik, a buffert kiürítik, és a közvetlen streamelési kimenet folytatódik.

### Útvonalkezelés, közvetítő rétegek és indítás

A útvonalkezelés láncalapú általános összeállítást használ, amely támogatja a sima HTTP-útvonalak és a csoportosított tömeges feldolgozási útvonalak együttes használatát; az összes útvonal és közvetítő réteg a fordítás során monomorfizálódik, dinamikus dispatch költsége nélkül. A rétegek belsőből külső irányba tekerednek a regisztrációs sorrendben; a később regisztrált rétegek a külső oldalon helyezkednek el, és először kapják meg a kéréseket.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Nyilvános csoport: telepítsük az eszközazonosító Cookie-közvetítőt
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Hitelesítési csoport: opcionálisan csatoljunk független közvetítő réteget a fő útvonalba történő beolvasztás előtt
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Normál HTTP-útvonal.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Megosztott külső közvetítő réteg.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // A cross-origin eszközcookie-khoz a hitelesítő adatok explicit engedélyezése szükséges
        .with_credential(true)
        // A captcha-újrapróbálkozási fejléchez explicit engedélyezés szükséges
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

A hio_srv::Server alapértelmezett szolgáltatása olyan, illesztőprogramonként explicit belépési pontokat kínál, mint a Server::on(core, addr) és a Server::with_listener(listener); ha a h3 funkció be van kapcsolva, az with_alt_svc és a serve_h3(app, h3_cfg) lehetővé teszi az HTTP/1.1, HTTP/2 és HTTP/3 egyidejű kiszolgálását ugyanazon a porton, közös útvonalazással, middleware-rel és leállítási jelzővel.

### Middleware-ek és kéréssegédletek

A [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) és az [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) modulokból származtatott szálhoz kötött middleware-ek és kinyerők. Az eszközcookie-kat a `hio_api_cookie`, az általános célú HTTP-middleware-eket a `hio_srv_mw`, a captcha-hitelesítő adatokat pedig a `hio_api_captcha` biztosítja:

- CookieI: egyetlen i cookie-t használ, amelynek értéke egy tizenhat bájtos eszközazonosító és egy rögzített, négy karakteres kibocsátási dátum; ha a cookie hiányzik vagy hibásan van formázva, véletlen bájtok generálhatók, amelyek base64url-kódolással kerülnek továbbításra HttpOnly, Secure, Path=/, Partitioned attribútumokkal és legfeljebb négyszáznapos lejárati idővel.
- Automatikus megújítás: ha a kibocsátási dátum meghaladja az alapértelmezett, ~12 napos megújítási időszakot, vagy a jövőbe esik, ugyanazt az i cookie-t frissített kibocsátási dátummal adják ki újra; az időszakon belüli kérések esetén nem íródik válaszfejléc. A peremhálózati proxyk az első 22 karaktert stabil útvonalkulcsként használják.
- Domain-szabályzat: alapértelmezés szerint a CookieDomain::AUTO_TLD értéket használja, amely a kérés Host fejlécéből kinyeri a végén található nyilvános végződés címkéjét (with_tld_level segítségével módosítható); a CookieDomain::fixed egy megadott rögzített domainhez, valamint a CookieDomain::HOST_ONLY, amely a cookie-t a jelenlegi Host tartományára korlátozza, szintén támogatott.
- RealIp: alapértelmezés szerint a proxyfejlécek nem megbízhatók; a .trusted() hívása után a kliens valós címe a következő prioritási sorrendben kerül meghatározásra: CF-Connecting-IP, X-Real-IP, X-Forwarded-For; ha egyetlen fejléc sem felel meg, vagy nincs engedélyezve a megbízhatóság, a peer-csatlakozás címe szolgál alapként.
- CaptchaToken: elolvassa a base64url-kódolt captcha-hitelesítő adatot a c újrapróbálkozási fejlécből, majd beszúrja azt a kontextusba az API-ellenőrzéshez.
- Cors: támogatja a CorsOrigin::Any, CorsOrigin::Echo és CorsOrigin::Fixed értékeket; automatikusan elfogja az OPTIONS preflight-kéréseket, és 204-es választ ad vissza; alapértelmezés szerint csak a content-type engedélyezett, a captcha fejlécet pedig az allow_header(hio_api_captcha::CAPTCHA_HEADER) adja hozzá.
- BodyLimit: a middleware-szakaszban ellenőrzi a kérés törzsének bájthosszra vonatkozó korlátját, és túllépés esetén 413 Payload Too Large választ ad vissza.
- TraceLog: ha a megfelelő Info naplózási cél engedélyezve van, minden kérésnél rögzíti a metódust, az elérési utat, a státuszkódot, a távoli fél címét és a mikroszekundumban kifejezett időtartamot.

## Átviteli protokoll és státuszkódok

### Kérések és válaszok keretezése

A kérés metódusa mindig PUT; a törzs egyetlen, icode-kódolt CallLi:

- id_li: a hívások sorszámainak listája; a sorszámok ugyanabban a kötegben egyediek.
- func_li: A függvények enum-sorszámainak listája
- arg_li: A megfelelő argumentumok icode-kódolt bájttartalmait tartalmazó lista

A válasz HTTP 200-as állapotkódot ad vissza, és explicit hosszúságon alapuló keretezést használ a HTTP/1.1 Transfer-Encoding: chunked mechanizmusán, illetve a HTTP/2 és HTTP/3 DATA-folyamán belül; az elemzés független a szállítási réteg szegmentálási határaitól:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Ugyanabban a kötegben a különböző call_id-k a tényleges befejezési sorrendben kerülnek visszaírásra; a kiszolgálóoldali streamelési végpont ugyanahhoz a call_id-hoz több egymást követő StreamItem-keretet küld, amelyeket egy StreamEnd-keret vagy egy hibakeret követ. Ha a call_id értéke 0, az kötegszintű keretezési hibát jelez, például dekódolási hibát, számlálótúlcsordulást vagy a méretkorlát túllépését.

### Státuszkód-definíciók

Az alapvető reprezentáció a hívások állapotához u8 típusú értéket használ; a keretrendszer az alábbi szémákat tartja fennt:

- Ok: Az unari hívás sikeres volt; az adat a visszatérési érték icode bjtái
- StreamItem: Egyedi streaming adatelem; az adat az elem típusa icode bjtái
- StreamEnd: A streaming rendesen befejeződött; az adat üres
- Err: Üzleti réteg hiba volt visszaadva; az adat a végpont hibatípusa icode bjtái
- Captcha: Emberi ellenőrzés szükséges; az adat opcionális captcha kihívási adat
- NeedSignin: Nem jelentkezik be, vagy a munkamenet lejárt
- NoPermission: Nem elegendő jogosultság
- RateLimit: Sebességkorlátozás aktiválódott
- MissFunc: A függvény sorszáma nem található meg, vagy lesztálishatott
- ArgsInvalid: A kérés törzse, a bemeneti argumentumok vagy a captcha kérelmi fejléc dekódálási hiba.
- BatchLimit: A kötegenkénti hívásszám vagy adatméret meghaladta a korlátot
- Internal: Váratlan belső szerverhiba
- MiddlewareErr: A köztesréteg elutasította vagy sikertelenül hajtotta végre

### Captcha újrapróbálási mechanizmus

Amikor több párhuzamos al-kérés egyidejűleg captcha-t indít, az előtélap nem egyesíti a captcha jelzéseket; ehelyett minden call_id esetében függetlenül meghívja a felhasználó által regisztrált aszinkron captcha függvényt, majd egyetlen PUT kérést küld újra közvetlenül a szervernek, amely az HTTP kérés `c` fejlécében a base64url formátumban kódolt hitelesítő adatot tartalmaz.

## Kódgenerálás és inkrementális fejlődés

### Kódolvasás és CLI argumentumok

A CLI eszköz a clap_args segítségével elemezi az argumentumokat, és beolvassa a megadott forráskönyvtár alatti nyilvános modulokat és függvényeket:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Helyi argumentum: a Rust API forráskönyvtár elérési útja (amely mod.rs vagy lib.rs fájlt tartalmaz).
- --rs: A generált Rust enumok, útvonal-kötések és dispatcher kimeneti könyvtára
- --js: A generált frontend kódolók, végpont-függvények és típusdeklarációk kimeneti könyvtára
- --runtime: A frontend futtatókörnyezet import-útja a generált kódban; alapértelmezetten ./_.js
- --icode-pkg: az icode alapfuttatókörnyezet import-csomagneve a generált kódban; alapértelmezetten @i18n.site/icode.
- --bigint-type: egy megadott típus-aliaszt BigInt kódolóhoz rendel (u64n vagy i64n); támogatja a vesszővel elválasztott értékeket és a ismételt flag-eket.

### Inkrementálisan stabil enumok és argumentum-szerkezetek generálása

Minden keresés először beolvassa a meglévő generált fájlokat, és a függvény teljes neve alapján igazítja a számozást; az új függvények a következő sorozatszámot kapják, a törlött függvények megőrzik a számukat komment-helyőrként, amelyet soha nem használnak újra, és egy ugyanilyen nevű helyreállított függvény továbbra is az eredeti számát használja, így garantálva a protokoll-kompatibilitást a verziókon átívelő szürkekiadások és melegtöltések során:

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

A üzleti függvény argumentumainak (a keretrendszeri paraméterek kivételével) automatikusan a következő szabályok vonatkoznak:

- Nulla üzleti argumentum: közvetlenül üres terhelést küld; szerkezet nem generálódik.
- Egyetlen üzleti argumentum, amely már egyedi szerkezet: a szerkezetet közvetlenül visszafelhasználják.
- A skalár, konténer vagy enum bemeneti paraméterek, valamint a többparaméteres függvények automatikusan szintetizálnak egy rejtett bemeneti szerkezetet a generált fájlban az icode metaadat-végjegyzések továbbításához, így lehetővé teszi, hogy később opcionális paramétereket adjon a végén a régebbi kliensekkel való kompatibilitás megsértése nélkül.
- Ha egy üzleti függvény &str vagy &[u8] típusú argumentumokat fogad el, a generált argumentum-struktúra automatikusan életidő-paramétereket hordoz, és nullaköltségű dekódolással kölcsönöz az igénylési pufferből; a végén következő egymást követő Option-paramétereket automatikusan icode alapértékjelölőkkel látja el.

### Típusok elérhetőségének nyomon követése és validálása

A szkennelő az egyes útvonalak által kiállított gyökér interfésztípusoktól indul, majd lefelé követi az argumentumokat, a visszatérési értékeket, a StreamTx elemeket és az üzleti hibákat, hogy nyomon kövesse a modulokon és a munkaterületen át referált egyéni struktúrákat, enumokat és típusaliasokat:

- Csak az interfészből ténylegesen elérhető típusok kerülnek generálásra; a belső, privát adatszerkezetek nem jelennek meg a frontenden.
- A generikus struktúrákat az interfésztípusok argumentumai szerint monomorfizálják; a típusaliasokat átlátszóan feloldják.
- A mezőszintű átugrási és konstans alapérték-attribútumok szinkronban vannak; ha egy alapérték olyan összetett kifejezést tartalmaz, amely statikusan nem értékelhető ki, szkennelési hiba lép fel.
- A teljes 64 bites pontosságot igénylő egész típusok esetén a --bigint-type egy megadott alias-t BigInt-kódolóhoz rendel, hogy elkerülje a böngészők kettős pontosságú lebegőpontos számából eredő pontosságveszteséget.
- Ha egy elérhető egyéni típuson hiányzik az icode Encode vagy Decode derive, a szkennelési fázis a pontos fájlpályát megjelölve hibát jelent.

### JS-műtárgyak struktúrája és a megjegyzések továbbítása

A [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) statikus fordítási stílusát követve a frontend-kódgenerálást tiszta Rustban valósítják meg, Node- vagy Bun-gazdagéptől függés nélkül:

- A struktúrák és tuple-ek megőrzik kompakt, pozíciós tömb-alapú reprezentációjukat; fordítási időben a többször használt natív kombinatorokat közös _e.js és _d.js fájlokba emelik ki; az azonos huzalszignatúrájú típusokat automatikusan újraexportálják az újrafelhasználás érdekében, lehetővé téve a bundler igény szerinti faaprítását.
- Minden struktúrához szinkronban generálódik egy mezőindex-állandó objektum, amely mind a tömb-destruktúrálást, mind a név szerinti mezőhöz való hozzáférést támogatja indexállandókon keresztül, objektumbeburkolási ráfordítás nélkül.
- A payload nélküli enumok névvel ellátott egész számú állandó objektumokat generálnak; a payload-t hordozó enumok diszkriminált tuple-uniókat; az üzleti hibaenumok és -struktúrák automatikusan a megfelelő hívás hibadekódolójához kötődnek.
- Minden interfészfájl importálja az alapvető meghívási primitíveket a ./_.js fájlból, automatikusan megkötve a függvényazonosítót, a bemeneti kódolót, a kimeneti dekódolót és a hibadekódolót.
- Az is szinkron módban generál teljes .d.ts deklarációs fájlokat, a TypeScript nevezett tuple-jeit használva, hogy megőrizze az összes mezőnevet, a mezőindex-állandó típusokat és az enum-változatok definícióit.
- Kivonja a dokumentációs megjegyzéseket a Rust forráskódból, és automatikusan továbbítja őket a generált .js és .d.ts fájlok függvényeire, paramétereire, struktúráira, mezőire és enum-változataira.

## Frontend-ergonómia

### Futásidő-konfiguráció

A frontend futásidő ./_.js exportálja a State-et, a StatusError-t, valamint az alábbi környezetkonfigurációs hookokat:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Állítsa be az API alapcímét vagy útvonalelőtagját
setBase('/api')

// Opcionális: állítsa be a batch-korlátot (alapértelmezett: legfeljebb 64 elem és 256 KiB batchenként).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Regisztráljon aszinkron CAPTCHA-ablak logikát; minden aktiválás külön-külön hívja meg, összevonás nélkül
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Regisztráljon globális státuszkód-hookot; a visszatérési érték felhasználható az előfizetés felmondásához.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Üzleti hívások és automatikus batchelés

A generált frontend függvények teljesen úgy viselkednek, mint a hagyományos aszinkron függvények; a futásidő útvonalanként függő sorokat kezel, és lehetővé teszi a signal és headers átadását egy opcionális záró paraméteren keresztül:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Ugyanazon útvonalra irányuló hívások ugyanazon eseménykörforgáson belül automatikusan egyetlen PUT-kérésbe egyesülnek mikrófeladatok révén
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// A mezők destruktúrával vagy struktúra-állapot-állandókon keresztül érhetők el, további csomagoló objektumok nélkül
const [uid, name] = user
console.log(uid, name, user[User.name])

// Az erősen típusolt üzleti hibákat automatikusan dekódolva, majd dobva adja tovább a rendszer
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Helytelen jelszó')
  }
}

// A szerveroldali streaming push-visszaküldések AsyncIterable-eket adnak vissza, és AbortSignal segítségével aktív lemondást támogatnak
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Csoportosítás és közvetlen küldés szabályai:

- Ugyanazon útvonalon végzett unáris hívások sorba kerülnek, az első elemnél mikrofeladat ütemezése történik a sor tömeges kiürítéséhez; ha a sor elemszáma vagy a kódolt bájt szám eléri a korlátot, a csoport azonnal elküldetésre kerül.
- Az ismételt hívások, amelyek captcha fejléccel (c) járnak, a csomagméret-értékfeletti, egyetlen adagbéli bájtküszöböt meghaladó túlterhelésű kérések és a szerveroldali streaming hívások automatikusan megkerülik az adag-sorokat és önálló PUT kéréseket adnak ki, így elkerülhető, hogy egy streaming kérés elengedése a kliensoldalon véletlenszerűen lemarjon az ugyanabban az adagban futó rövid hívásokról.

## Dinamikus tanúsítványtár

Több doménű TLS és QUIC forgalmakra tanúsítványbetöltési szerződést és egyetlen magot használó, zárolásmentes gyorsítótárat biztosít:

- Kuplungmentes adattárolási adaptáció: az hio_cert_trait::CertLoader nem igényel Send korlátot, így az alsó réteg közvetlenül tarthat szálon egy szál-helyi kapcsolatpoolt; a load elfogadja a nem kötelező SNI-t (ha nincs SNI, CertScope::Default-ot ad vissza), és támogatja az Exact és Wildcard hatóköröket.
- Párhuzamos egyesítés és kiutasítás: az hio_cert::CertStore magonként Rc-n keresztül van megosztva; az ugyanarra a domérra irányuló párhuzamos hideg betöltések egyetlen felsőfokú lekérésben egyesülnek időtúllépés-vezérléssel; támogatja az S3-FIFO és LRU kiutasítási politikákat, az üres eredményekre és hibákra vonatkozó negatív gyorsítást, valamint a háttérben futó periodikus takarítást.
- Kedvelésszerű eltávolítás: ha lejárt tanúsítványt érzékel, egy ExpiredCert-ot ad át a CertLoader::remove-nak, amely a levél-tanúsítvány SHA-256 ujjlenyomatját tartalmazza, így megelőzve egy újonnan kiállított tanúsítvány véletlen törlését párhuzamos megújítás esetén.
- Protokolloközi újrafelhasználás: ugyanaz a CertStore a konfigurált ALPN listák alapján resolve_tcp és resolve_quic útvonalon generálja és gyorsítótárazza a TCP és QUIC szervertartozékokat, valamint megvalósítja az SniResolve felületet a TLS-kéziláfás közvetlen beágyazásához.

## Rugalmas leállítás és megszakítás nélküli újraindítások

### Leállítási jelek és kapcsolat-levezetés

A szerver az hio_signal::ShutdownFlag segítségével figyeli az megszakító és leállító jeleket (Server::with_shutdown_flag vagy a Server::with_ctrl_c facád):

- A jel beérkezésekor azonnal leállítja az új kapcsolatok fogadását, felébreszti és bezárja a tehetetlen hosszú életciklusú kapcsolatokat; egyidejűleg GOAWAY kereteket küld az aktív HTTP/2 és HTTP/3 kapcsolatoknak, hogy az ügyfelek továbbvándoroljanak.
- Várja, amíg a folyamatban lévő kérések és aktív streamek a drain_timeout ablakon belül természetesen le nem zárulnak, majd rugalmasan helyreveszi a maradvány kapcsolatokat, és időtúllépés esetén leállítja a folyamatot.

### Linux hot restart és systemd integráció

A Linux magonként független eseménykörfutási architektúrára célzva az hio_restart és az hio_quic_dcid együttműködve nulla csomagszakadású hot restartot valósít meg:

- Kernel-szintű forgalomelosztás és TCP-migráció: minden munkamag a SO_REUSEPORT segítségével figyel az adott porton; Linux esetén a KernelRouter létrehoz egy megosztott táblázatot, és hozzácsatol egy BpfProg-ot (BPF_PROG_TYPE_SK_REUSEPORT). Amint az új példány készen áll, az active_gen generációt átállítják, hogy az új kapcsolatokat az új folyamat felé irányítsák, miközben a net.ipv4.tcp_migrate_req a még accept által fel nem vett kézfogásos kapcsolatokat is migrálja.
- DCID-alapú QUIC-útválasztás: a QUIC-kiszolgáló a mágikus verziót, a generációs számot és a munkamag-azonosítót a DcidRoute célkapcsolat-azonosítóba kódolja. A frissítési időszakban az eBPF-program a hosszú fejlécű kézfogásos csomagokat az új generációhoz, a régi generációt viselő rövid fejlécű adatcsomagokat pedig a régi folyamat megfelelő magjához irányítja; ez utóbbi együttműködve HTTP/3 GOAWAY parancsot bocsát ki, hogy irányítsa az ügyfelek migrációját.
- systemd-koordinációs folyamat: a szolgáltatási egység Type=notify módot használ; az SdNotify a Ready, Reloading és Stopping állapotokat jelent a systemd-nek, majd Unix-tartományi csatornán átadja a BPF-táblázat file-deszktorát, mielőtt értesítené a régi példányt az elfogadások lezárásáról.
- Fejlesztőgép és korlátozott környezet esetén való visszaesés: macOS-en, illetve olyan környezetekben, amelyekben nem állnak rendelkezésre a CAP_BPF / CAP_NET_ADMIN jogosultságok, a rendszer automatikusan visszaesik arra, hogy Unix-tartományi csatornán, SCM_RIGHTS segítségével adja át a figyelő file-deszktorát (handoff_listener), és a GOAWAY alkalmazásával fejezi be a kapcsolatok lezárását.

## A munkaterület összeállítása

A crate-ek a futtatókörnyezetre egy `path`-igénnyel hivatkoznak, amely egy registry-úti `version` mellett áll; ezért a [hio](https://atomgit.com/net3/hio) kimeneteleként letöltött változatnak közvetlenül e tároló mellé kell helyezkednie. A `cargo publish` eltávolítja az útvonalat, és megtartja a verzióigényt, így a helyi elrendezés nem módosítja a kiadást.
