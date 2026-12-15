# hio_api

Ühtne HTTP (HTTP/1.1, HTTP/2, HTTP/3), dünaamilise sertifikaatide vahemälumärgi ja voogedastusega partii-töötluse raamistik, mis on ehitatud hio traadilokaliseeritud asünkroonse runtime'i ja [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) veergbinäärikodeeri alusel.

Kõik RPC-päringud kasutavad ühtlaselt meetodit PUT; sisendid, väljundid ja äriavigad kodeeritakse kõik icode'iga. Üks päring toetab multiplekseeritud samaaegseid kutseid ja serveripoolset voogedastusega edastamist, ning järkjärguline loend ja brauseripoolne kutsemoodul genereeritakse automaatselt puhtalt konventsioonipõhise, nullmakro skaneerimise teel.

## Disainieesmärgid

- Ühtne mitmeprotokolliline server: HTTP/1.1 on vaikimisi saadaval, samal ajal kui TLS, HTTP/2 (täielikult omaloodud QUIC) ja HTTP/3 aktiveeritakse vajadusel funktsioonide kaudu, pakkudes järjepidevat marsuutimise ja voogedastuse vastuse abstraktsiooni.
- Traadipõhine lukustamata arhitektuur: pärib hio' eranditult tuuma-eristatud sündmuse-loopi mudeli; kuumad teed ei sisalda tuumadevahelisi lukke, aatomilisi operatsioone ega dünaamilise lähetuse kastistamist ning vahetarkvara ahel on kompilatsiooni ajal monomorfiseeritud.
- Grupidatud partii töötlemine ja multiplexitud voogedastus: toetab sõltumatute vahetarkvara komponentide paigaldamist marsruutidele. Sama marsruudi samaaegsed kõned pakitakse ühte PUT-i; server täidab neid samaaegselt ja saadab vastused tagasi lõpetamise järjekorras selgelt raamistatud voogedastuse kaudu, toetades samuti pidevaid serveripoolseid tõukeid ühe kõne jaoks.
- Kirjutamise peade barjäärimehhanism: koodigeneraator skaneerib kompilatsiooni ajal liidese signatuure SetCookie või SetHeader jaoks ja genereerib RpcHandler::writes_head. Server viivitab vastuse pealkirjade saatmist kuni kõik kirjutamise pead on lõpetatud, seejärel ühendab pealkirjad ja jätkab voogedastuse väljundit.
- Ühetuuma lukustamata dünaamiline sertifikaadi vahemälu: laaditakse vajaduse korral SNI põhjal ja koondab samaaegseid päringuid, toetab wildcard jagamist ja aegumise tagasisidet. Sama vahemälu instants genereerib vastavalt TCP ja QUIC serveri konfiguratsioonid ALPN põhjal.
- Puhtalt konventsioonil põhinev null-makro koodigeneratsioon: kasutab Rusti süntaksitöötlust konventsioonide kataloogi ja avalike async-funktsioonide skaneerimiseks, säilitades järk-järgult funktsioonide loetelu kunagi mitte kasutatud ID-dega ja dispetšeriga ning genereerides vajaduse korral puu-kaetavaid JS-mooduleid ja täielikke tüübi deklaratsioone, mis vastavad [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Sujuv automaatne partiidena töötlemine ja CAPTCHA taaskatse: brauseri käituskeskkond koondab mikrotööd marsruudi kaupa automaatselt partiidena; serveripoolsed voogedastuskõned saadetakse eraldi ja toetavad tühistamist. Kui CAPTCHA olekukood aktiveeritakse, ei ühendata hüpikaknaid – iga kõnet proovitakse eraldi uuesti, tuvastusandmed tagastatakse päringu päisede kaudu.
- Nullhäirega taaskäivitus ja sujuv väljalülitamine: integreerib tühjendamiseks ShutdownFlag signaali ning pakub Linuxis nullpakettidekaotusega kuumtaaskäivituse protsessi koostöös systemd-ga, hõlmates TCP migreerimist ja kernelitasandi QUIC-routimist DCID-kodeeringu põhjal.

## Moodulite paigutus

See tööruum sisaldab ainult kõrgema taseme RPC-pakkit:

- core (hio_api_core): icode-põhine voogedastuse partiidena töötlemise tuum, mis määratleb selge vastuste raamistiku, State olekukoodid, Ctx päringukonteksti ja omaduste juurdepääsu, iga partii eraldi kaevuri vahemälu, RpcHandler::writes_head kirjutamistõkke ning StreamTx.
- cookie (hio_api_cookie): seadmeküpsise vahetarkvara ja DeviceId-kaevur; üks i Cookie kannab fikseeritud pikkusega identifikaatorit ja väljastamise kuupäeva.
- captcha (hio_api_captcha): CAPTCHA taaskatse tuvastusandmete kaevur, mis dekodeerib c päises oleva täiendamata base64url-i.
- gen (hio_api_gen / hio-api-gen): Rusti süntaksit skaneeriv ja koodi genereeriv CLI-tööriist, mis analüüsib argumendid clap_args abil ning toodab järk-järgult stabiilse Func-liite, serveripoolse hajutaja, esiplaani kodeerimismoodulid ja tüübideklaratsioonid.
- js: brauseripoolne käituskeskkond _.js, mis pakub mikrotöödel põhinevat automaatselt ühendavat partii järjekorda, voogedastusraamide analüüsi, sõltumatut CAPTCHA taaskatset ja olekukoodide sissetõmbeid.

## Tagaplaani ergonoomika

### Puhtalt konventsioonipõhine, makrode vaba liidese määratlemine

Järgides [hpc](https://github.com/i18n-site/hpc) kataloogikonventsioone, skaneeritakse juurkataloogi avalikud alamoodulid, mis vastavad marsruudirühmadele; alamooduli avalikud async-funktsioonid avaldatakse otse liidestena, ilma et ärifunktsioonidel oleks vaja protseduuriliste makrode annotatsioone.

Näiteks on kataloogide vastavus järgmine:

- api/mod.rs failis olev pub mod pub_api avaldatakse marsruudimismoodulina gen::pub_api
- api/auth.rs failis olev pub async fn signin avaldatakse selle rühma all oleva liidena.

Parameetrid klassifitseeritakse süntaksianalüüsi käigus automaatselt tüübi järgi:

- Raamistiku põhitüüpe ja käsitlejaid, sealhulgas &Ctx, SetCookie, SetHeader ja StreamTx, esiplaani parameetrite loendisse ei kaasata.
- Ekstraktorid deklareeritakse ühtlaselt Ext kaudu, nt Ext(user): Ext<AuthUser>; äritüübid kasutavad täielikke teid, nt Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, mida serveri kontekst automaatselt ekstraheerib.
- Kõik ülejäänud parameetrid kaardistatakse frontendi väljakutsel argumendideks deklareerimisjärjekorras, kogu andmepakk edastatakse icode'ina.

Näide ärifunktsioonist:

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

// Üheargumendiline väljakutse: jäta teine üldparameeter ära, kui kohandatud veatüüpi pole vaja.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Kohandatud ekstraktorid ja tugevalt tüüpitud ärivigad.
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

// Kirjutuspea liides: genereeritud writes_head-is märgitud tõeks, kui allkiri sisaldab SetCookie või SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Tagastab CAPTCHA staatuse koodi valikulise väljakutseandmega.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Ärivigad teisendatakse automaatselt tugevalt tüüpitud vigaraamideks ? kaudu.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Serveripoolne voogedastus: saatke kirjeid pidevalt StreamTx kaudu.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Kui klient ühenduse katkestab, tagastab saatmine vea; lõpetage kohe ja vabastage ülemine ülesanne.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorid ja sise-partii vahemälu

Samas kogumis olevad samanaegsed kõned jaguvad taotluskonteksti Ctx. Kui kohandatud ekstraktor rakendab Extract, salvestatakse see TypeId järgi lõimepaigalse vahemällu selles kogumis, vältides mitme samanaegse alamkõne korduvaid sisselogimisoleku või andmebaasi päringuid.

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
      // Katkesta praegune alamkutse otse raamistiku olekukoodiga.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Kirjutuspea barjäär ja konkureeriv täitmine

HTTP vastuse pealkirjad tuleb saata enne esimest kehaosa; vastasel juhul ei saa server enam emiteerida Set-Cookie.

Koodigeneraator toodab RpcHandler::writes_head(&self, func_id: u32) -> bool ärifunktsioonide signatuuride põhjal; server lülitab väljundrežiimi sõltuvalt sellest, kas partie sisaldab kirjutuspea kutsu:

- Tavalise partie korral, mis ei sisalda kirjutuspea liidesi, väljastab kõige välimaim vahendaja HTTP vastuse pealkirjad kohe nende kirjutamise järel; alamkutsed täituvad konkureeritult ja kirjutavad kaadrisid tagasi lõpuleviimise järjekorras.
- Kui partie sisaldab kirjutuspea liidesi, käivituvad kõik alamkutsed endiselt konkureeritult, kuid HTTP vastuse pealkirjade väljastamine lükatakse edasi, kuni kõik kirjutuspea kutsed on lõpetatud; varasemalt lõpetatud tavaliste kutsede kaadrid paigutatakse mälupuhvrisse. Kui viimane kirjutuspea kutse lõpeb või varakult väljub, ühendatakse vastuse pealkirjad ja saadetakse need kohe, puhver tühjendatakse ning otse vooguväljund jätkub.

### Suunamine, vahendajad ja käivitamine

Suunamine kasutab ahelapõhist üldist koostamist, toetades tavaliste HTTP marsruutide ja rühmitatud partii-töötluse marsruutide koosolekut; kõik marsruudid ja vahendajad monomorfiseeritakse kompileerimise ajal ilma dünaamilise suunamise lisakuluta. Kihid mähivad sisekusest väliskusele registreerimise järjekorras; hiljem registreeritud kihid asuvad väljaservas ja saavad päringuid esimesena.

```rust
Kasuta hio::srv::Server;
Kasuta hio_api_captcha::CAPTCHA_HEADER;
Kasuta hio_api_cookie::CookieI;
Kasuta hio_srv::{Response, Router};
Kasuta hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Avalik rühm: paigaldage seadme identifikaatori küpsise vahend
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Autentimisrühm: valikuliselt lisage sõltumatud vahendid enne põhirajale ühendamist
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Tavapärane HTTP rada.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Jagatud välisvahendid.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Ristdomeni seadme küpsised nõuavad, et kredentiaalid oleksid selgesõnaliselt lubatud
        .with_credential(true)
        // CAPTCHA kordkatsu päis nõuab selgesõnalist lubamisnimekirja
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

Aluseks olev hio_srv::Server pakub draiverile selgesõnalisi sisenemispunkte Server::on(core, addr) ja Server::with_listener(listener); kui h3-funktsioon on lubatud, võimaldavad with_alt_svc ja serve_h3(app, h3_cfg) teenindada HTTP/1.1, HTTP/2 ja HTTP/3 sama sadama kaudu korraga, jagades sama marsruutimist, vahetarkvara ja väljalülitamislipikut.

### Vahetarkvara ja päringuutiliidid

Kokku tõmmatud [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) ja [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) põhjal lõimelokaalseks vahetarkvaraks ja väljakaevuriteks. Seadme küpsiseid pakub `hio_api_cookie`, üldotstarbelist HTTP-vahetarkvara `hio_srv_mw` ja CAPTCHA-kredentiaale `hio_api_captcha`:

- CookieI: kasutab ühtainust i-küpsist, mille väärtuseks on kuusteist baiti pikk seadme identifikaator koos kindla neljamärgilise väljastamiskuupäevaga; kui see puudub või on valesti vormistatud, genereeritakse juhuslikud baidid, mida saadetakse base64url-kodeerituna koos atribuutidega HttpOnly, Secure, Path=/, Partitioned ning maksimaalse neljasajapäevase aegumistähtajaga.
- Automaatne uuendamine: kui väljastamiskuupäev ületab vaikimisi ~12-päevast uuendusintervalli või jääb tulevikku, väljastatakse sama i uuesti koos ajakohastatud väljastamiskuupäevaga; intervalli sisse jäävate päringute puhul vastusepäist ei kirjutata. Servaproksid kasutavad esimesi 22 tähemärki stabiilse marsruutimisvõtmena.
- Domeenipoliitika: vaikimisi kasutatakse CookieDomain::AUTO_TLD, mis eraldab päringu Hostist viimase avaliku lõppmärgi (kohandatav with_tld_level abil); toetatud on ka CookieDomain::fixed kindlaksmääratud fikseeritud domeeni jaoks ning CookieDomain::HOST_ONLY, mis piirab ulatust aktuaalse Hostini.
- RealIp: proksipäiseid ei usaldata vaikimisi; pärast .trusted() kutsumist määratakse kliendi tegelik aadress järgmises prioriteedijärjekorras: CF-Connecting-IP, X-Real-IP, X-Forwarded-For ning kui ükski päis ei vasta või usaldus pole lubatud, kasutatakse tagavaraks ühenduse peeri aadressi.
- CaptchaToken: loeb base64url-kodeeritud CAPTCHA-kredentiaali uuestikatsu päisest c ja süstitud selle konteksti API-kontrollimiseks.
- Cors: toetab CorsOrigin::Any, CorsOrigin::Echo ja CorsOrigin::Fixed; blokeerib automaatselt eelnevad OPTIONS eelkontrollipäringud ja tagastab 204; vaikimisi on lubatud ainult content-type ning captcha päise lisatakse allow_header(hio_api_captcha::CAPTCHA_HEADER) kaudu.
- BodyLimit: valideerib taotluse keha baity pikkuse piirang
- TraceLog: kui vastav info-logi sihtmärk on lubatud, registreerib see iga päringu meetodi, tee, olekukoodi, partneri aadressi ja mikrosekundilise kestuse.

## Traadiprotokoll ja olekukoodid

### Päringu ja vastuse raamistus

Päringu meetod on fikseeritud väärtusele PUT; keha on üks icode-kodeeritud CallLi:

- id_li: kõnede järjestusnumbrite loend; järjestusnumbrid on unikaalsed sama partii piires.
- func_li: funktsioonide enum-ordinaalide loend
- arg_li: vastavate argumendide icode-kodeeritud baitide koormate loend

Vastus tagastab HTTP 200, kasutades selget pikkuspõhist raamistust HTTP/1.1 Transfer-Encoding: chunked või HTTP/2 ja HTTP/3 DATA voos; analüüs on sõltumatu transpordikihi segmenteerimispiiridest:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Sama partii piires kirjutatakse erinevad call_id-d tagasi tegeliku lõpetamise järjekorras; serveri poolne voogedastusotsapunkt saadab sama call_id jaoks mitu järjestikust StreamItem-kaadrit, millele järgneb StreamEnd või veakaader. Kui call_id on 0, tähendab see partii tasemel raamistusviga, nagu dekodeerimise ebaõnnestumine, arvu ülevool või suuruse piirang ületatud.

### Olekukoodide määratlused

Aluseline esitus kasutab u8 üksikute kõnede oleku jaoks; raamistik reserveerib järgmised semantika:

- Ok: Üheargumendiline kõne õnnestus; koorm on tagastusväärtuse icode-baidid
- StreamItem: Üks voogedastatud andmeselement; koorm on elemendi tüübi icode-baidid
- StreamEnd: Voogedastus lõppes normaalselt; koorm on tühi
- Err: Ärikihis esinev viga tagastatud; koorm on lõpppunkti veatüübi icode-baidid
- Captcha: Inimene peab tõendama end; koorm on valikuline captcha väljakutse andmed
- NeedSignin: Ei ole sisse logitud või seanss on aegunud
- NoPermission: Piisavalt õigusi puudub
- RateLimit: Kiirusepiirang aktiveeritud
- MissFunc: Funktsiooni ordinaali ei leitud või see on välja lülitatud
- ArgsInvalid: päringu keha, sisendargumendide või captcha päringu päise dekodeerimise ebaõnnestumine.
- BatchLimit: Kõnede arv või koorma suurus partii kohta ületas piirangu
- Internal: Ootamatu sisemine serveriviga
- MiddlewareErr: Vahepealne tarkvara tõrjus või ebaõnnestus täitmises

### Captcha taaskäivituse mehhanism

Kui mitu paralleelset alamkutsu käivitavad samaaegselt Captcha, ei ühenda esiosa captcha-promptid; selle asemel kutsub see iga call_id jaoks iseseisvalt kasutaja registreeritud async captcha funktsiooni ning saadab seejärel ühe PUT-päringu, mis kannab base64url-tunnistust HTTP-päringu pealkirjas `c`, otse serverile.

## Koodi genereerimine ja järkjärguline areng

### Skaneerimine ja CLI argumendid

CLI tööriist analüüsib argumendid läbi clap_args ja skaneerib avalikke mooduleid ning funktsioone määratud lähtekoodi kataloogi all:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Positsionaalne argument: Rust API lähtekoodi kataloogi tee (sisaldab mod.rs või lib.rs).
- --rs: Väljundkataloog genereeritud Rust enumidele, marsruudiseostele ja dispetšerile
- --js: Väljundkataloog genereeritud esiosa kodeksitele, lõpppunkti funktsioonidele ja tüübi deklaratsioonidele
- --runtime: Imporditee esiosa käituskeskkonnale genereeritud koodis; vaikimisi ./_.js
- --icode-pkg: impordipaketi nimi icode põhikäituskeskkonnale genereeritud koodis; vaikimisi @i18n.site/icode.
- --bigint-type: kaardistab määratud tüübi aliasi BigInt kodeksile (u64n või i64n); toetab komaga eraldatud väärtusi või korduvaid lippusid.

### Järkjärgult stabiilsed enumid ja argumendi struktuuride genereerimine

Iga skaneerimise käigus loetakse esmalt olemasolevad genereeritud failid ja kohandatakse nummerdamist funktsiooni täisnime järgi; uued funktsioonid saavad järgmise järjestiknumbri, kustutatud funktsioonid säilitavad oma numbri kommentaarina, mida ei kasutata kunagi uuesti, ning taastatud funktsioon sama nimega jätkab oma algse numbri kasutamist, tagades protokolli ühilduvuse versioonide vahel hallide väljalaskeperioodide ja kiirete taaskäivituste ajal:

```rust
// ÄRA MUUDA, GEN BY hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Äri funktsioonide argumendide (välja arvatud raamistiku parameetrid) puhul rakenduvad automaatselt järgmised reeglid:

- Nulli äriargumenti: saatke tühine koormus otse; struktuuri ei genereerita.
- Üks ainus äriargument, mis on juba kohandatud struktuur: kasutage seda struktuuri otse.
- Üksikud skalaarsed, konteineri või enumi sisendparameetrid, nagu ka mitme parameetriga funktsioonid, sünteesivad automaatselt genereeritavas failis varjatud sisendstruktuuri, mis kannab icode'i metaandmete järelmärke, võimaldades hiljem hõlpsasti lisada valikulisi parameetreid lõppu ilma vanade klientidega ühilduvust rikkumata.
- Kui ärifunktsioon võtab argumendid tüüpidega &str või &[u8], kannab genereeritud argumentide struktuur automaatselt elutsükliparameetreid ja laenab päringupuhvrist nullkopeerimise dekodeerimisega; järjestikused lõppu jäävad Option-parameetrid tähistatakse automaatselt icode vaikimisi väärtuse märgistega.

### Tüüpide kättesaadavuse jälgimine ja valideerimine

Skanner alustab iga marsruudi poolt avaldatud juhtliidese tüüpidest ning jälgib allapoole argumendide, tagastusväärtuste, StreamTx-elementide ja ärivigade kaudu kohandatud struktuure, liite ja tüüpialiasi, mida viidatakse erinevates moodulites ja tööruumis:

- Genereeritakse ainult need tüübid, mis on tegelikult liidesest kättesaadavad; sisemised privaatsed andmestruktuurid ei avaldata frontendile.
- Üldistatud struktuurid monomorfiseeritakse iga liidese tüüpiargumendi järgi; tüüpialiasid lahendatakse läbipaistvalt.
- Väljatasemelised skip- ja const-vaikimisväärtuse atribuudid sünkroonitakse; kui vaikimisväärtus sisaldab keerukat avaldist, mida ei saa staatilisel poolel hinnata, teatatakse skaneerimisaegne viga.
- Täisarvutüüpide puhul, mis nõuavad täielikku 64-bitist täpsust, kaardistab --bigint-type määratud aliasi BigInt-kodekile, et vältida täpsuse kaotust brauseri topelttäpsusega ujukomaarvude tõttu.
- Kui kättesaadaval kohandatud tüübil puudub icode Encode või Decode derive, teatab skaneerimisfaas veast täpse failiteega.

### JS-kunstitoote struktuur ja kommentaaride läbipääs

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) staatilise kompileerimisstiili järgi on frontend-koodi genereerimine rakendatud puhtas Rustis, ilma sõltuvuseta võõrustava Node- või Bun-ajastu suhtes:

- Struktuurid ja tupled säilitavad oma kompaktse positsioonilise massiiviesinduse; kompileerimise ajal eraldatakse korduvalt kasutatavad kohalikud kombinaatorid jagatud failidesse _e.js ja _d.js; sama traadiallkirjaga tüübid reeksportitakse automaatselt taaskasutuseks, võimaldades pakendajal vajadusel puuhakkamist.
- Iga struktuuri jaoks genereeritakse sünkroonis väljade indeksi konstantide objekt, mis toetab nii massiivi destruktureerimist kui ka nimel põhinevat väljade juurdepääsu indeksi konstantide kaudu, ilma objekti ümbritsemise lisakuludeta.
- Andmeteta liited genereerivad nimelisi täisarvulisi konstantide objekte; andmekandvad liited genereerivad diskrimineeritud tupleliite; ärivigade liited ja struktuurid seotakse automaatselt vastava kõne veadekodeerijaga.
- Iga liidese fail impordib põhiväljakutse primitiivid failist ./_.js, seostades automaatselt funktsiooni ID, sisendkodeeri, väljundkodeeri ja veadekodeeri.
- See genereerib sünkroonselt ka täielikke .d.ts deklaratsioonifaile, kasutades TypeScripti nimetatud tuupleid, et säilitada kõik väljanimed, väljaindeksite konstanttüübid ja enum-variantide definitsioonid.
- Ekstraktib dokumentatsioonikommentaarid Rusti lähtekoodist ja edastab need automaatselt funktsioonidele, parameetritele, struktuuridele, väljadele ning enum-variantidele genereeritud .js- ja .d.ts-failides.

## Frontendi ergonoomika

### Kellaaegne konfiguratsioon

Frontendi kellaaegne keskkond ./_.js eksportib State, StatusError ja järgmised keskkonna seadistamise konksud:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Seadista API baasadress või marsruudi eesliide
setBase('/api')

// Valikuline: kohanda partii piirangut (vaikimisi: kuni 64 üksust ja 256 KiB partii kohta).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registreeri asünkroonne CAPTCHA hüpikakna loogika; iga käivitamine kutsub selle eraldi ilma ühendamiseta.
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registreeri ülemaailmne olekukoodi konks; tagastatud väärtust saab kasutada tellimuse tühistamiseks.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Ärikõned ja automaatne partide moodustamine

Generitud frontendi funktsioonid käituvad täpselt samamoodi nagu tavalised asünkroonsed funktsioonid; kellaaegne keskkond hoiab iga marsruudi jaoks ootel järjekorda ja toetab signaali ning päiste edastamist valikulise lõppparameetri kaudu:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Samale marsruudile tehtud kõned sama sündmuse tsükli jooksul ühendatakse automaatselt üheks PUT-ks mikrotööde abil.
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Väljadele pääseb juurde destruktureerimise või struktuuriindeksi konstantide kaudu, ilma täiendavate ümbriseobjektideta.
const [uid, name] = user
console.log(uid, name, user[User.name])

// Tugevalt tüüpitud ärivigad dekodeeritakse automaatselt ja seejärel visatakse.
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Vale parool')
  }
}

// Serveripoolne voogedastus tagastab AsyncIterable ja toetab aktiivset tühistamist AbortSignal kaudu.
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Partide moodustamise ja otse saatmise reeglid:

- Üksikud kõned samale marsruudile lisatakse järjekorda ning esimese elemendi põhjal planeeritakse mikrotöö järjekorra ühekorraliseks tühjendamiseks; kui järjekorra elementide arv või kodeeritud baitide arv jõuab piiranguni, saadetakse partii kohe.
- Korduskutsed, millel on captcha-päis c, ülemõõdulised andmekogumid, mis ületavad ühe partii baidipiiri, ning serveripoolsed voogedastuskutsed mööduvad automaatselt partii järjekorrast ja esitavad sõltumatud PUT-päringud, et vältida, et voogedastuspäringu tühistamine kliendisides lõpetaks juhuslikult lühikesi kutsu sama partii sees.

## Dünaamiline sertifikaatide vahemälu

Mitme domeeni TLS-i ja QUIC-i stsenaariumide puhul pakutakse sertifikaatide laadimise lepingut ja ühetuumalist lukuvaba vahemälu:

- Eraldatud salvestuskohandus: hio_cert_trait::CertLoader ei nõua Send-riivist, seega võib aluskiht otse hoida jutulokaalset ühenduste hulka; load aktsepteerib valikulise SNI (tagastab CertScope::Default, kui SNI puudub) ning toetab Exact ja Wildcard ulatusi.
- Üheaegne ühendumine ja eemaldamine: hio_cert::CertStore jagatakse tuuma-põhise Rc kaudu; sama domeeni üheaegsed külmalaadimised ühendatakse üheks ülemisemaks päringuks ajapiirangu kontrolliga; toetab S3-FIFO ja LRU eemaldamispõhimõtteid, negatiivset vahemällu tühjade tulemuste ja vigade korral ning taustapoolset perioodilist puhastust.
- Expiry-kindel eemaldamine: kui tuvastatakse aegunud sertifikaat, edastatakse CertLoader::remove-le ExpiredCert objekt, mis sisaldab lõppsertifikaadi SHA-256 sõrmejälge, vältides seeläbi juhuslikku hiljuti väljastatud sertifikaadi kustutamist paralleelse uuendamise korral.
- Protokollidevaheline taaskasutus: sama CertStore genereerib ja vahemällu salvestab TCP- ja QUIC-serveri konfiguratsioonid meetodite resolve_tcp ja resolve_quic kaudu vastavalt konfigureeritud ALPN-nimekirjadele ning rakendab SniResolve liidest TLS-käepigistusega otse integreerimiseks.

## Sujuv väljalülitamine ja katkestusteta taaskäivitused

### Väljalülitussignaalid ja ühenduste tühjendamine

Server jälgib katkestus- ja lõpetamissignaale hio_signal::ShutdownFlag kaudu (Server::with_shutdown_flag või fassaad Server::with_ctrl_c):

- Signaali saamisel lõpetage kohe uute ühenduste vastuvõtmine, äratage ja sulgege passiivsed pikaajalised ühendused; saatke samal ajal GOAWAY-kaadrid aktiivsetele HTTP/2- ja HTTP/3-ühendustele, et teavitada kliente üleminekust.
- Oodake, kuni käimasolevad päringud ja aktiivsed voogud lõpevad loomulikult drain_timeout ajapiiri jooksul, seejärel taastage sujuvalt ülejäänud ühendused ja lõpetage protsess ajapiiri täitumisel.

### Linuxi kuum taaskäivitus ja systemd integratsioon

Linuxi tuuma-põhise sõltumatu sündmuse tsükli arhitektuuri eesmärgistades töötavad hio_restart ja hio_quic_dcid koos, et saavutada null paketikao kuum taaskäivitus:

- Tuuma-tasemel liikluse jaotamine ja TCP-migratsioon: iga töötaja tuma kuulab pordil SO_REUSEPORT-i kaudu; Linuxis loob KernelRouter jagatud kaardi ja kinnitab BpfProg-i (BPF_PROG_TYPE_SK_REUSEPORT). Kui uus instants on valmis, lülitatakse active_gen generatsioon üle, et suunata uued ühendused uuele protsessile, samas kui net.ipv4.tcp_migrate_req migratsioneerib käsipõrkepaketid, mille accept ei ole veel vastu võtnud.
- DCID-põhine QUIC-routimine: QUIC-server kodeerib maagilise versiooni, generatsiooni numbru ja töötaja tuuma ID sihtühenduse identifikaatorisse DcidRoute. Uuendusakna ajal suunab eBPF-programm pikapealet käsipõrkepaketid uuele generatsioonile ja lühipealet andmepakettid, mis kannavad vana generatsiooni, tagasi vastavale vanale protsessi tumale, mis koostööd teeb, edastades HTTP/3 GOAWAY, et suunata kliendi migratsiooni.
- systemd koordineerimise voog: teenuseüksus kasutab Type=notify režiimi; SdNotify teatab systemd-ile olekud Ready, Reloading ja Stopping ning edastab BPF-kaardi failideskriptori Unixi domeeni sokli kaudu enne, kui teavitab vanat instantsi tühjendamast.
- Arendusmasina ja piiratud keskkonna varuline lahendus: macOS-il või keskkondades, kus puuduvad CAP_BPF / CAP_NET_ADMIN õigused, lülitub süsteem automaatselt üle kuulamises failideskriptori edastamisele Unixi domeeni sokli SCM_RIGHTS-i kaudu (handoff_listener) ja lõpetab ühenduste tühjendamise koos GOAWAY-ga.

## Selle tööruumi ehitamine

Kraadid sõltuvad käitustest `path` nõude kaudu registri `version` kõrval, mistõttu peab [hio](https://atomgit.com/net3/hio) väljavõte asuma selle repositooriumi kõrval. `cargo publish` eemaldab tee ja jätab versiooninõude, seega kohalik paigendus ei muuda väljalaske.
