# hio_api

Enoten okvir za HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamično predpomnjenje certifikatov in pretakanje s paketno obdelavo, zgrajen na asinkronem delovnem okolju hio z lokalnimi vlakni ter na stolpcnem binarnem kodeku [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Vsi zahtevki RPC enotno uporabljajo metodo PUT; vhodni podatki, izhodni podatki in poslovne napake so kodirani z icode. En sam zahtevek podpira multipleksirane sočasne klice in strežniško pretakanje s pošiljanjem, medtem ko se inkrementalni naštetek in modul za klicanje na strani brskalnika samodejno ustvarita s skeniranjem, ki temelji izključno na konvencijah in ne uporablja makrov.

## Cilji zasnove

- Enoten večprotokolarni strežnik: HTTP/1.1 je na voljo privzeto, TLS, HTTP/2 (s povsem lastnim QUIC-om) in HTTP/3 pa se omogočajo po potrebi prek funkcionalnosti ter izpostavljajo dosledno abstrakcijo usmerjanja in odzivov s pretakanjem.
- Arhitektura brez zaklepanja z lokalnimi vlakni: podeduje hiojev model ekskluzivnih zank dogodkov za vsako jedro; kritične poti ne vključujejo zaklepanja med jedri, atomskih operacij ali dinamičnega razreševanja prek škatel, veriga vmesne programske opreme pa se monomorfizira že med prevajanjem.
- Skupinska paketna obdelava in multipleksirano pretakanje: omogoča priklop neodvisne vmesne programske opreme na poti. Sočasne klice na isto pot združi v en sam zahtevek PUT; strežnik jih izvede sočasno in jih pošlje nazaj v vrstnem redu končanja prek eksplicitnega pretakanja z okvirji, obenem pa podpira tudi neprekinjena strežniška pošiljanja za en sam klic.
- Mejni mehanizem zapisne glave: generator kode med prevajanjem skenira signat ure vmesnikov v iskanju SetCookie ali SetHeader in ustvari RpcHandler::writes_head. Strežnik odloži pošiljanje odzivnih glav, dokler se ne zaključijo vsi klici zapisne glave, nato pa glave združi in nadaljuje pretakanje izhodnih podatkov.
- Dinamično predpomnjenje certifikatov brez zaklepanja na enem jedru: certifikate naloži po potrebi glede na SNI in združi sočasne zahtevke; podpira skupno rabo z divjimi znaki ter povratne klice ob poteku veljavnosti. Enaka instanca predpomnilnika ustvari ustrezni strežniški konfiguraciji za TCP in QUIC glede na ALPN.
- Ustvarjanje kode zgolj po konvencijah, brez makrov: uporablja razčlenjevanje Rustove sintakse za skeniranje konvencijskega imenika in javnih asinhronih funkcij ter inkrementalno vzdržuje naštetke funkcij s ID-ji, ki se nikoli ne ponovijo, skupaj z razpošiljalcem; po potrebi ustvari tudi drevesno obrezljive module JS in polne deklaracije tipov, usklajene z [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Gladko samodejno združevanje v sklope in ponovni poskus CAPTCHA: brskalniški delovni čas samodejno združuje mikronaloge po poteh; strežniški klici s pretakanjem se pošiljajo neodvisno in podpirajo preklic. Ko se sproži koda stanja CAPTCHA, sklopi se ne združijo — vsak klic se poskusi ponoviti ločeno, poverilnice pa se vrnejo prek zahtevkovnih glav.
- Ponovni zagon brez prekinitev in urejeno izklopno dejanje: integrira signal ShutdownFlag za postopno zaključevanje ter zagotavlja ponovni zagon brez izgube paketov na sistemu Linux v sodelovanju s sistemom systemd, vključno s prenosom TCP in usmerjanjem QUIC na ravni jedra na podlagi kode DCID.

## Postavitev modulov

Ta delovni prostor vsebuje zgolj nadrejeno zbirko RPC:

- core (hio_api_core): jedro za pretakanje in obdelavo v sklopih na podlagi icode, ki opredeljuje eksplicitno okvirjanje odzivov, kode stanja State, zahtevkovno okolje Ctx in dostop do lastnosti, predpomnjenje izvlečkov na sklop, oviro za začetek pisanja RpcHandler::writes_head ter StreamTx.
- cookie (hio_api_cookie): vmesna programska oprema za piškotke naprav in izvlečnik DeviceId; en sam piškotek i Cookie nosi identifikator določene dolžine in datum izdaje.
- captcha (hio_api_captcha): izvlečnik poverilnic za ponovni poskus CAPTCHA, ki dekodira neobloženo vrednost base64url v glavi c.
- gen (hio_api_gen / hio-api-gen): orodje CLI za skeniranje sintakse Rusta in generiranje kode, ki argumente razčlenjuje prek clap_args ter ustvari postopoma stabilni enumeracijski tip Func, strežniški razpršilnik, module kodekov za sprednjo stran in deklaracije tipov.
- js: brskalniški delovni čas _.js, ki zagotavlja samodejno združevalno čakalno vrsto sklopov na podlagi mikronalogov, razčlenjevanje okvirjev pretakanja, neodvisen ponovni poskus CAPTCHA in vpetja za kode stanja.

## Ergonomija zalednega dela

### Določanje vmesnika zgolj s konvencijami, brez makrov

V skladu s konvencijami imenikov [hpc](https://github.com/i18n-site/hpc) se javni podmoduli pod korenom preiskajo in ustrezajo skupinam poti; javne asinhrone funkcije v podmodulu se neposredno izpostavijo kot vmesniki, ne da bi bilo treba poslovnim funkcijam dodati oznak proceduralnih makrov.

Na primer je preslikava imenikov naslednja:

- pub mod pub_api v api/mod.rs se izpostavi kot usmerjevalni modul gen::pub_api
- pub async fn signin v api/auth.rs se izpostavi kot vmesnik v tej skupini.

Med razčlenjevanjem sintakse se parametri samodejno razvrstijo po tipih:

- Okvirni primitivi in ročaji, vključno z &Ctx, SetCookie, SetHeader in StreamTx, niso vključeni v seznam parametrov sprednje strani.
- Ekstraktorji so enotno deklarirani prek Ext, npr. Ext(user): Ext<AuthUser>; poslovne vrste uporabljajo polne poti, npr. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, ki jih samodejno izvleče strežniški kontekst.
- Vsi preostali parametri se v vrstnem redu deklaracije preslikajo v argumente klica sprednjega dela, celotno sporočilo pa se prenese kot icode.

Primer poslovne funkcije:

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

// Enarni klic: drugega generičnega parametra ne vključujte, če ni potrebna lastna vrsta napak.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Lastni ekstraktorji in strogo tipizirane poslovne napake.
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

// Vmesnik za predhodni zapis: v generiranem writes_head je označeno z true, ko podpis vključuje SetCookie ali SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Vrne kodo stanja CAPTCHA z neobveznim korpusom izziva.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Poslovne napake se prek ? samodejno pretvorijo v strogo tipizirane okvire napak.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Strežniško pretočno pošiljanje: prek StreamTx nenehno izdajajte vnose.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Ko se odjemalec odklopi, send vrne napako; takoj končajte in sprostite nadrejeno nalogo.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorji in predpomnjenje znotraj serije

Hkratni klici v isti seriji delijo zahtevkovni kontekst Ctx. Ko lastni ekstraktor implementira Extract, se v okviru te serije predpomni po TypeId v niti lokalnem kontekstu, kar preprečuje, da bi več hkratnih podklicov odveč preverjalo prijavno stanje ali podatkovno zbirko.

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
      // Neposredno prekini trenutni podklic s statusno kodo ogrodja.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Zapora za pošiljanje glave in sočasno izvajanje

Glave odgovora HTTP je treba poslati pred prvim delom telesa; sicer strežnik ne more več izdati Set-Cookie.

Generator kode ustvari RpcHandler::writes_head(&self, func_id: u32) -> bool na podlagi podpisov poslovnih funkcij; strežnik preklopi način izpisa glede na to, ali paket vsebuje klice za pisanje glave:

- Za običajen paket brez vmesnikov za pisanje glave najzunanjejši vmesnik takoj izprazni glave odgovora HTTP, ko jih zapiše; podklici se izvajajo sočasno in okvirje vrnejo po vrstnem redu končanja.
- Ko paket vsebuje vmesnike za pisanje glave, se vsi podklici še vedno zaženejo sočasno, vendar izpraznitev glav odgovora HTTP odloži, dokler se ne konča vsak klic za pisanje glave; okvirji iz prej končanih običajnih klicev se shranijo v pomnilniški predpomnilnik. Ko se zadnji klic za pisanje glave konča ali predčasno prekine, se glave odgovora združijo in takoj pošljejo, predpomnilnik se izprazni, nato pa se nadaljuje neposredni pretočni izpis.

### Usmerjanje, vmesniki in zagon

Usmerjanje uporablja na verigah temelječe splošno sestavljanje in podpira soobstoj običajnih poti HTTP in zgruženih poti za paketno obdelavo; vse poti in vmesniki se med prevajanjem monomorfizirajo brez dodatnih stroškov dinamičnega razpošiljanja. Sloji se od notranjega proti zunanjemu ovijajo po vrstnem redu registracije; pozneje registrirani sloji so na zunanji strani in zahteve prejmejo prvi.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Javna skupina: namesti vmesnik piškotka za identifikator naprave
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Skupina za preverjanje pristnosti: po želji priloži neodvisne vmesnike, preden se pot združi z glavno potjo
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Običajna pot HTTP.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Skupni zunanji vmesniki.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Piškotki naprav med različnimi izvori zahtevajo izrecno omogočanje poverilnic
        .with_credential(true)
        // Glava za ponovni poskus CAPTCHA zahteva izrecno dodajanje na seznam dovoljenih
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

Osnovni hio_srv::Server zagotavlja gonilniku izrecno dostopni točki vstopa Server::on(core, addr) in Server::with_listener(listener); kadar je omogočena značilnost h3, with_alt_svc in serve_h3(app, h3_cfg) omogočata sočasno strežbo protokolov HTTP/1.1, HTTP/2 in HTTP/3 na istem vratu, pri čemer se delita enako usmerjanje, vmesni programi in zastavica za prekinitev.

### Vmesni programi in pripomočki za zahteve

Izluščeno iz [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) in [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) v niti lokalne vmesne programe in izvlečevalce. Piškotke naprav zagotavlja `hio_api_cookie`, splošni nameni vmesni programi za HTTP pa `hio_srv_mw`, poverilnice za CAPTCHA pa `hio_api_captcha`:

- CookieI: uporablja en sam piškotek i, katerega vrednost je identifikator naprave v obliki šestnajsti bajtov skupaj s fiksnim štiriznamčnim datumom izdaje; če piškotek manjka ali je nepravilno oblikovan, se ustvarijo naključni bajti, ki se oddajo v kodiranju base64url, z lastnostmi HttpOnly, Secure, Path=/, Partitioned in največ štiristo-dnevno roko trajanja.
- Samodejno obnavljanje: kadar datum izdaje preseže privzeti interval obnavljanja ~12 dni ali je v prihodnosti, se isti i znova izda z posodobljenim datumom izdaje; za zahteve znotraj tega intervala se ne zapiše nobena glava odziva. Vmesni strežniki na robu omrežja uporabljajo prvih 22 znakov kot stabilno ključno besedo za usmerjanje.
- Politika domene: privzeto se uporablja CookieDomain::AUTO_TLD, ki iz naslova Host v zahtevi izvleče zadnjo oznako javne končnice (prilagodljiva prek with_tld_level); podprta sta tudi CookieDomain::fixed za določeno fiksno domeno in CookieDomain::HOST_ONLY za omejitev na trenutni Host.
- RealIp: glave proxyja privzeto niso zaupanja vredne; po klicu .trusted() se dejanski naslov odjemalca določi po prednostnem vrstnem redu CF-Connecting-IP, X-Real-IP, X-Forwarded-For, pri čemer se v primeru, da nobena glava ne ustreza ali zaupanje ni omogočeno, uporabi naslov peer povezave.
- CaptchaToken: iz glave za ponovni poskus c prebere poverilnico CAPTCHA v kodiranju base64url in jo vnese v kontekst za preverjanje API-ja.
- Cors: podpira CorsOrigin::Any, CorsOrigin::Echo in CorsOrigin::Fixed; samodejno zajame predhodne zahteve OPTIONS in vrne 204; privzeto je dovoljen samo content-type, glava za captcha pa se doda prek allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: na stopnji vmesne programske opreme preveri omejitev dolžine telesa zahtevka v bajtih in ob prekoračitvi vrne 413 Payload Too Large.
- TraceLog: ko je omogočen ustrezen cilj dnevnika Info, zabeleži metodo, pot, kodo stanja, naslov nasprotnika in trajanje v mikrosekundah za vsak zahtevek.

## Žični protokol in kode stanja

### Okviriranje zahtevkov in odzivov

Metoda zahtevka je fiksna na PUT; telo je en sam klic, kodiran z icode (CallLi):

- id_li: seznam zaporednih številk klicev; zaporedne številke so edinstvene znotraj istega sklopa.
- func_li: seznam ordinalnih vrednosti funkcij iz enumeracije
- arg_li: seznam bajtovnih podatkovnih vsebin, kodiranih z icode, za ustrezne argumente

Odziv vrača HTTP 200 in uporablja eksplicitno okviriranje na podlagi dolžine znotraj HTTP/1.1 Transfer-Encoding: chunked ali pretoka DATA v HTTP/2 in HTTP/3; razčlenjevanje je neodvisno od meja segmentacije na prenosni ravni:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Znotraj istega sklopa se različni call_id-ji vrnejo nazaj v dejanskem vrstnem redu dokončanja; strežniški pretokovni končni točki za isti call_id pošlje več zaporednih okvirjev StreamItem, ki jim sledi okvir StreamEnd ali okvir z napako. Ko je call_id enak 0, to pomeni napako pri okviranju na ravni sklopa, kot so neuspeh razčlenjevanja, preseganje števca ali prekoračitev velikostne omejitve.

### Opredelitve kod stanja

Temeljna predstavitvena vrsta za stanje posameznega klica je u8; ogrodje rezervira naslednje pomene:

- Ok: enarni klic je uspel; podatkovna vsebina so bajti icode povratne vrednosti
- StreamItem: en sam pretokovni podatkovni element; podatkovna vsebina so bajti icode vrste elementa
- StreamEnd: pretok je bil normalno zaključen; podatkovna vsebina je prazna
- Err: vrnjena je bila napaka poslovne ravni; podatkovna vsebina so bajti icode vrste napake končne točke
- Captcha: potrebna je človeška preveritev; podatkovna vsebina so neobvezni podatki izziva captcha
- NeedSignin: uporabnik ni prijavljen ali je seja potekla
- NoPermission: nezadostna dovoljenja
- RateLimit: sprožena je bila omejitev hitrosti
- MissFunc: ordinalna vrednost funkcije ni bila najdena ali je bila umaknjena iz uporabe
- ArgsInvalid: neuspeh razčlenjevanja telesa zahtevka, vhodnih argumentov ali glave zahtevka captcha.
- BatchLimit: število klicev ali velikost podatkovne vsebine na sklop je prekoračila omejitev
- Internal: nepričakovana notranja strežniška napaka
- MiddlewareErr: vmesna programska oprema je zahtevek zavrnila ali se ni uspelo izvesti

### Mehanizem ponovnega poskusa Captche

Ko več sočasnih podklicev hkrati sproži Captcho, sprednji del pozivov za Captcho ne združi, temveč za vsak call_id neodvisno pokliče uporabniško registrirano asinhrono funkcijo za Captcho, nato pa neposredno na strežnik pošlje eno samo zahtevo PUT, ki v glavi HTTP zahteve `c` prenaša poverilnico v obliki base64url.

## Generiranje kode in inkrementalni razvoj

### Skeniranje in argumenti CLI

Orodje CLI s pomočjo clap_args analizira argumente ter skenira javne module in funkcije pod določeno izvorno mapo:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Pozicijski argument: pot do izvorne mape Rustovega API-ja (ki vsebuje mod.rs ali lib.rs).
- --rs: Izhodna mapa za generirane Rustove naštete tipove, povezave poti in razporejalec
- --js: Izhodna mapa za generirane sprednje kodeke, funkcije končnih točk in deklaracije tipov
- --runtime: Pot uvoza sprednjega časa izvrševanja v generirani kodi; privzeto je ./_.js
- --icode-pkg: Ime paketa za uvoz osnovnega časa izvrševanja icode v generirani kodi; privzeto je @i18n.site/icode.
- --bigint-type: preslika določeno vzdevko tipa v kodek BigInt (u64n ali i64n); podpira vrednosti, ločene z vejicami, ali večkratne zastavice.

### Generiranje inkrementalno stabilnih nateženih tipov in argumentnih struktur

Vsako skeniranje najprej prebere obstoječe generirane datoteke in uskladi številčenje glede na polno ime funkcije; nove funkcije prejmejo naslednje zaporedno številko, izbrisane funkcije ohranijo svojo številko kot pripisni vmesnik, ki se nikoli ne ponovno uporabi, obnovljena funkcija z istim imenom pa še naprej uporablja svojo prvotno številko, s čimer se zagotovi združljivost protokola med različicami med postopnimi izdajami in hitrimi ponovnimi zagoni:

```rust
// NE SPREMINJAJ, GENERIRANO Z hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Za argumente poslovnih funkcij (razen parametrov ogrodja) se samodejno uporabljajo naslednja pravila:

- Če ni poslovnih argumentov: neposredno pošlji prazno vsebino; struktura se ne generira.
- En sam poslovni argument, ki je že prilagojena struktura: to strukturo neposredno ponovno uporabi.
- Enojni skalarji, vsebniki ali vhodni parametri nateženih tipov ter funkcije z več parametri v generirani datoteki samodejno sestavijo skrito vhodno strukturo, ki nosi končne pripise metapodatkov icode, kar omogoča preprosto dodajanje neobveznih parametrov na konec pozneje, ne da bi bila ogrožena združljivost s starimi odjemalci.
- Če poslovna funkcija sprejema argumente v obliki &str ali &[u8], generirana struktura argumentov samodejno nosi parametre življenjske dobe in najme iz odboja zahteve s dekodiranjem brez kopiranja; končni zaporedni Option parametri so samodejno opremljeni s icode oznakami privorodnih vrednosti.

### Sledenje dosegljivosti tipov in validacija

Skeniralec se zače s korenškimi tipi vmesnika, ki jih razkriva vsaka pot, in sledi navzdol skozi argumente, vračane vrednosti, elemente StreamTx in poslovne napake, da sledi po meri strukturam, enumom in pseudonimom tipov, sklicovanim čez module in delovno okolje:

- Generirani so samo tipi, ki so dejansko dostopni iz vmesnika; notranje zasebne podatkovne strukture niso izpostavljene klientu.
- Splošne strukture se monomorfizirajo glede na tipe argumentov vmesnika; pseudonimi tipov se pregledno razrešujejo.
- Atributi za preskip na ravni polj in privorodni konstanti so usklajeni; če privorodna vrednost vsebuje zapleten izraz, ki ga ni mogoče statično izračunati, se poroča napaka ob skeniranju.
- Za celoštevilske tipe, ki zahtevajo polno 64-bitno natančnost, --bigint-type preslika določen pseudonim na BigInt kodek, da se prepreči izguba natančnosti zaradi dvojne natančnosti plavajočih vej v brskalnikih.
- Če dosegljivemu lastniškemu tipu manjka derive icode Encode ali Decode, faza skeniranja prijavi napako z natančno potjo do datoteke.

### Struktura JS artefakta in prehod komentarjev

V skladu s slogom statičnega kompajliranja iz [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) je generiranje kode za sprednji del izvedeno v čistem Rustu, brez odvisnosti od gostiteljskega okolja izvajanja Node ali Bun:

- Strukture in tuple ohranjajo svojo kompaktno reprezentacijo pozicijskih polj; v času kompajliranja se ponovno uporabljani izvorni kombinatorji izluščajo v skupni datoteki _e.js in _d.js; tipi z enako signaturo na vodilu se samodejno ponovno izvažajo za ponovno uporabo, kar omogoča bundlerju izvajanje tree-shakinga po potrebi.
- Za vsako strukturo se sinhronizirano ustvari objekt s konstantami indeksov polj, ki podpira tako razčlenjevanje polj kot dostop do polj po imenu prek konstant indeksov, brez preobremenitve zaradi objektiviranja.
- Enumeracije brez vsebnika ustvarjajo imenovane cele številčne konstantne objekte; enumeracije z vsebnikom ustvarjajo diskriminirane unije tuplejev; poslovne enumeracije in strukture napak se samodejno povežejo z dekoderjem napak ustreznega klica.
- Vsaka datoteka vmesnika uvozi osnovne primitive za klicanje iz ./_.js ter samodejno poveže ID funkcije, kodiralec vhodnih podatkov, dekoder izhodnih podatkov in dekoder napak.
- Prav tako sinhrono ustvarja popolne datoteke z deklaracijami .d.ts, pri čemer uporablja imenovane tuple jezika TypeScript za ohranitev vseh imen polj, konstantnih tipov indeksov polj in definicij različic enumeracij.
- Izvleče dokumentacijske komentarje iz izvorne kode v Rustu in jih samodejno prenese v funkcije, parametre, strukture, polja in različice enumeracij v ustvarjenih datotekah .js in .d.ts.

## Ergonomija sprednjega dela

### Konfiguracija runtimea

Runtime sprednjega dela ./_.js izvaža State, StatusError in naslednje vtiče za konfiguracijo okolja:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Nastavite osnovni naslov API-ja ali predpono poti
setBase('/api')

// Izbirno: prilagodite omejitev serije (privzeto: do 64 elementov in 256 KiB na serijo).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registrirajte asinhrono logiko pojavnega okna CAPTCHA; vsak sprožilec jo pokliče ločeno, brez združevanja
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registrirajte globalni vtič za kodo stanja; povratna vrednost omogoča preklic naročnine.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Poslovni klici in samodejno serijanje

Ustvarjene funkcije sprednjega dela se obnašajo enako kot običajne asinhrone funkcije; runtime za vsako pot vzdržuje čakalno vrsto in omogoča prenos signala ter glavic prek neobveznega končnega parametra:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Klici isti poti znotraj istega zanka dogodkov se samodejno združijo v en sam ukaz PUT prek mikrozadnj
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Polja je mogoče dostopati z razčlenjevanjem ali konstantami indeksov struktur, brez dodatnih ovito
const [uid, name] = user
console.log(uid, name, user[User.name])

// Močno tipizirane poslovne napake se samodejno razšifrirajo in nato sprožijo
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Povratni tokovi strežniškega pretakanja vrnejo AsyncIterable in podpirajo aktivno preklicanje prek AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Pravila serijanja in neposrednega pošiljanja:

- Enosmerni klici isti poti se dodajo v čakalno vrsto, za prvi element pa se načrtuje mikrozadnja, ki vrsto počisti naenkrat; ko število elementov v vrsti ali število kodiranih bajtov doseže omejitev, se serija pošlje takoj.
- Ponovljeni klici, ki prenašajo glavo captcha c, pretirane naložbe, ki presegajo prag byte za eno partijo, in strežniški streminški klici samodejno obidejo vrsto za partije in izdajo neodvisne zahtevke PUT, s čimer preprečijo, da bi preklic streminske zahteve na prednjem delu nenamerno prekinil kratke klice v isti partiji.

## Dinamični predpomnilnik certifikatov

Za scenarije z več domenami TLS in QUIC ponudi pogodbo za nalaganje certifikatov in enojedrni predpomnilnik brez zaklepov:

- Ločena prilagoditev skladiščenja: hio_cert_trait::CertLoader ne zahteva vezave Send, zato lahko spodnja plast neposredno drži povezavno kopico, vezano na nit; load sprejme nepoobvezen SNI (vrne CertScope::Default, ko SNI ni prisoten) in podpira obseg Exact in Wildcard.
- Hkratno združevanje in izmetavanje: hio_cert::CertStore je deljen prek Rc na jedro; hkratna hladna nalaganja za isto domeno se združijo v eno samostojno pridobitev navzgor s krmiljenjem časa izteka; podpira politike izmetavanja S3-FIFO in LRU, negativno predpomnjenje praznih rezultatov in napak ter ozadjsko redno čiščenje.
- Odstranitev ob izteku: ko se zazna iztekel certifikat, se CertLoader::remove preda ExpiredCert, ki vsebuje SHA-256 odtis listnega certifikata, s čimer se prepreči nenamerno izbris novo izdanega certifikata ob hkratni obnovi.
- Ponovna uporaba med protokoli: isti CertStore generira in predpomni strežniške konfiguracije TCP in QUIC prek resolve_tcp in resolve_quic skladno s konfiguriranimi seznami ALPN ter implementira vmesnik SniResolve za neposredno integracijo z protokolskim posvetovanjem TLS.

## Občutljivo izklopi in ponovni zagoni brez prekinitve

### Signali izklopa in praznjenje povezav

Strežnik spremlja signale prekinitev in končanja prek hio_signal::ShutdownFlag (Server::with_shutdown_flag ali fašada Server::with_ctrl_c):

- Ob prejemu signala takoj preneha sprejemati nove povezave, zbudi in zapre leni dolgožive povezave; hkrati pošlje okvire GOAWAY aktivnim povezavam HTTP/2 in HTTP/3, da obvesti odjemalce o selitvi.
- Počakati, da hkrati obdelovane zahtevke in aktivni tokovi naravno dokončajo v oknu drain_timeout, nato pa občutljivo rešiti preostale povezave in ob izteku časa končati proces.

### Vroči ponovni zagon v Linuxu in integracija s systemd

Za arhitekturo neodvisnih dogodkovih zank na jedro v Linuxu hio_restart in hio_quic_dcid skupaj omogočata vroči ponovni zagon brez izgube paketov:

- Razdelitev prometa na ravni jedra in migracija TCP: vsako jedro delavca posluša na port prek SO_REUSEPORT; na Linuxu KernelRouter ustvari skupno mapo in pripne BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Ko je nova instanca pripravljena, se aktivna generacija active_gen preklopi, da se nove povezave usmerjajo v novi proces, medtem ko net.ipv4.tcp_migrate_req migrira povezave v fazi ročanja, ki jih še ni prevzel accept.
- Usmerjanje QUIC na podlagi DCID: strežnik QUIC v ciljni identifikator povezave DcidRoute kodira čarobno različico, številko generacije in ID jedra delavca. Med oknom za nadgradnjo eBPF program usmeri pakete ročaja s podaljšano glavo v novo generacijo, pakete podatkov s krajšo glavo, ki nosijo staro generacijo, pa nazaj na ustrezno jedro starega procesa, ki sodeluje z izdajo HTTP/3 GOAWAY za usmerjanje migracije str
- tok usklajevanja z systemd: enota storitve uporablja način Type=notify; SdNotify javlja stanja Ready, Reloading in Stopping v systemd in prek Unixovega domenskega vrata preda opisnik datoteke BPF zemljevida, preden obvesti staro instanco o izpraznjevanju.
- Rezervni mehanizem za razvojni računalnik in omejeno okolje: na macOS ali v okoljih brez pooblaščenj CAP_BPF / CAP_NET_ADMIN sistem samodejno preide na predajo poslušajočega opisnika datoteke prek Unixovega domenskega vrata SCM_RIGHTS (handoff_listener) in zaključi izpraznjevanje povezav v kombinaciji z GOAWAY.

## Gradnja tega delovnega prostora

Crates so odvisni od izvršilnega okolja prek zahteve `path` poleg registrskega `version`, zato mora biti kopija [hio](https://atomgit.com/net3/hio) tik ob tem repozitoriju. `cargo publish` odvrže pot in ohrani zahtevo po različici, zato lokalna postavitev ne spremeni izdaje.
