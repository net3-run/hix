# hio_api

Sameigin rammikerfi fyrir HTTP (HTTP/1.1, HTTP/2, HTTP/3), hreyfanlega vottaragrunn og streymsluhópsvörun, byggð á hio þráðbundnum ósamhliða keyrsluumhverfi og [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) dálakatvíundarkóða.

Allar RPC-fyrirspurnir nota PUT samkvæmt einni reglu; inntak, úttak og viðskiptavandamál eru öll kóðuð með icode. Ein fyrirspurn styður flerþengdar samhliðar framkvæmdir og streymsluþjögn frá þjóni, og aukningslegur töluliður og köllunarhlutur fyrir vafra eru sjálfvirkt myndað með hreinri samningsbundinni, makróafrálsri skönnun.

## Hönnunarmarkmið

- Sameiginlegur fleiri samskiptareglu þjónn: HTTP/1.1 er veitt sem sjálfgefin stilling, en TLS, HTTP/2 (algjörlega innbyggður QUIC) og HTTP/3 eru virkjuð eftir þörf með eiginleikum og birta samræmda afstæðu fyrir leiðamótun og streymslusvar.
- Þráðbundin læsilaus uppbygging: Þróar líkanið um sérstakan atburðarhring fyrir hvern kjarna í hio; hitaferlar innleiða engar læsingar milli kjarna, atóma aðgerðir eða kvikvirknaða sendidósa, og milligagna-keðja er eintæluð á þýðitíma.
- Hópað hópmeðhöndlun og flerþengur streymsla: Styður festingu óháðra milligagna á leiðir. Samhliðar köll á sömu leið eru pakkað í eitt PUT; þjónninn framkvæmir þær samhliða og skrifar aftur í klárunarreiðni með skýrri rammaaðskildri streymslu, og styður einnig samfelldan streymsluþjögn frá þjóni fyrir eitt kall.
- Skriphöfuðvarnari: Kóðamyndandi skannar viðmótsundirskriftir á þýðitíma eftir SetCookie eða SetHeader og myndar RpcHandler::writes_head. Þjónninn frestar útsendingu svarsheadsa þar til öll skriphöfuðsköll eru lokið, sameinar síðan hausana og heldur áfram streymsluúttaki.
- Læsilaus hreyfanlegur vottaragrunnur fyrir einn kjarna: Hleður vottorðum eftir þörf út frá SNI og sameinar samhliðar fyrirspurnir, styður deilingu villikerta og útrúnarkallföll. Sömu grunnhermanin gefur út TCP- og QUIC-þjónstillingar að hluta, hvort um sig, byggðar á ALPN.
- Hrein samningagrunnuð kóðagerð án makróa: Notar Rust-sögnargreiningu til að yfirfara samningaskrána og opinbera async-fall, viðheldur stöðugt fallaskráningu með ID-tölum sem aldrei endurnýtast og sendistýringu, og býr eftir þörfum til tréskurðarhæfa JS-einingar og fullar gerðayfirlýsingar í samræmi við [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Óaðfinnanleg sjálfvirk hópun og CAPTCHA-endurtilraun: Vafrahlaðan hópar örverkefni sjálfkrafa eftir leið; streymingarhringingar á netþjóni eru sendar óháð og styðja afbókun. Þegar CAPTCHA-stöðukóði kemur fram eru sprettigluggar ekki sameinaðir—hver hringing er endurtilraunað sérstaklega með auðkennum sem send eru með beiðnirarhliðum.
- Endurræsing án truflana og róleg lokun: samþættil merkið ShutdownFlag til að þurrka út eftirspurnir og veitir hitarendurræsingu án pakktaps á Linux í samræmi við systemd, þar sem TCP-flutningur og QUIC-leiðsögn á kjarnastigi byggð á DCID-kóðun eru tekin með.

## Skipulag eininga

Þetta vinnurými inniheldur aðeins RPC-pakka á yfirborðsstigi:

- core (hio_api_core): Kjarninn fyrir streymingarhópun byggðan á icode, sem skilgreinir skýra rammagerð svara, State-stöðukóða, Ctx-umhverfi beiðna og aðgang að eiginleikum, geymslu útdrættara fyrir hvern hóp, RpcHandler::writes_head-riðlun fyrir ritun og StreamTx.
- cookie (hio_api_cookie): Millihlutahugbúnaður fyrir tækjakökur og útdrættari fyrir DeviceId; ein i Cookie ber fasta lengd kennitölu og útgáfudag.
- captcha (hio_api_captcha): Útdrættari fyrir auðkennd endurtilraunir við Captcha, sem afkóðar ófyllta base64url í c-hliðinni.
- gen (hio_api_gen / hio-api-gen): CLI-verkfæri til að skanna Rust-sniðmát og mynda kóða, sem greinir viðfangsefni með clap_args og framleiðir aukið stöðugt Func-talningargildi, netþjónadreifingareiningu, frontend-kóðunareiningar og tegundayfirlýsingar.
- js: Vafrahlaðan _.js, sem veitir sjálfvirkri hópunarröð byggða á örverkefnum, greiningu streymingarramma, óháðri endurtilraun við Captcha og tengi fyrir stöðukóða.

## Notendavæn bakenda

### Hrein samstaða, engin makró fyrir viðmótsákvæði

Í samræmi við möppusamstaðuna í [hpc](https://github.com/i18n-site/hpc) eru opinberar undireiningar undir rótinni skannaðar og samsvara leiðahópum; opinberar async-fallir innan undireiningar eru settar beint fram sem viðmót án þess að krafist sé verklagsmakró-merkja á viðskiptaföllum.

Dæmi um möppusamsvar er eftirfarandi:

- pub mod pub_api í api/mod.rs er sett fram sem leiðingareiningin gen::pub_api
- pub async fn signin í api/auth.rs er sett fram sem viðmót innan þess hóps.

Viðfangsefni eru flokkuð sjálfkrafa eftir tegund við greiningu sniðmáts:

- Grindarvirkni og handföng, þar á meðal &Ctx, SetCookie, SetHeader og StreamTx, eru ekki tekin með í viðfangsefnalistann fyrir frontend.
- Útdráttarar eru jafnt lýstir með Ext, t.d. Ext(user): Ext<AuthUser>; viðskiptategundir nota fullar slóðir, t.d. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, og eru dregnar út sjálfkrafa af samhengi á netþjóni.
- Allir eftirstandandi stiklar eru kortlaðir að inntökustikum framenda í skráröð, en allur gagnapakkinn er sendur sem icode.

Dæmi um viðskiptafall:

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

// Einleitt símtal: sleppa öðrum almenna stiklinum þegar engin sérsniðin villutegund er þörf.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Sérsniðnir útdráttarar og sterklega tegundaðar viðskiptavillur.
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

// Skrifarhausaviðmót: merkt sem true í framleiddum writes_head þegar undirskriftin inniheldur SetCookie eða SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Skilar CAPTCHA-stöðukóða með valfrjálsu áskorunargagnaflutningi.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Viðskiptavillur eru sjálfkrafa umbreyttar í sterklega tegundaðar villurömmur með ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Streyming frá netþjóni: senda færslur stöðugt með StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Þegar viðskiptavinurinn slitnar sendir sendi villu; hættu þegar og leysðu upstreymisverkefnið.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Útdráttarar og geymsla innan sendingar

Samhliða símtöl innan sömu sendingar deila beiðnisamhengi Ctx. Þegar sérsniðinn útdráttari innleiðir Extract er hann geymdur eftir TypeId í þráðbundnu samhengi innan þeirrar sendingar, sem kemur í veg fyrir að mörg samhliða undirsímtöl leiti óþarfa aftur að innskráningarstöðu eða gagnagrunni.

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
      // Hætta beint við núverandi undirkalli með stöðukóða rammaforritsins.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Forðunarskilyrði fyrir heðlaskrift og samhliða framkvæmd

HTTP-svörunarheðlur verða að vera sendar áður en fyrsti líkamshlutinn er sendur; annars getur netþjónninn ekki lengur sent Set-Cookie.

Kóðagerðin birtir RpcHandler::writes_head(&self, func_id: u32) -> bool út frá undirskriftum viðskiptafalla; netþjónninn skiptir um úttakshátt eftir því hvort safnið inniheldur writes_head-köll:

- Fyrir venjulegt safn án writes_head-aðmóta skolar ystu millihlekkurinn HTTP-svörunarheðlur strax eftir að þær hafa verið skrifaðar; undirköll framkvæmda samhliða og skráa ramma aftur í þeirri röð sem þau ljúka.
- Þegar safnið inniheldur writes_head-aðmót eru öll undirköll samt framkvæmd samhliða, en skólan HTTP-svörunarheðla er frestað þar til öll writes_head-köll hafa lokið; rammar frá venjulegum köllum sem ljúka fyrr eru geymdir í minnisbúri. Þegar síðasta writes_head-kallið lýkur eða hættir snemma eru svörunarheðlurnar sameinaðar og sendar tafarlaust, búrinu er tæmt og bein streymisúttak endurhefst.

### Leiðing, millihlekkir og ræsing

Leiðingin notar almennt samsetningu byggða á keðjum og styður samvist venjulegra HTTP-leiða og samræmdra safnmeðferðarleiða; allar leiðir og millihlekkir eru eintæktaðir á þýðitíma án yfirbyggingar frá kvikri útsendingu. Lög vefjast frá innri til ytri eftir skráningarröð; lög sem skráð eru síðar sitja yst og fá beiðnir fyrst.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Opinber hópur: festum Cookie-millihleikinn fyrir tæknibindlun
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Auðkenningarbólstaður: festum að óþörfu sjálfstæðan millihlekk áður en sameinað er við aðalleiðina
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Venjuleg HTTP-leið.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Sameinaðir ytri millihlekkir.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Tænikökur milli uppruna krefjast þess að auðkenngögn séu virkuð útþýtt
        .with_credential(true)
        // Headdari fyrir endurraunir captcha krefst útþýtrar leyfistíörunar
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

Undirbyggð hio_srv::Server býður upp á inngangspunkta sem drifarar kalla útþýtt, Server::on(core, addr) og Server::with_listener(listener); þegar h3-eiginleiki er virkur gera with_alt_svc og serve_h3(app, h3_cfg) kleift að veita HTTP/1.1, HTTP/2 og HTTP/3 samtímis á sama hliðstigi, þar sem beining, millihlutar og slökkvimerki eru samskipt.

### Millihlutar og beiðniverkfæri

Útdregið úr [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) og [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) í þráðbundna millihluta og útdrættara. Tænikökur eru veittar af `hio_api_cookie`, almennir HTTP-millihlutar af `hio_srv_mw` og captcha-auðkenngögn af `hio_api_captcha`:

- CookieI: notar eina i-köku sem gildið er sextánbaita tænikennsla ásamt föstum fjögurra stafa útgáfudagsetningu; þegar hún vantar eða er ólögformuð eru slembnir baitar myndaðir og veittir base64url-tækóðaðir, með eiginleikana HttpOnly, Secure, Path=/, Partitioned og hámarksgildistíma fjögurra hundruð daga.
- Sjálfvirk endurnýjun: þegar útgáfudagsetningin fer yfir sjálfgefna ~12 daga endurnýjunartímann eða er í framtíðinni er sú sama i gefin út á
- Svæðisskipan: sjálfgefið gildi er CookieDomain::AUTO_TLD, sem sækir lokandi almennt endingarmerki úr Host-fæli beiðninnar (aðlögunarhæft með with_tld_level); CookieDomain::fixed fyrir tiltekið fast svæði og CookieDomain::HOST_ONLY til að takmarka við núverandi Host eru einnig studd.
- RealIp: netgáttarhausar teljast ekki traustir sjálfgefið; eftir að .trusted() hefur verið kallað er raunverulegt netfang viðskiptavins ákvarðað í forgangsröð CF-Connecting-IP, X-Real-IP, X-Forwarded-For og fellur til netfangs tengingarinnar þegar enginn hausur samræmist eða traust er ekki virkt.
- CaptchaToken: les base64url-captcha-merkið úr endurraunarhausnum c og setur það inn í samhengið fyrir API-staðfestingu.
- Cors: styður CorsOrigin::Any, CorsOrigin::Echo og CorsOrigin::Fixed; aflæsir sjálfkrafa OPTIONS-forsenda beiðnum og skilar 204; sem stendur er aðeins content-type leyft og captcha-fyrirlitið er bætt við með allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: sannreynir hámarkið á baitalengd beiðnilykilsins á milligöngustigi og skilar 413 Payload Too Large þegar það er farið yfir.
- TraceLog: þegar viðeigandi Info-skírskotun er virk skráir það aðferð, slóð, stöðukóða, netfang viðkomandi og millisekúndutíma hverrar beiðni.

## Vírarsamskiptareglur og stöðukóðar

### Rammaform beiðna og svarenda

Aðferð beiðninnar er föst sem PUT; lykinn er ein icode-kóðuð CallLi:

- id_li: listi yfir raðnúmer kalla; raðnúmer eru einstök innan sama hópviðfangsefnis.
- func_li: Listi yfir töluleg gildi fallatvíundar
- arg_li: Listi yfir icode-kóðuð baitalýðgildi fyrir samsvarandi rök

Svarið skilar HTTP 200 og notar skýrt lengdarbundinn ramma innan HTTP/1.1 Transfer-Encoding: chunked eða DATA-streymis HTTP/2 og HTTP/3; greiningin er óháð skiptingu á samgöngulagi:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Innan sama hópviðfangsefnis eru mismunandi call_id skráð aftur í raunverulegum klárleikaröð; streymisendapunktur á þjóni sendir fleiri samfelldar StreamItem-ramma fyrir sama call_id, ásamt StreamEnd- eða villuramma. Þegar call_id er 0 vísar það til villu á hópviðfangsefnisstigi, svo sem greiningarvillu, yfirflæði teljara eða yfirgengju stærðarmarkmiðs.

### Skilgreiningar stöðukóða

Undirstöðukerfið notar u8 fyrir stöðu hvers einstaks kalls; rammagerðin áskilur eftirfarandi merkingar:

- Ok: Einstakt kall tókst; greiðan er icode-bæturnar af afturkallsgildinu
- StreamItem: Eina streymd gagnaeining; greiðan er icode-bæturnar af gerð einingarinnar
- StreamEnd: Streymi lýkst á eðlilegan hátt; greiðan er tóm
- Err: Villa á viðskiptalaginu var skiluð; greiðan er icode-bæturnar af villugerð endapunktans
- Captcha: Mannleg staðfesting er nauðsynleg; greiðan eru valfrjáls captcha-áskorunargögn
- NeedSignin: Ekki skráð inn eða sessinn er útrunninn
- NoPermission: Ófullnægjandi aðgangsréttindi
- RateLimit: Hraðamörk hafa verið virkjuð
- MissFunc: Fallunúmer fannst ekki eða er tekið úr notkun
- ArgsInvalid: Ekki tókst að afkóða beiðnarlíkamann, inngangsstikla eða captcha-fyrirhöfuð beiðninnar.
- BatchLimit: Fjöldi kalla eða stærð greiðar á hverjum hóp hefur farið yfir mörkin
- Internal: Óvænt innri þjónustuvilla
- MiddlewareErr: Millilagið hafnaði eða mistókst að framkvæma

### Aðferð við endurtilraunir með Captcha

Þegar mörg samtímis undirhróp virkja Captcha samtímis sameinar forritshliðin ekki Captcha-biðlunarnar; í staðinn kallast hið notendaskráða ósamhliða Captcha-fall sjálfstætt fyrir hvert call_id og síðan er eitt PUT-erindi sent aftur með base64url-vottorðinu í HTTP-fyrirspurnarhausnum `c` beint til þjónsins.

## Kóðagerð og stigvaxandi þróun

### Skönnun og forritstikur

Forritstikuforritið greinir stikur með clap_args og skannar opnar einingar og föll undir tiltekinni uppgjafamöppu:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Staðbundin stika: slóð að Rust-uppgjafamöppu API-kerfisins (sem inniheldur mod.rs eða lib.rs).
- --rs: Úttaksmappa fyrir myndaðar Rust-tölur, leiðatengingar og dreifingarfall
- --js: Úttaksmappa fyrir myndaða kóðara forritshliðar, enda-föll og tegundayfirlýsingar
- --runtime: Innflutningsslóð fyrir keyrsluforsendur forritshliðar í myndaða kóða; sjálfgefið gildi er ./_.js
- --icode-pkg: innflutningspakkanafn fyrir icode-grunnkeðju í myndaða kóða; sjálfgefið gildi er @i18n.site/icode.
- --bigint-type: vísar tiltekinni tegundarvillu yfir á BigInt-kóðara (u64n eða i64n); styður kommuskild gildi eða endurteknar flaggur.

### Stigvaxandi stöðugar tölur og gerð stikustrengja

Hver skönnun les fyrst fyrirliggjandi myndaðar skrár og stillir tölunúmer eftir fullu nafni falls; ný föll fá næsta röðunartölu, eydd föll varðveita tölu sína sem athugasemdarsæti sem aldrei er endurnýjað, og endurheimt fall með sama nafni heldur áfram að nota upphaflega tölu sína, sem tryggir samræmi samskiptareglu milli útgáfa við gráar útgáfur og heitar endurræsingar:

```rust
// EKKI BREYTA, MYNDAÐ AF hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Fyrir viðskiptaheimtustikur (án þess að telja rammaparametra) gilda eftirfarandi reglur sjálfkrafa:

- Engar viðskiptaheimtustikur: sendið tómt efnisatriði beint; engin strengur er mynuð.
- Ein viðskiptaheimtustika sem er þegar sérsniðin strengur: endurnýjið þann streng beint.
- Einstakir stiklar, ílát eða tölustikar sem inntaksstikur, sem og föll með fleiri en einni stiku, mynda sjálfkrafa falinn inntaksstreng í myndaðri skrá til að bera icode-metagögn og eftirfylgjandi skýringar, sem auðveldar að bæta við valfrjálsum stikum á endanum síðar án þess að rjúfa samræmi við gamla viðskiptavini.
- Ef viðskiptaaðgerð tekur við gildum sem &str eða &[u8], ber myndaða gildisbyggingin sjálfkrafa líftímaþætti og lánar úr beiðnibuffrinum með núllafritunaraðgreiningu; síðustu samfelldu Option-gildin eru sjálfkrafa merkt með icode-forsýningarmerkjum.

### Eftirfylgni og staðfesting á tegundanálengd

Skönnunin byrjar á rótarteigjum viðmótsins sem eru afhjúpuð af hverri leið og rekjar niður í gegnum gildi, afturgildi, StreamTx-aðila og viðskiptavillur til að fylgjast með sérsniðnum byggingum, tölum og tegundarsamheimum sem vísað er til í gegnum einingar og vinnusvæðið:

- Aðeins tegundir sem raunverulega er hægt að ná til frá viðmótinu eru myndaðar; innri einkareknar gagnagerðir eru ekki afhjúpaðar fyrir framendann.
- Almennar byggingar eru eintakaðar fyrir hvert tegundargildi viðmótsins; tegundarsamheimir eru leystir á gagnsæjan hátt.
- Eiginleikastigsatriði um sleppu og fastaforsýningar eru samstillt; ef forsýning gildis inniheldur flókið yfirbragð sem ekki er hægt að meta á stöðugum hátt, er skönnunartilskun gefin.
- Fyrir heiltölutegundir sem krefjast fullrar sextíu og fjögurra bita nákvæmni, vísar --bigint-type tiltekinn samheiti yfir í BigInt-kóða til að koma í veg fyrir nákvæmnismissi vegna tvíteigra flotutölur í vafra.
- Ef náanleg sérsniðin tegund skortir icode Encode eða Decode-afleiðslu, tilkynnir skönnunarskeiðið villu með nákvæmum skráarstíg.

### Uppbygging JS-afurða og umferð athugasemda

Following the static compilation style of [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), frontend code generation is implemented in pure Rust with no dependency on a host Node or Bun runtime:

- Byggingar og tvíundir varðveita samþjappaða staðsetningarröðarframsetningu sína; á samþjöppunartíma eru endurteknar innbyggðar samsetningar dregnar út í sameiginlegar _e.js og _d.js; tegundir með sömu vírarskráningu eru sjálfkrafa endurútgefnar til endurnýtingar, sem gerir pakka kleift að framkvæma tree-shaking að beiðni.
- Fastr hlutalýsing með eiginleikasniði er myndað í samhæfi við hverja byggingu, sem styður bæði sundurliðun á röðum og nafnbaseðan aðgang að eiginleikum í gegnum sniðfastur, án nokkurs aukaálags vegna hlutalýsingar.
- Enum án gilda mynda nafngreindar heiltölufastur; enum með gildum mynda greindar tvíundarsamsetningar; viðskiptavillutölur og -byggingar eru sjálfkrafa bundnar við villuaðgreiðara samsvarandi kalls.
- Hvert viðmótsfáka innleiðir grunnkallunareiningar úr ./_.js og bindur sjálfkrafa fallteigjaraauðkenni, inntaksafgreiðslu, úttaksafgreiðslu og villuaðgreiðslu.
- Það myndar einnig samræmdar, fullkomnar .d.ts lýsingarskrár með því að nota nafngreindar tuplur í TypeScript til að varðveita öll reitarnöfn, fasta gerðir reitavísna og skilgreiningar á enum-afbrigðum.
- Sækir skjálgreiningar úr Rust-frumkóða og miðlar þeim sjálfkrafa til aðgerða, stika, strúktúra, reita og enum-afbrigða í mynduðu .js- og .d.ts-skrám.

## Notendavænni fyrir framenda

### Stillingar keyrslutíma

Keyrslutími framenda ./_.js útflýtur State, StatusError og eftirfarandi tengi fyrir umhverfisstillingar:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Stilltu API-grundarfangið eða leiðarforskeytið
setBase('/api')

// Valfrjálst: stilltu hámarkið fyrir hópviðfangsefni (sjálfgefið: allt að 64 atriði og 256 KiB á hóp).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Skráðu ósamhliða rökréttu CAPTCHA-stökkglugga; hvert virkjunarkall kallar hana aðskild án þess að sameina
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Skráðu almennt tengi fyrir staðakóða; afturkallsgildið má nota til að aflýta skráningunni.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Viðskiptaköll og sjálfvirk hópsending

Myndaðar aðgerðir fyrir framenda hegða sér nákvæmlega eins og venjulegar ósamhliða aðgerðir; keyrslutíminn heldur eftirvæntingarröð fyrir hverja leið og styður við að miðla signal og hausum með valfrjálsu síðasta stiku:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Köll á sömu leið innan sama atburðarhrings eru sjálfkrafa sameinuð í eitt PUT-gögn með örverkefnum
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Aðgangur að reitum er mögulegur með upplausn eða fastum strúktúravísunum, án viðbótar umbúða
const [uid, name] = user
console.log(uid, name, user[User.name])

// Sterkt gerðarbundnar viðskiptavillur eru sjálfkrafa greindar og síðan kastaðar
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Rangt lykilorð')
  }
}

// Streyming frá þjónustuhlið skilar AsyncIterable og styður virka afhlýsingu með AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Reglur um hópsendingu og beina sendingu:

- Einstaklingsköll á sömu leið eru sett í röð og örverkefni er áætlað fyrir fyrsta atriðið til að senda alla röðina í einu; þegar fjöldi atriða í röðinni eða kóðuðum bútum nær hámarki er hópurinn sendur tafarlaust.
- Endurprófunarfærslur sem berast með captcha-hausinu c, of stórar gögnamengingar sem fara yfir bætumörkin fyrir eina hleðslu, og streymisfærslur frá þjóni fara sjálfkrafa fram hjá hleðsluþurrinum og senda sjálfstæðar PUT-fyrirspurnir, sem kemur í veg fyrir að afpöntun streymisfyrirspurnar frá notendaforriti kafi stuttum færslum í sömu hleðslu óviljum.

## Hreyfanleg vottorðageymsla

Fyrir fleiraléns TLS- og QUIC-aðstæður, veitir samning um vottorðahleðslu og kjarnalausa geymslu í einum kjarna:

- Aðskild geymslu- og aðlögun: hio_cert_trait::CertLoader krefst ekki Send-tengingar, svo undirlagið getur beint haldið í þráðbundinn tengingasafn; load tekur við valfrjálsu SNI (skilar CertScope::Default þegar SNI vantar) og styður Exact- og Wildcard-svið.
- Samhliða sameining og útrýming: hio_cert::CertStore er deilt með Rc fyrir hvern kjarna; samhliða köld hleðslur fyrir sama lén eru sameinaðar í eina upprekun með tímastýringu; styður S3-FIFO- og LRU-útrýmingarstefnur, neikvæða geymslu fyrir tóm úrslit og villur, og bakgrunnsreinsun á ákveðnum tímabilum.
- Útrýming án útrunna: þegar útrunnið vottorð greinist, er ExpiredCert sem inniheldur SHA-256-afrit blaðvottorðsins sent til CertLoader::remove, sem kemur í veg fyrir óvart eyðingu nýútgifs vottorðs við samhliða endurnýjun.
- Endurnýting milli samskiptareglna: sama CertStore býr til og geymir TCP- og QUIC-þjónastillingar með resolve_tcp og resolve_quic samkvæmt stilltum ALPN-listum og útfærir SniResolve-viðmót fyrir beina samþættingu við TLS-höndun.

## Mjúk lokun og endurræsingar án truflana

### Lokunarskilaboð og tæming tenginga

Þjónurinn fylgist með truflunar- og lokunarskilaboðum með hio_signal::ShutdownFlag (Server::with_shutdown_flag eða yfirborðið Server::with_ctrl_c):

- Við móttöku skilaboðanna, hættir samstundis að taka við nýjum tengingum, vaktar og lokar óvirkum langvarandi tengingum; jafnframt sendir GOAWAY-ramma til virkra HTTP/2- og HTTP/3-tenginga til að hvetja viðskiptavini til að flytja yfir.
- Bíður þar til ólokaðar fyrirspurnir og virkar streymingar ljúka eðlilega innan drain_timeout-tímamarks, tekur síðan mjúklega eftir eftirstandandi tengingum og lokar ferlinu ef tíminn rennur út.

### Hlý endurrásir á Linux og samþætting við systemd

Með það að markmiði að styðja Linux-arkitektúr með óháðum atburðahringi fyrir hvern kjarna, vinna hio_restart og hio_quic_dcid saman til að ná hýrri endurrás án pakktaps:

- Umferðardeiling á kjarnastigi og TCP-flutningur: hver vinnukjarni hlustar á höfnina með SO_REUSEPORT; á Linux býr KernelRouter til sameiginlegt kort og festir BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) við það. Þegar nýja einingin er tilbúin er active_gen-ættarliðið skipt til að beina nýjum tengingum að nýju ferlinu, en net.ipv4.tcp_migrate_req flytur höndunartengingar sem accept hefur ekki enn tekið við.
- QUIC-stýring byggð á DCID: QUIC-þjónninn kóðar töframynstrið, ættaraldurstöluna og auðkenni vinnukjarnans í áfangatengingarauðkennið DcidRoute. Á uppfærslutímabilinu beinir eBPF-forritið höndunarpökkum með löngum haus að nýju ættarliði og gagnapökkum með stuttum haus sem bera gamla ættarlið aftur til samsvarandi kjarna gamla ferlisins, sem samstarfar með því að senda HTTP/3 GOAWAY til að leiða viðskiptavini í flutning.
- Samhæfingarferli systemd: þjónustueiningin notar Type=notify-stillingu; SdNotify tilkynnir systemd um ástandin Ready, Reloading og Stopping og afhendir BPF-kortsskráarlýsingarorðið með Unix-svæðisnetviðfangi áður en hún tilkynnir gömlu einingunni að þurrka tengingar.
- Varalausn fyrir þróunartölvur og takmarkað umhverfi: á macOS eða í umhverfum án CAP_BPF- / CAP_NET_ADMIN-heimilda færist kerfið sjálfkrafa yfir á að afhenda hlustunarskráarlýsingarorðið með Unix-svæðisnetviðfangi og SCM_RIGHTS (handoff_listener) og lýkur þurrkun tenginga í samstarfi við GOAWAY.

## Smíði þessa vinnusvæðis

Cratesin eru háð keyrsluumhverfinu með `path`-kröfu samhliða skráningar-`version`, þannig að afrit af [hio](https://atomgit.com/net3/hio) verður að vera við hlið þessarar geymslu. `cargo publish` fjarlægir slóðina en heldur útgáfukröfunni, svo staðbundin uppbygging breytir ekki útgáfunni.
