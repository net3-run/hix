# hio_api

Vieningas HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinaminio sertifikatų talpyklos ir srautinio partinio apdorojimo karkasas, sukurtas remiantis hio gijų vietine asinchronine vykdomąja aplinka ir [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) stulpeliniu dvejetainiu kodavimu.

Visi RPC užklausos vienodai naudoja PUT metodą; įvestis, išvestis ir verslo klaidos koduojamos icode. Viena užklausa palaiko multipleksuotas lygiagrečias invokacijas ir serverio pusės srautinį duomenų siuntimą, o inkrementinis enumas ir naršyklės pusės kvietimo modulis automatiškai generuojami remiantis vien konvencijomis, nenaudojant jokių makrožodžių.

## Projektavimo tikslai

- Vieningas kelių protokolų serveris: HTTP/1.1 teikiamas pagal numatytuosius nustatymus, o TLS, HTTP/2 (visiškai savarankiškas QUIC) ir HTTP/3 aktyvuojami pagal poreikį naudojant funkcijas, atskleidžiant nuoseklią maršrutizavimo ir srautinių atsakymų abstrakciją.
- Gijų vietinė architektūra be spynų: paveldi hio modelį, kuriame kiekvienam procesoriaus branduoliui skiriamas išskirtinis įvykių ciklas; intensyviai naudojamose keliose nenaudojamos tarpbranduolinės spynos, atominės operacijos ar dinaminio iškvietimo dėklavimas, o tarpinė programinės įrangos grandinė monomorfizuojama kompiliavimo metu.
- Grupinis partinis apdorojimas ir multipleksuotas srautas: palaiko nepriklausomos tarpinės programinės įrangos prijungimą prie maršrutų. Lygiagretūs to paties maršruto kvietimai supakuojami į vieną PUT; serveris juos vykdo lygiagrečiai ir grąžina atsakymus užbaigimo tvarka, aiškiai rėmeliais atskirtame sraute, taip pat palaiko nenutrūkstamus serverio pusės duomenų siuntimus vieno kvietimo metu.
- Rašymo pradžios barjero mechanizmas: kodų generatorius kompiliavimo metu skenuoja sąsajos požymius ir ieško SetCookie arba SetHeader, o tada sugeneruoja RpcHandler::writes_head. Serveris atidėlioja atsakymo antraščių išsiuntimą, kol baigiami visi rašymo pradžios kvietimai, tada sujungia antraštes ir atnaujina srautinę išvestį.
- Dinaminė sertifikatų talpykla be spynų viename branduolyje: įkeliami sertifikatai pagal SNI ir sujungiamos lygiagretos užklausos, palaikomas laukiamųjų ženklų bendrinimas ir galiojimo pabaigos atšaukimai. Ta pati talpyklos instancija pagal ALPN atskirai generuoja TCP ir QUIC serverio konfigūracijas.
- Kodų generavimas remiantis vien konvencijomis, nenaudojant makrožodžių: naudojama Rust sintaksės analizė konvencijų katalogui ir viešoms asinchroninėms funkcijoms skenuoti, inkrementiškai palaikant funkcijų sąrašą su niekada nepakartojamais ID bei dispečerį; pagal poreikį generuojami medžio apipjaustymui pritaikomi JS moduliai ir visos tipų deklaracijos, atitinkančios [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Sklandus automatinis grupavimas ir CAPTCHA bandymų atnaujinimas: naršyklės vykdomoji aplinka automatiškai grupuoja mikro užduotis pagal maršrutą; serverio pusėje vykdomos srautinio perdavimo funkcijos siunčiamos nepriklausomai ir palaiko nutraukimą. Kai suaktyvinamas CAPTCHA būsenos kodas, iššokantys langai nesusiejami – kiekviena funkcija atnaujinama atskirai, o prisijungimo duomenys grąžinami per užklausos antraštes.
- Paleidimas iš naujo be pertraukos ir sklandus sustabdymas: integruojamas ShutdownFlag signalas, skirtas veiklos užbaigimui, ir siūlomas Linux sistemoje koordinuojamas su systemd karšto paleidimo iš naujo procesas be vieno paketo praradimo, apimantis TCP migraciją ir branduolio lygmens QUIC maršrutizavimą, pagrįstą DCID kodavimu.

## Modulių struktūra

Šioje darbo erdvėje yra tik aukštesnio lygio RPC rinkinys:

- core (hio_api_core): icode pagrindu veikiantis srautinio perdavimo ir grupavimo branduolys, apibrėžiantis aiškią atsakymų struktūrą, State būsenos kodus, Ctx užklausos kontekstą ir savybių prieigą, kiekvieno paketo išskirtuvalų talpyklą, RpcHandler::writes_head rašymo pradžios barjerą bei StreamTx.
- cookie (hio_api_cookie): įrenginio slapukų tarpinė ir DeviceId išskirtuvas; vienas i slapukas turi fiksuoto ilgio identifikatorių ir išdavimo datą.
- captcha (hio_api_captcha): CAPTCHA bandymų atnaujinimo prisijungimo duomenų išskirtuvas, dekoduojantis be papildymo naudojamo base64url formatą c antraštėje.
- gen (hio_api_gen / hio-api-gen): Rust sintaksės skenavimo ir kodo generavimo CLI įrankis, kuris per clap_args analizuoja argumentus ir sukuria palaipsniui stabilų Func numeratorių, serverio pusės dispečterį, frontend kodeko modulius bei tipų deklaracijas.
- js: naršyklės pusėje veikianti vykdomoji aplinka _.js, teikianti mikro užduočių pagrindu veikiančią automatiškai sujungiamą paketų eilę, srautinių kadrų analizę, nepriklausomą CAPTCHA bandymų atnaujinimą ir būsenos kodų jungtis.

## Galinės dalies ergonomika

### Grynoji konvencija, nulinės makro sąsajų apibrėžimas

Laikantis [hpc](https://github.com/i18n-site/hpc) katalogų konvencijų, skenuojami vieši submoduliai po šaknimi, atitinkantys maršrutų grupes; viešos async funkcijos submodulyje tiesiogiai atskleidžiamos kaip sąsajos, nereikalaujant procedūrinių makro žymų verslo funkcijoms.

Pavyzdžiui, katalogų atitikmas yra toks:

- pub mod pub_api faile api/mod.rs atskleidžiamas kaip maršrutizavimo modulis gen::pub_api
- pub async fn signin faile api/auth.rs atskleidžiamas kaip sąsaja šioje grupėje.

Parametrai sintaksės analizės metu automatiškai klasifikuojami pagal tipą:

- Karkaso pirminiai elementai ir rankenos, įskaitant &Ctx, SetCookie, SetHeader ir StreamTx, neįtraukiami į frontend parametrų sąrašą.
- Ekstraktoriai vienodai deklaruojami per Ext, pvz., Ext(user): Ext<AuthUser>; verslo tipai naudoja pilnus kelius, pvz., Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, automatiškai išgaunami serverio pusės konteksto.
- Visi likusieji parametrai atitinka front-end skambučio argumentus deklaravimo tvarka, o visas apvalkalas perduodamas kaip icode.

Pavyzdinė verslo funkcija:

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

// Vienargumentinis skambutis: antrąjį bendrinį parametrą praleiskite, kai nereikia pasirinktinio klaidos tipo.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Pasirenkami ekstraktoriai ir stipriai tipizuotos verslo klaidos.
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

// Rašymo galvos sąsaja: pažymėta kaip teisinga generuojamame writes_head, kai pasirašymas apima SetCookie arba SetHeader
pub asynchroninis funkcija signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  jeigu token.as_ref().is_none() {
    // Grąžina CAPTCHA būsenos kodą su pasirenkamu iššūkio duomenų bloku.
    grąžinti Err(State::Captcha.su(&gen_challenge().await?));
  }
  jeigu pwd.len() < 6 {
    // Verslo klaidos automatiškai konvertuojamos į stipriai tipizuotas klaidų struktūras per ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Serverio pusės srauto siuntimas: nuolat siunčia įrašus per StreamTx.
pub asynchroninis funkcija complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  už žetoną run_infer(&prompt) {
    // Kai klientas atsijungia, siuntimas grąžina klaidą; iškart išeiti ir išlaisvinti viršutinę užduotį.
    jeigu tx.send(&token).await.is_err() {
      nutraukti;
    }
  }
  Ok(())
}
```

### Extractoriai ir vidinės partijos talpinimas

Konkurentiniai skambučiai toje pačioje partijoje dalijasi užklausos kontekstu Ctx. Kai pasirinktinis ekstraktorius įgyvendina Extract, jis talpinamas pagal TypeId gijų vietiniame kontekste toje partijoje, sustabdydamas kelis konkurentinius sub-skambučius nuo perteklinio prisijungimo būsenos ar duomenų bazės užklausimo.

```rust
naudoti hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  asynchroninis funkcija from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Tiesiogiai nutraukti dabartinį pokvietimą naudojant kadro būsenos kodą.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Antraščių rašymo barjeras ir lygiagretus vykdymas

HTTP atsakymo antraštės turi būti nustatytos prieš siunčiant pirmąjį kūno fragmentą; kitaip serveris nebegalės išsiųsti Set-Cookie.

Kodo generatorius sukuria RpcHandler::writes_head(&self, func_id: u32) -> bool pagal verslo funkcijų signatūras; serveris perjungia išvesties režimą priklausomai nuo to, ar partijoje yra antraščių rašymo kvietimai:

- Normalioje partijoje be antraščių rašymo sąsajų išorinis vidurininkis iškart išsiunčia HTTP atsakymo antraštes po jų užrašymo; pokvietimai vykdomi lygiagrečiai ir įrašo rėmelius atgal pagal užbaigimo tvarką.
- Kai partijoje yra antraščių rašymo sąsajų, visi pokvietimai vis tiek paleidžiami lygiagrečiai, tačiau HTTP atsakymo antraščių išsiuntimas atidėliojamas iki visų antraščių rašymo kvietimų užbaigimo; rėmeliai iš anksčiau užbaigtų įprastų kvietimų kaupiami atminties buferyje. Kai paskutinis antraščių rašymo kvietimas baigiasi arba išeina anksti, atsakymo antraštės sujungiamos ir iškart išsiunčiamos, buferis ištuštinamas ir atnaujinama tiesioginė srauto išvestis.

### Maršrutizavimas, vidurininkiai ir paleidimas

Maršrutizavimas naudoja grandine pagrįstą bendrąjį surinkimą, palaikantį paprastų HTTP maršrutų ir grupinių partijų apdorojimo maršrutų kartu egzistavimą; visi maršrutai ir vidurininkiai monomorfizuojami kompiliavimo metu be dinaminio išsiuntimo sąnaudų. Sluoksniai apima nuo vidinio iki išorinio pagal registracijos tvarką; vėliau registruoti sluoksniai yra išorinėje pusėje ir pirmieji gauna užklausas.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Viešoji grupė: įkelti įrenginio identifikatoriaus Cookie vidurininkį
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Autentifikavimo grupė: pasirinktinai prijungti
  let auth_route = Router::new();
    .put("/auth", r#gen::auth_api::service());
    .layer(CookieI::new());

  let app = Router::new();
    // Įprasta HTTP maršrutinė nuoroda.
    .get("/health", || async { Response::ok("ok") });
    .merge(pub_route);
    .merge(auth_route);
    // Bendra išorinė tarpinė programinė įranga.
    .layer(RealIp::new().trusted());
    .layer(
      Cors::new();
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]));
        // Skersinio šaltinio įrenginių slapukams reikia aiškiai įjungti kredencialus
        .with_credential(true)
        // Captcha bandymų iš naujo antraštei reikia aiškiai nurodyti leidžiamų antraščių sąrašą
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

Pagrindinis hio_srv::Server teikia tvarkyklei aiškiai nurodomus įėjimo taškus Server::on(core, addr) ir Server::with_listener(listener); kai įjungta h3 funkcija, with_alt_svc ir serve_h3(app, h3_cfg) leidžia vienu metu tiekti HTTP/1.1, HTTP/2 ir HTTP/3 per tą patį uostą, naudojant tą patį maršrutizavimą, tarpinę programinę įrangą ir užvėrimo vėliavą.

### Tarpinė programinė įranga ir užklausų įrankiai

Iš [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) ir [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) išgryninta į gijų vietinę tarpinę programinę įrangą ir išskirtuvus. Įrenginių slapukus teikia `hio_api_cookie`, bendrosios paskirties HTTP tarpinę programinę įrangą – `hio_srv_mw`, o captcha kredencialus – `hio_api_captcha`:

- CookieI: naudoja vieną i slapuką, kurio vertė yra šešiolikos baitų įrenginio identifikatorius ir fiksuota keturių simbolių išdavimo data; jei slapukas trūksta arba yra netinkamos formos, sugeneruojami atsitiktiniai baitai ir perduodami base64url kodu, su atributais HttpOnly, Secure, Path=/, Partitioned ir neviršijančiu keturių šimtų dienų galiojimo terminu.
- Automatinis atnaujinimas: jei išdavimo data viršija numatytąjį ~12 dienų atnaujinimo intervalą arba yra ateityje, tas pats i išduodamas iš naujo su atnaujinta išdavimo data; per intervalą atliekamoms užklausoms jokio atsako antraštės nerašoma. Briaunos tarpiniai serveriai pirmuosius 22 simbolius naudoja kaip stabilų maršrutizavimo raktą.
- Domeno politika: pagal nutylėjimą naudojama CookieDomain::AUTO_TLD, kuri iš užklausos Host išskiria galinį viešojo priesagos žymenį (lygį galima koreguoti naudojant with_tld_level); taip pat palaikomi CookieDomain::fixed nurodytam fiksuotam domenui ir CookieDomain::HOST_ONLY, apribojantis sritį dabartiniu Host.
- RealIp: tarpinių serverių antraštės pagal nutylėjimą nepasitikima; iškvietus .trusted(), tikrasis kliento adresas nustatomas pagal prioriteto tvarką: CF-Connecting-IP, X-Real-IP, X-Forwarded-For, o jei nė viena antraštė neatitinka arba pasitikėjimas neįjungtas, grįžtama prie pėdos ryšio adreso.
- CaptchaToken: iš bandymų iš naujo antraštės c perskaito base64url koduotą captcha kredencialą ir įterpia jį į kontekstą, kad API galėtų jį patikrinti.
- Cors: palaiko CorsOrigin::Any, CorsOrigin::Echo ir CorsOrigin::Fixed; automatiškai perima OPTIONS išankstines užklausas ir grąžina 204; pagal numatytuosius nustatymus leidžiamas tik content-type, o captcha antraštė pridedama naudojant allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: tarpinės programinės įrangos etape patikrina užklausos kūno baitų ilgio ribą ir, viršijus ribą, grąžina 413 Payload Too Large.
- TraceLog: kai atitinkamas Info žurnalo tikslas įjungtas, registruoja kiekvienos užklausos metodą, kelią, būsenos kodą, gretimojo adreso informaciją ir trukmę mikrosekundėmis.

## Laidos protokolas ir būsenos kodai

### Užklausų ir atsakymų įrėminimas

Užklausos metodas yra fiksuotas kaip PUT; kūnas yra vienas icode koduotas CallLi:

- id_li: kvietimų sekos numerių sąrašas; sekos numeriai yra unikalūs tame pačiame pakete.
- func_li: funkcijų enum ordinale sąrašas
- arg_li: icode koduotų baitų naudingosios apkrovos, skirtos atitinkamiems argumentams, sąrašas

Atsakymas grąžina HTTP 200, naudojant aiškų ilgio pagrįstą įrėminimą HTTP/1.1 Transfer-Encoding: chunked arba HTTP/2 ir HTTP/3 DATA sraute; analizavimas nepriklauso nuo transporto sluoksnio segmentavimo ribų:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Tame pačiame pakete skirtingi call_id grąžinami pagal faktinę užbaigimo tvarką; serverio pusėje esantis srauto galinis taškas išsiunčia kelis iš eilės einančius StreamItem įrėminimus tam pačiam call_id, o po jų – StreamEnd arba klaidos įrėminimą. Kai call_id yra 0, tai reiškia paketo lygmens įrėminimo klaidą, pvz., dekodavimo nesėkmę, skaičiaus perpildymą arba dydžio ribos viršijimą.

### Būsenos kodų apibrėžimai

Pagrindiniame reprezentavime atskirai kvietimo būsenai naudojamas u8; karkasas rezervuoja šią semantiką:

- Ok: Vieninis kvietimas sėkmingai įvykdytas; naudingoji apkrova yra grąžinamosios vertės icode baitai
- StreamItem: Vienas srauto duomenų elementas; naudingoji apkrova yra elemento tipo icode baitai
- StreamEnd: Srautas normaliai užbaigtas; naudingoji apkrova tuščia
- Err: Grąžinta verslo sluoksnio klaida; naudingoji apkrova yra galinio taško klaidos tipo icode baitai
- Captcha: Reikalingas žmogaus patvirtinimas; naudingoji apkrova yra neprivalomi captcha iššūkio duomenys
- NeedSignin: Neprisijungę arba sesija pasibaigė
- NoPermission: Nepakanka teisių
- RateLimit: Aktyvuotas spartos apribojimas
- MissFunc: Funkcijos ordinalas nerastas arba buvo panaikintas
- ArgsInvalid: nepavyko dekoduoti užklausos kūno, įvesties argumentų arba captcha užklausos antraštės.
- BatchLimit: Kvietimų skaičius arba naudingosios apkrovos dydis pakete viršijo ribą
- Internal: Netikėta vidinė serverio klaida
- MiddlewareErr: Tarpinė programinė įranga atmetė arba nepavyko įvykdyti

### Captcha pakartojimo mechanizmas

Kai kelios lygiagrečios pakviestos vienu metu suaktyvina Captcha, priekinis galas nesujungia Captcha užklausų; vietoj to kiekvienam call_id nepriklausomai iškviečia naudotojo užregistruotą asinchroninę Captcha funkciją, o tada iš naujo nusiunčia vieną PUT užklausą, kurioje base64url kredencialas HTTP užklausos antraštėje `c` tiesiogiai perduodamas serveriui.

## Kodo generavimas ir nuoseklus tobulinimas

### Skenavimas ir CLI argumentai

CLI įrankis per clap_args analizuoja argumentus ir skenuoja viešus modulius bei funkcijas nurodytame šaltinio kataloge:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Pozicinis argumentas: kelias į Rust API šaltinio katalogą (turintį mod.rs arba lib.rs).
- --rs: Generuojamų Rust perėjinių, maršrutų susiejimų ir dispečterio išvesties katalogas
- --js: Generuojamų priekinio galo koduotojų, galinių taškų funkcijų ir tipų deklaracijų išvesties katalogas
- --runtime: Priekinio galo vykdomosios aplinkos importo kelias generuojamame kode; pagal nutylėjimą ./_.js
- --icode-pkg: icode bazinės vykdomosios aplinkos importo paketo pavadinimas generuojamame kode; pagal nutylėjimą @i18n.site/icode.
- --bigint-type: susieja nurodytą tipo aliasą su BigInt koduotoju (u64n arba i64n); palaiko kableliais atskirtas reikšmes arba pakartotinas vėliavas.

### Nuosekliai stabilios perėjinių ir argumentų struktūrų generavimas

Kiekvienas skenavimas pirmiausia perskaito esamus sugeneruotus failus ir derina numeraciją pagal pilną funkcijos pavadinimą; naujos funkcijos gauna kitą sekos numerį, ištrintos funkcijos išlaiko savo numerį kaip komentaro užpildą, kuris niekada nebeatnaujinamas, o atkurta funkcija tuo pačiu pavadinimu toliau naudoja savo pradinį numerį, taip užtikrinant protokolo suderinamumą tarp versijų pilkosios paleidimo ir skubaus paleidimo iš naujo metu:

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

Verslo funkcijų argumentams (išskyrus karkaso parametrus) automatiškai taikomos šios taisyklės:

- Nulis verslo argumentų: tiesiogiai siunčiamas tuščias naudingasis krūvis; struktūra negeneruojama.
- Vienas verslo argumentas, kuris jau yra pasirinktinė struktūra: ta struktūra naudojama tiesiogiai.
- Vieni skaliariniai, konteineriniai arba perėjinių įvesties parametrai, taip pat kelių parametrų funkcijos automatiškai sukuria paslėptą įvesties struktūrą sugeneruotame faile, kad joje būtų laikomos icode metaduomenų galinės anotacijos; dėl to vėliau lengva pridėti neprivalomų parametrų pabaigoje nepažeidžiant senų klientų suderinamumo.
- Jei verslo funkcija priima argumentus kaip &str arba &[u8], sugeneruota argumentų struktūra automatiškai perima gyvavimo trukmės parametrus ir be duomenų kopijavimo dekodavimo būdu skolinasi duomenis iš užklausos buferio; galiniai iš eilės einantys Option parametrai automatiškai žymimi icode numatytosios reikšmės žymomis.

### Tipų pasiekiamumo stebėjimas ir validavimas

Skeneris pradeda nuo pagrindinių sąsajos tipų, atskleidžiamų kiekviename maršrute, ir toliau seka žemyn per argumentus, grąžinamas reikšmes, StreamTx elementus bei verslo klaidas, kad nustatytų modulių ir darbo erdvės mastu nurodomas pasirinktines struktūras, numeracijas bei tipų aliasus:

- Sugeneruojami tik tie tipai, kurie iš tiesų pasiekiami iš sąsajos; vidinės privačios duomenų struktūros nėra atskleidžiamos front-endui.
- Generinės struktūros monomorfizuojamos pagal kiekvieno sąsajos tipo argumentus; tipų aliasai skaidriai išsprendžiami.
- Laukų lygio praleidimo ir konstantinių numatytųjų reikšmių atributai sinchronizuojami; jei numatytoji reikšmė apima sudėtingą išraišką, kurios negalima įvertinti statiniame etape, pranešama apie skanavimo metu aptiktą klaidą.
- Visiškai šešiasdešimt keturių bitų tikslumo reikalaujantiems sveikųjų skaičių tipams --bigint-type susieja nurodytą aliasą su BigInt kodeku, kad būtų išvengta tikslumo praradimo dėl naršyklių dvigubo tikslumo slankstelinių skaičių.
- Jei pasiekiamam pasirinktiniam tipui trūksta icode Encode arba Decode išvesties, skanavimo etape pranešama apie klaidą, nurodant tikslų failo kelią.

### JS išvesties struktūra ir komentarų perdavimas

Remiantis [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) statinio kompiliavimo stiliumi, front-end kodo generavimas įgyvendintas grynuoju Rust be jokios priklausomybės nuo host Node ar Bun vykdomosios aplinkos:

- Struktūros ir tuplai išlaiko kompaktišką pozicinių masyvų atstovavimą; kompiliavimo metu pakartotinai naudojami vietiniai kombinatoriai išskiriami į bendrus _e.js ir _d.js; tos pačios laidų signatūros tipai automatiškai reeksportuojami pakartotiniam naudojimui, leidžiant pakavimo priemonei esant poreikiui atlikti medžio šakų šalinimą.
- Kiekvienai struktūrai sinchroniškai sugeneruojamas laukų indeksų konstantų objektas, palaikantis tiek masyvo dekonstravimą, tiek laukų prieigą pagal pavadinimą per indeksų konstantas, be jokio objektų apvyniojimo sąnaudų.
- Numeracijos be duomenų generuoja pavadintus sveikųjų skaičių konstantų objektus; numeracijos su duomenimis generuoja diferencijuotas tuplų sąjungas; verslo klaidų numeracijos ir struktūros automatiškai susiejamos su atitinkamo kvietimo klaidų dekoderiu.
- Kiekvienas sąsajos failas importuoja pagrindines kvietimo priemones iš ./_.js ir automatiškai susieja funkcijos ID, įvesties koduotoją, išvesties dekoderį bei klaidų dekoderį.
- Be to, ji synchroniškai generuoja visus .d.ts deklaracijos failus, naudodama TypeScript vardinus tupelius, kad išsaugotų visus laukų pavadinimus, laukų indeksų konstantų tipus ir enumeracijų variantų apibrėžimus.
- Išskiria dokumentavimo komentarus iš Rust šaltinio ir automatiškai perduoda juos funkcijoms, parametrams, struktūroms, laukams bei enumeracijų variantams sugeneruotuose .js ir .d.ts failuose.

## Frontend ergonomika

### Paleidimo konfigūracija

Frontend paleidimo modulis ./_.js eksportuoja State, StatusError ir šiuos aplinkos konfigūracijos kabliukus:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Nustatykite API bazinį adresą arba maršruto prefiksą
setBase('/api')

// Pasirinktinai: pritaikykite partijos ribą (numatytoji: iki 64 elementų ir 256 KiB per partiją).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Užregistruokite asinchroninę CAPTCHA iššokančio lango logiką; kiekvienas sužadinimas ją vykdo atskirai, be sujungimo
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Užregistruokite globalų statuso kodo kabliuką; grąžinamąją reikšmę galima naudoti norint atsiregistruoti.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Verslo skambučiai ir automatinis partijavimas

Sugeneruotos frontend funkcijos veikia taip pat kaip įprastos asinchroninės funkcijos; paleidimas išlaiko laukiančių užklausų eilę kiekvienam maršrutui ir palaiko signalo bei antraščių perdavimą per neprivalomą galinį parametrą:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Skambučiai į tą patį maršrutą per tą patį įvykių ciklą automatiškai sujungiami į vieną PUT per mikroužduotis
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Laukus galima pasiekti naudojant destruktuvinį priskyrimą arba struktūros indekso konstantas, be papildomų apvalkalų objektų
const [uid, name] = user
console.log(uid, name, user[User.name])

// Stipriai tipizuotos verslo klaidos automatiškai dekoduojamos ir tada išmetamos
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Neteisingas slaptažodis')
  }
}

// Serverio srauto stūmimai grąžina AsyncIterable ir palaiko aktyvų atšaukimą per AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Partijavimo ir tiesioginio siuntimo taisyklės:

- Vieno elemento skambučiai tame pačiame maršrute įtraukiami į eilę, o pirmajam elementui suplanuojama mikroužduotis, kad eilė būtų ištuštinta vienu kartu; kai eilės elementų skaičius arba koduotų baitų kiekis pasiekia ribą, partija išsiunčiama iškart.
- Pakartotiniai skambučiai, nešantys captcha antraštę c, per didelės apkrovos, viršijančios vieno paketo baitų slenkstį, ir serverio pusėje vykdomi srauto skambučiai automatiškai apeina paketų eilę ir atlieka nepriklausomas PUT užklausas, užkertant kelią priekinio galūnės atšaukimo srauto užklausai netyčia nutraukti trumpus skambučius tame pačiame pakete.

## Dinaminė sertifikatų talpykla

Kelių domenų TLS ir QUIC scenarijuose teikia sertifikatų įkėlinimo sutartį ir vieno branduolio be užrakto talpyklą:

- Atskirtas saugojimo pritaikymas: hio_cert_trait::CertLoader nereikalauja Send ribos, todėl pagrindinis sluoksnis gali tiesiogiai laikyti gijos lokalų ryšių baseiną; load priima neprivalomą SNI (grąžina CertScope::Default, kai SNI nėra) ir palaiko Exact bei Wildcard apimtis.
- Vienalaikis sujungimas ir išstūmimas: hio_cert::CertStore bendrinamas per branduolį skirtu Rc; vienalaikiai šaltieji to paties domeno įkėlinimai sujungiami į vieną viršutinio sluoksnio užklausą su laiko ribos valdymu; palaiko S3-FIFO ir LRU išstūmimo politikas, neigiamą talpinimą tuštoms reikšmėms ir klaidoms bei fono periodinį valymą.
- Saugus galiojimo pabaigos pašalinimas: aptikus pasibaigusį sertifikatą, į CertLoader::remove perduodamas ExpiredCert, turintis lapelio sertifikato SHA-256 pirštų atspaudį, užkertant kelią netyčiniam naujai išduoto sertifikato ištrynimui viena metu atnaujinant.
- Kelių protokolų pakartotinis naudojimas: tas pats CertStore generuoja ir talpina TCP ir QUIC serverio konfigūracijas per resolve_tcp ir resolve_quic pagal konfigūruotus ALPN sąrašus, įgyvendindamas SniResolve sąsają tiesioginei integracijai su TLS derybėmis.

## Grakštus išjungimas ir be pertraukos paleidimas iš naujo

### Išjungimo signalai ir ryšių ištuštinimas

Serveris stebi pertraukos ir baigimo signalus per hio_signal::ShutdownFlag (Server::with_shutdown_flag arba fasado Server::with_ctrl_c):

- Gavus signalą, nedelsiant nutraukti naujų ryšių priėmimą, pabudinti ir uždaryti neveiklius ilgalaikius ryšius; tuo pat metu siųsti GOAWAY kadrus aktyviems HTTP/2 ir HTTP/3 ryšiams, pranešant klientams migruoti.
- Laukti, kol vykstančios užklausos ir aktyvūs srautai natūraliai baigsis per drain_timeout langą, tada grakščiai atgauti likusius ryšius ir laiko ribą pasiekus baigti procesą.

### Linux karšto paleidimo iš naujo ir systemd integracija

Skirta Linux kiekvieno branduolio nepriklausomos įvykių kilpos architektūrai, hio_restart ir hio_quic_dcid dirba kartu siekdami karšto paleidimo iš naujo be vieno paketo praradimo:

- Branduolio lygio srauto skirstymas ir TCP migracija: kiekvienas darbinis branduolys klausosi uosto per SO_REUSEPORT; Linux sistemoje KernelRouter sukuria bendrą žemėlapį ir prijungia BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Kai naujas egzempliorius paruoštas, aktyvioji karta (active_gen) perjungiama, kad nauji ryšiai būtų nukreipiami į naują procesą, o net.ipv4.tcp_migrate_req perkelia rankos paspaudimo ryšius, kurių dar nepriėmė accept.
- DCID pagrįstas QUIC maršrutizavimas: QUIC serveris koduoja magišką versiją, kartos numerį ir darbinio branduolio ID į tikslinio ryšio identifikatorių DcidRoute. Atnaujinimo langą eBPF programa ilgų antraščių rankos paspaudimo paketus nukreipia į naują kartą, o trumpų antraščių duomenų paketus, nešančius seną kartą, grąžina atitinkamam senojo proceso branduoliui, kuris bendradarbiauja išleisdamas HTTP/3 GOAWAY, kad nurodytų klientui migraciją.
- systemd koordinavimo srautas: paslaugos vienetas naudoja Type=notify režimą; SdNotify praneša systemd apie Ready, Reloading ir Stopping būsenas, o prieš pranešdamas senajam egzemplioriui nustoti priimti naujus ryšius, perduoda BPF žemėlapio failo deskriptorių per Unix domeno lizdą.
- Plėtros mašinos ir ribotos aplinkos atsarginis variantas: macOS sistemoje arba aplinkose, kuriose trūksta CAP_BPF / CAP_NET_ADMIN privilegijų, sistema automatiškai pereina prie klausymosi failo deskriptoriaus perdavimo per Unix domeno lizdą SCM_RIGHTS (handoff_listener) ir kartu su GOAWAY užbaigia ryšių ištuštinimą.

## Šios darbo aplinkos kūrimas

Krepšeliai priklauso nuo vykdymo aplinkos per `path` reikalavimą šalia registro `version`, todėl [hio](https://atomgit.com/net3/hio) išsitraukimas turi būti šalia šio saugyklos. `cargo publish` pašalina kelią ir išlaiko versijos reikalavimą, todėl vietinis išdėstymas nekeičia leidybos.
