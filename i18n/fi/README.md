# hio_api

Yhdistetty HTTP (HTTP/1.1, HTTP/2, HTTP/3) -kehykset, dynaaminen varmenteiden välimuisti sekä suoratoistopohjainen eräkäsittelyjärjestelmä, joka perustuu hio:n säiekohtaiseen async-runtimeen ja [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) -sarjalliseen binäärikoodaajaan.

Kaikki RPC-pyyntöjä käyttävät yhtenäisesti PUT-menetelmää; syötteet, tulosteet ja liiketoimintavirheet koodataan icode-koodauksella. Yksi pyyntö tukee moniplexoituja samanaikaisia kutsuja sekä palvelinpuolen suoratoistopohjaista lähetystä, ja incrementaalinen enum sekä selainpuolen kutsumoduuli generoidaan automaattisesti puhtaasti konventioon perustuvan, makroton skannauksen avulla.

## Suunnittelutavoitteet

- Yhdistetty moniprotokollapalvelin: HTTP/1.1 tarjotaan oletusarvoisesti, kun taas TLS, HTTP/2 (täysin sisäisesti kehitetty QUIC) ja HTTP/3 otetaan käyttöön tarpeen mukaan ominaisuuksien kautta, ja ne tarjoavat johdonmukaisen reitityksen ja suoratoistovasteiden abstraktion.
- Säiekohtainen lukitukseton arkkitehtuuri: Perii hio:n ytintä kohden eksklusiivisen tapahtumalupumallin; kuumien polkujen aikana ei käytetä ytimien välistä lukkoja, atomisia operaatioita tai dynaamista dispatch-boxausta, ja väliohjelmistoketju monomorfisoidaan käännösaikaisesti.
- Ryhmäytyvä eräkäsittely ja moniplexoitu suoratoisto: Tukee riippumattomien väliohjelmistojen liittämistä reitteihin. Samalle reitille kohdistuvat samanaikaiset kutsut pakataan yhdeksi PUT-pyynnöksi; palvelin suorittaa ne rinnakkain ja palauttaa tulokset valmistumisjärjestyksessä kehyksillä erotellun suoratoiston avulla, ja se tukee myös jatkuvia palvelinpuolen lähetystapahtumia yhdelle kutsulle.
- Kirjoituspään esto-mekanismi: Koodigeneraattori skannaa rajapintojen allekirjoituksia käännösaikaisesti etsiäkseen SetCookie- tai SetHeader-kutsuja ja generoi RpcHandler::writes_head -funktion. Palvelin siirtää vastausten otsakkeiden tyhjentämistä niin kauan, että kaikki kirjoituspään kutsut ovat valmistuneet, minkä jälkeen se yhdistää otsakkeet ja jatkaa suoratoistotulostusta.
- Yhden ytimen lukitukseton dynaaminen varmenteenvälimuisti: Ladataan SNI:n perusteella tarpeen mukaan ja yhdistää samanaikaiset pyynnöt; tukee wildcard-jakamista ja vanhenemiskutsuja. Sama välimuistitilaisuus tuottaa erikseen TCP- ja QUIC-palvelinkonfiguraatiot ALPN:n perusteella.
- Puhtaasti konventioon perustuva, makroton koodigenerointi: Käyttää Rustin syntaksin käsittelyä skannatakseen konventiohakemiston ja julkiset async-funktiot, ylläpitää incrementaalisesti funktion enumia, jossa ID:t eivät toistu, sekä dispatcheriä, ja generoi tarpeen mukaan puunleikkauskelpoisia JS-moduuleja sekä täydellisiä tyylauksia, jotka ovat yhteensopivia [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Naarmuton automaattinen erittely ja CAPTCHA-uudelleenkokeilu: selainajoympäristö erittelee mikrotehtäviä automaattisesti reittikohtaisesti; palvelinpuolen suoratoistokutsut lähetetään erikseen ja ne tukevat peruuttamista. Kun CAPTCHA-tilakoodi laukeaa, ponnahdusikkunoita ei yhdistetä — jokainen kutsu yritetään uudelleen erikseen, ja tunnukset palautetaan pyyntöotsikoissa.
- Keskeytymätön uudelleenkäynnistys ja suljettu sammutus: integroi ShutdownFlag-signaalin tyhjentämistä varten ja tarjoaa nollapakettihäviöllisen kuumauudelleenkäynnistyksen Linuxissa yhteistyössä systemd:n kanssa, kattamassa TCP-migraation sekä ytimen tason QUIC-reitityksen DCID-koodauksen perusteella.

## Moduulien rakenne

Tämä työtila sisältää ainoastaan ylemmän tason RPC-kokonaisuuden:

- core (hio_api_core): icode-pohjainen suoratoisto- ja erittelykärki, joka määrittelee eksplisiittisen vastausraamauksen, State-tilakoodit, Ctx-pyyntökontekstin ja ominaisuuspääsyn, erien välisen kaappausvälimuistin, RpcHandler::writes_head -kirjoitusbarrierin sekä StreamTx:n.
- cookie (hio_api_cookie): Laitteen evästekeskus ja DeviceId-kaappausmoduuli; yksittäinen i Cookie sisältää kiinteänmittaisen tunnisteen ja myöntämispäivämäärän.
- captcha (hio_api_captcha): CAPTCHA-uudelleenkokeilun tunnusten kaappausmoduuli, joka dekoodaa c-otsikossa olevan täydentämättömän base64url-tiedon.
- gen (hio_api_gen / hio-api-gen): Rust-syntaksia skannaava ja koodia generoiva CLI-työkalu, joka luo argumentit clap_args:n avulla ja tuottaa asteittain vakan Func-enumin, palvelinpuolen välittäjän, etupuolen koodausmoduulit sekä tyyli-ilmoitukset.
- js: selainpuolen ajoympäristö _.js, joka tarjoaa mikrotehtäviin perustuvan automaattisesti yhdistelevän eräjonon, suoratoisto-kehyksen jäsentelyn, riippumattoman CAPTCHA-uudelleenkokeilun sekä tilakoodien kaappauskohtia.

## Taustapalvelun ergonomiat

### Pelkkä konventio, makrotonna rajapintamäärittely

[hpc](https://github.com/i18n-site/hpc):n hakemistokonventioiden mukaisesti juurikansion julkiset alimoduulit skannataan ja vastaavat reittiryhmiä; alimoduulin julkiset async-funktiot tuodaan suoraan rajapinnoiksi ilman, että liiketoimintafunktioihin tarvitaan proseduraalisten makrojen merkintöjä.

Esimerkiksi hakemistomappaus on seuraava:

- api/mod.rs:n pub mod pub_api tuodaan reititysmoduulina gen::pub_api
- api/auth.rs:n pub async fn signin tuodaan kyseisen ryhmän rajapintana.

Parametrit luokitellaan automaattisesti tyypin mukaan syntaksijäsentelyn aikana:

- Frameworkin peruselementtejä ja käsittelyjä, kuten &Ctx, SetCookie, SetHeader ja StreamTx, ei sisällytetä etupuolen paramettilistaan.
- Ekstraktorit määritellään yhtenäisesti Ext-komennolla, esim. Ext(user): Ext<AuthUser>; liiketoimintatyypit käyttävät täydellisiä polkuja, esim. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, ja palvelinpuolen konteksti poimii ne automaattisesti.
- Kaikki jäljelle jäävät parametrit yhdistetään front-end-kutsun argumenteiksi määrittelyjärjestyksessä, ja koko hyötykuorma lähetetään icode-muodossa.

Esimerkki liiketoimintafunktiosta:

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

// Yksisuuntainen kutsu: jätä toinen geneerinen parametri pois, kun mukautettua virhetyyppiä ei tarvita.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Mukautetut ekstraktorit ja vahvasti tyypitetyt liiketoimintavirheet.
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

// Write-head-rajapinta: merkitään arvoon true generoidussa writes_head-kentässä, kun allekirjoitus sisältää SetCookie- tai SetHeader-parametrin
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Palauttaa CAPTCHA-tilakoodin ja valinnaisen haastehyötykuorman.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Liiketoimintavirheet muunnetaan automaattisesti vahvasti tyypitetyiksi virhekehyksiksi ?-operaattorilla.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Palvelinpuolen suoratoistopush: lähetä merkintöjä jatkuvasti StreamTx:n kautta.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Kun asiakas katkaisee yhteyden, send palauttaa virheen; poistu välittömästi ja vapauta ylävirran tehtävä.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Ekstraktorit ja eränsisäinen välimuistitus

Samassa erässä samanaikaiset kutsut jakavat pyyntökontekstin Ctx. Kun mukautettu ekstraktori toteuttaa Extract-rajapinnan, se välimuistitetaan TypeId:n perusteella säikeen paikalliseen kontekstiin kyseisessä erässä, mikä estää useita samanaikaisia alikutsuja kysymästä kirjautumistilaa tai tietokantaa tarpeettomasti.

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
      // Keskeytä nykyinen alikutsu suoraan frameworkin tilakoodilla.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Kirjoitusotsikon este ja samanaikainen suoritus

HTTP-vastauksen otsikot on lähetettävä ennen ensimmäistä runko-osaa; muuten palvelin ei enää pysty lähettämään Set-Cookie-otsikkoa.

Koodigeneraattori tuottaa RpcHandler::writes_head(&self, func_id: u32) -> bool -funktion liiketoimintafunktioiden allekirjoitusten perusteella; palvelin vaihtaa lähetystilaa sen mukaan, sisältääkö erä kirjoitusotsikkokutsuja:

- Normaalissa erässä, jossa ei ole kirjoitusotsikkokäyttöliittymiä, uloin välitysohjelma tyhjentää HTTP-vastauksen otsikot heti niiden kirjoittamisen jälkeen; alikutsut suoritetaan samanaikaisesti ja lähettävät kehykset takaisin valmistumisjärjestyksessä.
- Kun erä sisältää kirjoitusotsikkokäyttöliittymiä, kaikki alikutsut käynnistyvät edelleen samanaikaisesti, mutta HTTP-vastauksen otsikoiden tyhjentäminen lykätään siihen asti, kunnes kaikki kirjoitusotsikkokutsut ovat valmistuneet; aiemmin valmistuneiden tavanomaisten kutsujen kehykset sijoitetaan muistipuskuriin. Kun viimeinen kirjoitusotsikkokutsu valmistuu tai päättyy ennenaikaisesti, vastauksen otsikot yhdistetään ja lähetetään välittömästi, puskuri tyhjennetään ja suora suoratoistolähetys jatkuu.

### Reititys, välitysohjelmat ja käynnistys

Reititys käyttää ketjupohjaista yleistä kokoamista, mikä mahdollistaa tavallisten HTTP-reittien ja ryhmiteltyjen eräkäsittelyreittien rinnakkaisen käytön; kaikki reitit ja välitysohjelmat monomorfisoidaan käännösaikana ilman dynaamisen lähetyksen kuormaa. Kerrokset kääritään sisimmästä ulompaan rekisteröintijärjestyksessä; myöhemmin rekisteröidyt kerrokset sijaitsevat ulompana ja vastaanottavat pyynnöt ensimmäisinä.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Julkinen ryhmä: asenna laitetunnisteen Cookie-välitysohjelma
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Auth-ryhmä: liitä tarvittaessa itsenäinen välitysohjelma ennen pääreittiyhdistämistä
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Tavallinen HTTP-reitti.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Jaettu ulompi välitysohjelma.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Ristialueellisten laiteevästeiden käyttö edellyttää tunnusten nimenomaista ottamista käyttöön
        .with_credential(true)
        // Captcha-uudelleenkäynnistysotsake edellyttää nimenomaista sallintalistaa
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

Alustava hio_srv::Server tarjoaa ajurille nimenomaiset sisääntulopisteet Server::on(core, addr) ja Server::with_listener(listener); kun h3-ominaisuus on otettu käyttöön, with_alt_svc ja serve_h3(app, h3_cfg) mahdollistavat HTTP/1.1-, HTTP/2- ja HTTP/3-palvelun samalla portilla samanaikaisesti jaetulla reitityksellä, välitysohjelmistolla ja sammutusmerkinnällä.

### Välitysohjelmistot ja pyyntöavustimet

Tiivistetty [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) ja [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) -komponenteista säiekohtaisiksi välitysohjelmistoiksi ja poimijoiksi. Laiteevästeet tarjoaa `hio_api_cookie`, yleiskäyttöinen HTTP-välitysohjelmisto `hio_srv_mw` ja captcha-tunnukset `hio_api_captcha`:

- CookieI: käyttää yhtä i-evästettä, jonka arvo koostuu kuudestatoista tavusta sisältävästä laitetunnisteesta ja kiinteästä nelimerkkisestä myöntämispäivästä; jos eväste puuttuu tai on virheellisesti muotoiltu, luodaan satunnaiset tavut ja toimitetaan ne base64url-koodattuna ominaisuuksilla HttpOnly, Secure, Path=/, Partitioned sekä enintään neljäsataa päivää kestävällä voimassaoloajalla.
- Uudistaminen automaattisesti: jos myöntämispäivä ylittää oletusarvoisen noin 12 päivän uudistusvälin tai on tulevaisuudessa, sama i myönnetään uudelleen päivitetty myöntämispäivä; pyynnöille uudistusvälin sisällä ei kirjoiteta vastaavan otsakkeen merkintää. Reitin välityspalvelimet käyttävät ensimmäisiä 22 merkkiä vakaana reititysavaimena.
- Domeenipolitiikka: oletusarvo on CookieDomain::AUTO_TLD, joka poimii pyynnön Host-otsakkeesta päättyvän julkisen tunnisteosan (tasoa voidaan säätää with_tld_levelillä); tuettuja ovat myös CookieDomain::fixed määritellylle kiinteälle domeenille ja CookieDomain::HOST_ONLY rajoittamaan
- RealIp: välitysotsikoita ei oletusarvoisesti luoteta; kun .trusted() on kutsuttu, asiakkaan todellinen osoite ratkaistaan etusijajärjestyksessä CF-Connecting-IP, X-Real-IP, X-Forwarded-For, ja jos mikään otsikkoparametri ei vastaa tai luotettavuutta ei ole otettu käyttöön, palataan vertaisliittymän osoitteeseen.
- CaptchaToken: lukee base64url-muotoisen captcha-tunnisteen retry-otsikosta c ja lisää sen kontekstiin API-varmistelua varten.
- Cors: tukee arvoja CorsOrigin::Any, CorsOrigin::Echo ja CorsOrigin::Fixed; kaappaa automaattisesti OPTIONS-preflight-pyyntöjä ja palauttaa koodin 204; oletuksena vain content-type on sallittu, ja captcha-otsake liitetään allow_header(hio_api_captcha::CAPTCHA_HEADER) -menetelmällä.
- BodyLimit: validoi pyynnön kehon tavutason pituusrajoituksen välityspalvelinvaiheessa ja palauttaa koodin 413 Payload Too Large, kun raja ylittyy.
- TraceLog: kun vastaava Info-lokitaavanne on aktivoitu, kirjaa kunkin pyynnön metodin, polun, tilakoodin, kumppanin osoitteen ja mikrosekunnin tarkan keston.

## Wire-protokolla ja tilakoodit

### Pyyntöjen ja vastausten kehystys

Pyyntömetodi on kiinteästi PUT; keho on yksittäinen icode-koodattu CallLi:

- id_li: lista kutsujen sekvenssinumeroista; sekvenssinumerot ovat uniikeja samassa erässä.
- func_li: Luettelo funktioiden enum-ordinaaleista
- arg_li: Luettelo vastaavien argumenttien icode-koodatuista tavukuormista

Vastaus palauttaa HTTP 200:n käyttäen eksplisiittistä pituuteen perustuvaa kehystystä HTTP/1.1:n Transfer-Encoding: chunked -siirrossa tai HTTP/2:n ja HTTP/3:n DATA-virrassa; jäsentäminen on itsenäinen siirtokerroksen segmentointirajoista:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Samassa erässä eri call_id:t kirjoitetaan takaisin todellisen valmistumisjärjestyksen mukaisesti; palvelinpuolen suoratoistopäätepiste tuottaa useat peräkkäiset StreamItem-kehystykset samalle call_id:lle, joiden jälkeen seuraa StreamEnd- tai virhekehys. Kun call_id on 0, se viittaa erätason kehysvirheeseen, kuten dekoodausvirhe, lukumäärän ylitys tai kokorajoituksen ylitys.

### Tilakoodien määritelmät

Perustason esitys käyttää yksittäisen kutsun tilaan tyyppiä u8; runkomoduuli varaa seuraavat merkitykset:

- Ok: Yksittäinen kutsu onnistui; kuorma on paluuarvon icode-tavut
- StreamItem: Yksi suoratoiston tietoelementti; kuorma on tietoelementin tyypin icode-tavut
- StreamEnd: Suoratoisto päättyi normaalisti; kuorma on tyhjä
- Err: Liiketoimintakerroksen virhe palautettiin; kuorma on päätepisteen virhetyypin icode-tavut
- Captcha: Ihmisen todennus vaaditaan; kuorma on valinnainen captcha-haastetieto
- NeedSignin: Ei kirjautunut tai istunto on vanhentunut
- NoPermission: Riittämättömät käyttöoikeudet
- RateLimit: Nopeusrajoitus laukesi
- MissFunc: Funktion ordinaalia ei löytynyt tai se on poistettu käytöstä
- ArgsInvalid: pyynnön kehon, syöttöargumenttien tai captcha-pyyntöotsakkeen dekoodausvirhe.
- BatchLimit: Kutsujen lukumäärä tai kuorman koko erässä ylitti rajan
- Internal: Odottamaton sisäinen palvelinvirhe
- MiddlewareErr: Välityspalvelu hylkäsi tai epäonnistui suorittamaan

### Captcha-yritysmekanismi

Kun useat samanaikaiset alikutsut laukaisevat Captchan yhtä aikaa, etukäyttöliittymä ei yhdistä captcha-ilmoituksia, vaan kutsuu käyttäjän rekisteröimän asynkronisen captcha-funktion itsenäisesti jokaiselle call_id:lle ja lähettää sen jälkeen yhden PUT-pyynnön, jossa base64url-todennusaineisto siirtyy suoraan palvelimelle HTTP-pyyntöotsakkeen `c` mukana.

## Koodin generointi ja asteittainen kehitys

### Skannaaminen ja CLI-argumentit

CLI-työkalu parsii argumentit clap_argsin kautta ja skannaa määritetyn lähdekansion julkiset moduulit ja funktiot:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Sijaintiargumentti: Rust-API:n lähdekansion polku (sisältää mod.rs- tai lib.rs-tiedoston).
- --rs: Generoitujen Rust-enumeiden, reittisidosten ja dispatcherin tulostuskansio
- --js: Generoitujen etukäyttöliittymän koodereiden, päätepistefunktioiden ja tyyppi-ilmoitusten tulostuskansio
- --runtime: Etukäyttöliittymän runtime-moduulin tuontipolku generoidussa koodissa; oletusarvo on ./_.js
- --icode-pkg: icode-pohjaruntimen tuontipakettinimi generoidussa koodissa; oletusar
- --bigint-type: kartoaa määritetyn tyyppinimen BigInt-kooderiin (u64n tai i64n); tukee pilkulla erotettuja arvoja tai toistuvia lippuja.

### Inkrementaalisesti stabiilit enumit ja argumenttirakenteiden generointi

Jokainen tarkastus lukee ensin olemassa olevat generoidut tiedostot ja tasaa numeroinnin funktion täyden nimen perusteella; uudet funktiot saavat seuraavan peräkkäisen numeron, poistetut funktiot säilyttävät numeronsa kommenttipaikkamerkkinä, jota ei koskaan käytetä uudelleen, ja samanniminen palautettu funktio jatkaa alkuperäisen numeronsa käyttöä, mikä varmistaa protokollayhteensopivuuden eri versioiden välillä harmaajulkaisuissa ja pikakäynnistyksissä:

```rust
// ÄLÄ MUOKKAA, GENEROITU hio_api_gen-LLÄ

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Liiketoimintafunktioiden argumenteille (framework-parametreja lukuun ottamatta) seuraavat säännöt sovelletaan automaattisesti:

- Nollaa liiketoiminta-argumenttia: lähetä tyhjä kuorma suoraan; rakennetta ei generoida.
- Yksi liiketoiminta-argumentti, joka on jo mukautettu rakenne: käytä tuota rakennetta suoraan uudelleen.
- Yksittäiset skalaari-, säiliö- tai enum-syöttöparametrit sekä usean parametrin funktiot luovat automaattisesti piilotetun syöttörakenteen generoituun tiedostoon, joka kantaa icode-metadatan jälkimerkintöjä, jolloin valinnaisia parametreja on helppo lisätä loppuun myöhemmin rikkomatta vanhojen asiakkaiden yhteensopivuutta.
- Jos liiketoimintafunktio hyväksyy argumentteja tyypeillä &str tai &[u8], generoitu argumenttistrukturi sisältää automaattisesti elinaikaparametrit ja lainaa pyyntöpuskurista nollakopiointidekoodauksella; perässä olevat peräkkäiset Option-parametrit merkataan automaattisesti icode-defaultarvomerkinnöillä.

### Tyypin saavutettavuuden seuranta ja validointi

Skanneri lähtee kunkin reitin tarjoamista perusrajapintatyypeistä ja seuraa alaspäin argumenttien, paluuarvojen, StreamTx-objektien ja liiketoimintavirheiden kautta mukautettuja struktuureja, enum-tyyppejä ja tyyppinimityksiä, joita viitataan moduulien ja työtilan välillä:

- Ainoastaan rajapinnasta todella saavutettavat tyypit generoidaan; sisäiset yksityiset tietorakenteet eivät paljastu frontendille.
- Generiset struktuurit monomorfisoidaan kunkin rajapintatyypin argumenttien mukaan; tyyppinimitykset ratkaistaan läpinäkyvästi.
- Kenttäkohtaiset skip- ja const-default-attribuutit synkronoidaan; jos oletusarvo sisältää monimutkaisen lausekkeen, jota ei voida arvioida staattisella puolella, skannausaikavirhe raportoidaan.
- Kokonaislukutyypeille, jotka vaativat täyden 64-bittisen tarkkuuden, --bigint-type-komento mappaa määritetyn nimityksen BigInt-koodaajaan välttääkseen selaimen kaksitarkkuusliukulukujen tarkkuushäviön.
- Jos saavutettavasta mukautetusta tyypistä puuttuu icode Encode- tai Decode-derive, skannausvaihe raportoi virheen täsmällisen tiedostopolun kera.

### JS-tuotteen rakenne ja kommenttien läpikuljetus

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js):n staattisen käännöstyylin mukaisesti frontend-koodin generointi toteutetaan puhtaassa Rustissa ilman riippuvuuksia isäntäympäristön Node- tai Bun-runtimeesta:

- Struktuurit ja tuplet säilyttävät kompaktin paikkajärjestyspohjaisen taulukkoedustuksensa; käännösaikana toistuvasti käytetyt natiivit kombinaattorit otetaan esiin yhteisiin _e.js- ja _d.js-tiedostoihin; samalla kaapelimuotoisella allekirjoituksella olevat tyypit re-exportataan automaattisesti uudelleenkäyttöön, mahdollistaen pakkaajan puunkarsinnan tarvittaessa.
- Jokaiselle struktuurille generoidaan synkronisesti kenttäindeksivakio-olio, joka tukee sekä taulukon dekonstruointia että nimipohjaista kenttäpääsyä indeksivakioilla ilman objektipakkausten aiheuttamaa lisäkustannusta.
- Tietosisältövapaat enum-tyypit generoivat nimetyt kokonaislukuvakio-oliot; tietosisältöä kantavat enum-tyypit generoivat erotellut tupliunionit; liiketoimintavirheiden enum-tyypit ja -struktuurit sidotaan automaattisesti vastaavan kutsun virheiden dekoodaajaan.
- Jokainen rajapintatiedosto tuoo perusajoprimitiivit ./_.js-tiedostosta ja sitoo automaattisesti funktion tunnuksen, syötteiden koodaajan, tulosten dekoodaajan ja virheiden dekoodaajan.
- Se luo myös synkronisesti täydelliset .d.ts-ilmoitustiedostot käyttäen TypeScriptin nimettyjä tuplia, jotta kaikki kenttänimet, kenttä-indeksien vakiotyypit ja enum-varianttien määritelmät säilyvät.
- Poimii dokumentaatiokommentit Rustin lähteestä ja välittää ne automaattisesti generoitujen .js- ja .d.ts-tiedostojen funktioille, parametreille, struktureille, kentille ja enum-varianteille.

## Frontend-ergonomia

### Runtime-asetukset

Frontendin runtime ./_.js eksportoi State-, StatusError- ja seuraavat ympäristön konfiguraatiokoukut:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Aseta API:n perusosoite tai reitin prefiksi
setBase('/api')

// Valinnainen: säädä erärajaa (oletus: enintään 64 kohdetta ja 256 KiB per erä).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Rekisteröi asynkroninen CAPTCHA-ponnahduslogiikka; jokainen laukaisu kutsuu sitä erikseen ilman yhdistämistä
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Rekisteröi globaali tilakoodikoukku; paluuarvolla voidaan irtautua.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Liiketoimintakutsut ja automaattinen eritys

Generoidut frontend-funktiot käyttäytyvät identtisesti tavallisten asynkronisten funktioiden tavoin; runtime ylläpitää odottavaa jonotusta kunkin reitin kohdalla ja tukee signaalin ja otsikoiden välittämistä valinnaisen loppuparametrin kautta:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Samalle reitille samassa tapahtumakiertossa tehdyt kutsut yhdistetään automaattisesti yhdeksi PUT-kutsuksi mikrotehtävien avulla
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Kenttiin voidaan päästä destruktuuroinnin tai rakenne-indeksivakiojen kautta ilman ylimääräisiä kääreobjekteja
const [uid, name] = user
console.log(uid, name, user[User.name])

// Vahvasti tyypitetyt liiketoim
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Väärä salasana')
  }
}

// Palvelinpuolen suoratoistopush palauttaa AsyncIterablen ja tukee aktiivista keskeyttämistä AbortSignalin avulla
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Eritystäminen ja suoralähetys -säännöt:

- Samalle reitille kohdistuvat yksittäiskutsut jonoitetaan, ja ensimmäisestä kohdeviestistä ajoitetaan mikrotehtävä tyhjentämään jono kerralla; kun jonon kohdeviestien määrä tai koodattujen tavujen määrä saavuttaa rajan, erä lähetetään välittömästi.
- Uudelleenkäynnistyspyynnöt, jotka sisältävät captcha-otsakkeen c, liian suuret tietosisällöt, jotka ylittävät yhden erän tavukynnyksen, sekä palvelinpuolen suoratoistopyynnöt ohittavat automaattisesti eräjonon ja lähettävät itsenäisiä PUT-pyyntöjä, estäen etupäässä tapahtuvan suoratoistopyynnön peruuttamisen katkaisemasta vahingossa saman erän lyhyitä pyyntöjä.

## Dynaaminen varmennevälimuisti

Monialueisten TLS- ja QUIC-ympäristöjen varalta tarjoaa varmenteiden lataussopimuksen ja yhden ytimen lukitukattoman välimuistin:

- Irrotettu tallennussovitus: hio_cert_trait::CertLoader ei vaadi Send-rajoitusta, joten alimma kerroksen kautta voidaan pitää suoraan säiekohtaista yhteyspoolia; load-menetelmä hyväksyy valinnaisen SNI:n (palauttaa CertScope::Default, kun SNI puuttuu) ja tukee Exact- ja Wildcard-alueita.
- Samanaikainen yhdistäminen ja poistaminen: hio_cert::CertStore jaetaan per-ydin-Rc:n kautta; saman alueen samanaikaiset kylmälataukset yhdistetään yhdeksi ylävirran hakutoimeksi, jolle asetetaan aikakatkaisu; tukee S3-FIFO- ja LRU-poistamispolitiikoja, negatiivista välimuistitusta tyhjille tuloksille ja virheille sekä taustalla tapahtuvaa säännöllistä puhdistusta.
- Voimassaopäätöksen turvallinen poistaminen: kun vanhentunut varmenne havaitaan, lehtivarmennan SHA-256-tunniste sisältävä ExpiredCert välitetään CertLoader::remove-menetelmälle, mikä estää uudesti myönnetylle varmenneelle tapahtuvaa vahingossa poistamista samanaikaisen uudistuksen aikana.
- Protokollat ylittävä uudelleenkäyttö: sama CertStore luo ja välimuistittaa TCP- ja QUIC-palvelinkonfiguraatiot resolve_tcp- ja resolve_quic-menetelmien avulla määritettyjen ALPN-listojen mukaisesti sekä toteuttaa SniResolve-rajapinnan suoran integrointia varten TLS-kättelyyn.

## Sujuva sammutus ja häiriöttömät uudelleenkäynnistykset

### Sammutussignaalit ja yhteyksien tyhjentäminen

Palvelin seuraa keskeytys- ja päättymissignaaleja hio_signal::ShutdownFlag-merkin avulla (Server::with_shutdown_flag tai välityspinta Server::with_ctrl_c):

- Signaalin vastaanottamisen jälkeen palvelin lopettaa välittömästi uusien yhteyksien vastaanottamisen, herättää ja sulkee joutilaat pitkäikäiset yhteydet; samanaikaisesti se lähettää GOAWAY-kehyksiä aktiivisille HTTP/2- ja HTTP/3-yhteyksille ja ohjeistaa asiakkaat siirtymään toisiin yhteyksiin.
- Palvelin odottaa kesken olevien pyyntöjen ja aktiivisten virtausten luonnollista valmistumista drain_timeout-ikkunassa, minkä jälkeen se vapauttaa jäljelle jääneet yhteydet sujuvasti ja päättää prosessin aikakatkaisun tapahduttua.

### Linuxin kuuma uudelleenkäynnistys ja systemd-integraatio

Linuxin per-ydin-riippumattomaa tapahtumakiertoarkkitehtuuria varten hio_restart ja hio_quic_dcid toimivat yhdessä saavuttaakseen nollapakettihäviöllisen kuuman uudelleenkäynnistyksen:

- Ydintasolatasoisen liikennejakajärjestelyn ja TCP-siirron: jokainen työpää kuuntelee portilla SO_REUSEPORT:in kautta; Linux-ympäristössä KernelRouter luo jaetun kartan ja liittää siihen BpfProg-ohjelman (BPF_PROG_TYPE_SK_REUSEPORT). Kun uusi instanssi on valmis, active_gen-sukupolvi vaihdetaan niin, että uudet yhteydet ohjataan uuteen prosessiin, samalla kun net.ipv4.tcp_migrate_req siirtää kättelyyhteydet, joita ei ole vielä noudettu accept-kutsulla.
- DCID-pohjainen QUIC-reititys: QUIC-palvelin koodaa maagisen version, sukupolvunumeron ja työpään ID:n määräyhteyden tunnisteen DcidRoute. Päivitysikkunassa eBPF-ohjelma reitittää pitkän kätkeen perustuvat kättelypaketit uudelle sukupolvelle ja lyhyen kätkeen perustuvat, vanhan sukupolven kantavat datapaketit takaisin vanhan prosessin vastaavalle työpäälle, joka tukee siirtoa lähettämällä HTTP/3 GOAWAY-ohjeen ohjaamaan asiakkaat siirtymään.
- systemd-koordinaatiosvirta: palveluyksikkö käyttää Type=notify-tilaa; SdNotify ilmoittaa systemdille Ready-, Reloading- ja Stopping-tilat ja siirtää BPF-kartan tiedostokurssin (file descriptor) Unix-domain-putken kautta ennen kuin ilmoittaa vanhalle instanssille tyhjennyksen aloittamisesta.
- Kehityskoneiden ja rajoitetun ympäristön palautusratkaisu: macOS:llä tai ympäristöissä, joissa CAP_BPF / CAP_NET_ADMIN-oikeudet puuttuvat, järjestelmä palautuu automaattisesti kuuntelun tiedostokurssin siirtoon Unix-domain-putken SCM_RIGHTS-mekanismin kautta (handoff_listener) ja toteuttaa yhteyksien tyhjennyksen GOAWAY-ohjeen rinnalle.

## Tämän työtilan käännös

Rust-cratet riippuvat ajonaikakirjaston (runtime) läpi `path`-vaatimuksesta, joka on rinnakkain rekisterin `version`-vaatimuksen kanssa, joten [hion](https://atomgit.com/net3/hio) kloonauksen on oltava tämän respositorion vieressä. `cargo publish` poistaa polun ja säilyttää version vaatimuksen, joten paikallinen asettelu ei muuta julkaisua.
