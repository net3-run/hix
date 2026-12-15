# hio_api

Unuigita kadro por HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamika atestila atŝelo kaj fluiga amasprilaborado, konstruita sur la fadana-loka asinka ekzeca medio de hio kaj la [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) kolumna binara kodilo.

Ĉiuj RPC-petoj unuforme uzas PUT; enigoj, eligoj kaj komercaj eraroj estas ĉiuj koditaj per icode. Unuopa peto subtenas multigitajn samtempajn alvokojn kaj servilan fluigan puŝadon, kaj kreskanta enumerado kaj retumila alvokmodulo estas aŭtomate generataj per pura konvencia, senmakria skanado.

## Dezajnaj celoj

- Unuigita plurprotokola servilo: HTTP/1.1 estas provizata defaŭlte, dum TLS, HTTP/2 (tute interne farita QUIC) kaj HTTP/3 estas aktivigeblaj laŭdeziro per funkcioj, elmontrante konsekvencan abstraktecon de rutadado kaj fluigaj respondoj.
- Fadana-loka, ŝlosmilda arkitekturo: Ĝi heredas la laŭkernan ekskluzivan eventaĵa-cirklan modelon de hio; varmaj vojoj ne enkondukas interkernajn ŝlosilojn, atomajn operaciojn aŭ skatoladon per dinamika sendilo, kaj la mezaĵaĵa ĉeno estas monomorfizita dum kompilado.
- Agrupita amasprilaborado kaj multiplikaj fluoj: Subtenas montadon de sendependaj mezaĵaĵoj sur itineroj. Samtempaj alvokoj al la sama itinero estas kunpakitaj en unu PUT; la servilo plenumas ilin samtempe kaj resendas la rezultojn laŭ la ordo de kompletiĝo per eksplicita, kadre delimitita fluado, kaj ankaŭ subtenas senĉesajn servilajn puŝojn por unuopa alvoko.
- Kap-skriva barila mekanismo: la kodgenerilo skanas dum kompilado la interfacaĵajn signaturojn por SetCookie aŭ SetHeader kaj generas RpcHandler::writes_head. La servilo prokrastas la eligon de respondaj kapoj ĝis ĉiuj kap-skrivaj alvokoj finiĝas, poste kunigas la kapojn kaj rekomencas la fluigan eligon.
- Unukerna ŝlosmilda dinamika atestila atŝelo: ŝargas atestilojn laŭdeziro laŭ SNI kaj kunigas samtempajn petojn, subtenante dividadon per ĝeneraligitaj nomoj kaj eksvalidiĝajn revenvokojn. La sama atŝela ekzemplero eldonas respektive TCP- kaj QUIC-servilajn agordojn surbaze de ALPN.
- Pura-konvencia, nula-makra kodogenerado: Uzas Rustan sintaksan analizon por skani la konvencian direktorion kaj publikajn asinkronajn funkciojn, inkrementale konservante funkcian enumeracion kun neniam reuzataj ID-aj kaj disdonilon, kaj generante laŭ-peto arbar-skeletigeblajn JS-modulojn kaj plenas tipdeklaraciojn alinie kun [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Senĉeseja aŭtomata grupigo kaj reprovo de CAPTCHA: La retumila rultempo aŭtomate grupigas mikrotaskojn laŭ vojo; serverflankaj fluaj alvokoj estas sendataj sendepende kaj subtenas nuligon. Kiam estas aktivigita CAPTCHA-stata kodo, pop-upoj ne estas kunigitaj — ĉiu alvoko estas riprovata individue, kun identigiloj resenditaj per petaj kaponoj.
- Seninterrupe restartigo kaj delikata fermado: integras signalon ShutdownFlag por elĉerpi restantajn taskojn, kaj provizas varman restartigon sen perdo de paketoj sub Linux, kunordigite kun systemd, kovrante TCP-migradon kaj kernelnivelan QUIC-rutadojn bazitajn sur DCID-kodado.

## Modularanĝo

Ĉi tiu laborspaco enhavas nur la supranivelan RPC-aron:

- core (hio_api_core): La icode-bazita kernilo por fluaj grupprocesoj, kiu difinas eksplcitajn respondajn kadrojn, statajn kodojn de State, petkontekston de Ctx kaj aliron al ecoj, kachadon de eltiriloj por ĉiu grupo, la skribkap-bariaron de RpcHandler::writes_head, kaj StreamTx.
- cookie (hio_api_cookie): Mezanivelilo por aparato-kukoj kaj eltirilo por DeviceId; unu sola i Cookie portas fikslongan identigilon kaj daton de eldono.
- captcha (hio_api_captcha): Eltirilo por riprovaj identigiloj de Captcha, kiu malkodas la senplenigitan base64url en la kapon c.
- gen (hio_api_gen / hio-api-gen): CLI-ilo por skanado de Rusta sintakso kaj generado de kodo, kiu parsas argumentojn per clap_args kaj produktas iom-post-iom stabilan Func-enumon, serverflankan dissendilon, frontflankajn kodmodulojn kaj tipdeklarojn.
- js: la retumila rultempo _.js, kiu provizas mikrotask-bazitan aŭtokunfandiĝantan grupvagonaron, parsadon de fluaj kadroj, sendependan riprovon de CAPTCHA kaj kromĉenilojn por statkodoj.

## Ergonomio de la backendo

### Nura konvencio, interfaca difino sen makroj

Sekvante la direktorajn konvenciojn de [hpc](https://github.com/i18n-site/hpc), publikaj submoduloj sub la radiko estas skanitaj kaj respondas al vojgrupoj; publikaj async-funkcioj ene de submodulo estas rekte elmontritaj kiel interfacoj, sen postuli procedurajn makro-annotaciojn sur komercaj funkcioj.

Ekzemple, la direktora mapado estas jena:

- La pub mod pub_api en api/mod.rs estas elmontrita kiel la rutadmodulo gen::pub_api
- pub async fn signin en api/auth.rs estas elmontrita kiel interfaco sub tiu grupo.

Parametroj estas aŭtomate klasifikitaj laŭ tipo dum sintaksa parsado:

- Framaj primitivoj kaj teniloj, inkluzive de &Ctx, SetCookie, SetHeader kaj StreamTx, ne estas inkluzivitaj en la frontflanka parametrolisto.
- Ekstraktoroj estas unueforme deklarataj per Ext, ekz. Ext(user): Ext<AuthUser>; komercaj tipoj uzas plenajn vojojn, ekz. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, aŭtomate ekstraktataj de la servila kunteksto.
- Ĉiuj restantaj parametroj estas mapataj al argumentoj de la frontenda voko laŭ deklara ordo, kun la tuta ŝarĝo transsendata kiel icode.

Ekzemplo de komerca funkcio:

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

// Unara voko: preterlasu la duan ĝeneralan parametron kiam ne necesas propra erartipo.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Propraj ekstraktoroj kaj forte tipecigitaj komercaj eraroj.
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

// Interfaco por kaptokap-skribo: markita kiel vera en la generita writes_head kiam la subskribo enhavas SetCookie aŭ SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pasvorto: Stringo,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Returnas CAPTCHA-stata kodon kun opcia defia ŝarĝo.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Negocaj eraroj estas aŭtomate konvertitaj al forte tipecigitaj eraraj kadroj per ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Servilflanka strela puŝo: senĉese eligu enirojn per StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Kiam la kliento malkonektiĝas, sendas eraron; tuj eliru kaj liberigu la supran taskon.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Eltiriloj kaj Interpaĉa Kachado

Samtempaj vokoj en la sama paĉo dividas la petkontekston Ctx. Post kiam ĉefa eltirilo efektivigas Extract, ĝi estas kachita per TypeId en la fadena loka konteksto de tiu paĉo, malhelpante plurajn samtempajn subvokojn redunde demandi pri ensaluta stato aŭ la datumbazo.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract por AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // Rekte interrompu la nunan subvokon per kadra statuskodo.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Barilo de Skribo-Ŝefkapoj kaj Konkura Plenumado

HTTP-respondaj ŝefkapoj devas esti sendataj antaŭ la unua korpa fragmento; alie la servilo ne plu povas elsendi Set-Cookie.

La kodgenerilo produktas RpcHandler::writes_head(&self, func_id: u32) -> bool laŭ la subskriboj de komercaj funkcioj; la servilo ŝanĝas la eliran reĝimon depende de tio, ĉu la grupo enhavas skribo-Ŝefkap-vokojn:

- Por normala grupo sen skribo-Ŝefkap-interfacoj, la plej ekstera meklavilo tuj post skribado elverŝas la HTTP-respondajn ŝefkapojn; subvokoj plenumiĝas konkure kaj resendas kadrojn laŭ ilia finoordo.
- Kiam la grupo enhavas skribo-Ŝefkap-interfacojn, ĉiuj subvokoj ankoraŭ startas konkure, sed la elverŝo de HTTP-respondaj ŝefkapoj estas prokrastita ĝis ĉiuj skribo-Ŝefkap-vokoj finiĝos; kadroj de pli frue finitaj normalaj vokoj estas provizore konservataj en memora bufero. Kiam la lasta skribo-Ŝefkap-voko finiĝas aŭ frue ĉesas, la respondaj ŝefkapoj estas kunigitaj kaj tuj senditaj, la bufero estas malplenigita, kaj rekta fluiga eligo estas reakirita.

### Rutadado, Meklaviloj kaj Startado

La rutadado uzas ĉen-bazitan ĝeneralan kunmetadon, subtenante la kunekziston de ordinaraj HTTP-rutoj kaj grupigitaj grupo-priludaj rutoj; ĉiuj rutoj kaj meklaviloj estas monomorfigitaj dum kompilado, sen kosto de dinamika dispado. Tavoloj estas envolvitaj de la interna al la ekstera laŭ la registroordo; pli poste registritaj tavoloj situas ekstere kaj ricevas petojn unue.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Publika grupo: montu la meklavilon por la aparato-identigila Kuketo
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Aŭtentiga grupo: opcie aldonu sendependan meklavilon antaŭ ol kunigi ĝin kun la ĉefa ruto
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Ordinara HTTP-ruto.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Komunaj eksteraj meklaviloj.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Retkruĝaj aparato-kukoj postulas, ke kredencoj estu eksplicite aktivigitaj
        .with_credential(true)
        // La kaptaĉa ripeta kaponaro postulas eksplicitan permeslistigon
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

La subkuŝa hio_srv::Server provandas eksplicitajn pelilajn enirpunktojn Server::on(core, addr) kaj Server::with_listener(listener); kiam la h3-funkcio estas aktivigita, with_alt_svc kaj serve_h3(app, h3_cfg) ebligas samtempe servi HTTP/1.1, HTTP/2 kaj HTTP/3 sur la sama haveno, kunigante la saman rutadon, meznivelojn kaj malŝaltan flagon.

### Meznivelaj programeroj kaj petaj utilaĵoj

Distilitaj el [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) kaj [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) en fadenlokalajn meznivelojn kaj eltirilojn. Aparatajn kukojn provizas `hio_api_cookie`, ĝeneralecelajn HTTP-meznivelojn `hio_srv_mw`, kaj kaptaĉajn kredencojn `hio_api_captcha`:

- CookieI: uzas unu solan i-kukon, kies valoro estas dek sesbaita aparatoidentigilo plus fiksa karsigna datumo de eldonado; kiam mankanta aŭ malforma, hazardaj baitoj estas generataj kaj liverataj base64url-kode, kun la atributoj HttpOnly, Secure, Path=/, Partitioned kaj maksimuma kvarcenttaga daŭro.
- Aŭtomata renovigo: kiam la datumo de eldonado superas la defaŭltan renovigan intervalon de ~12 tagoj aŭ falas en la estontecon, la sama i estas reeldonita kun ĝisdatigita datumo de eldonado; por petoj ene de la intervalo neniu responda kaponaro estas skribata. Randaj proksigiloj uzas la unuajn 22 signojn kiel stabilan rutadŝlosilon.
- Domaĵa politiko: defaŭlte uzas CookieDomain::AUTO_TLD, kiu eltiras la postan publikan sufiksan etikedon el la petita Host (regulebla per with_tld_level); ankaŭ subtenataj estas CookieDomain::fixed por specita fiksa domajno kaj CookieDomain::HOST_ONLY por limigi la efikon al la nuna Host.
- RealIp: proksigilaj kaponaroj ne estas fideindaj defaŭlte; post alvoko de .trusted(), la vera adreso de la kliento estas determinata laŭ la prioritata ordo CF-Connecting-IP, X-Real-IP, X-Forwarded-For, kun reveno al la adreso de la ĝenra konekto kiam neniu kaponaro kongruas aŭ fidebleco ne estas aktivigita.
- CaptchaToken: legas la base64url-kaptaĉan kredencon el la ripeta kaponaro c kaj enmetas ĝin en la kuntekston por API-verifado.
- Cors: subtenas CorsOrigin::Any, CorsOrigin::Echo, kaj CorsOrigin::Fixed; aŭtomate interkaptas antaŭflugajn petojn de tipo OPTIONS kaj respondas per 204; defaŭlte nur content-type estas permesata, kaj la captcha-kapo estas aldonita per allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: kontrolas la limon de bajtolongo de la petokorpo en la mezlertaĝa stado kaj respondas per 413 Payload Too Large kiam superita.
- TraceLog: kiam la koncerna celo de Informa taglibro estas aktivigita, ĝi registras la metodon, vojon, statuskodon, kunulo-adreson kaj daŭron en mikrosekundoj de ĉiu peto.

## Kajla Protokolo kaj Statuskodoj

### Kadrigado de Petoj kaj Respondoj

La metodo de la peto estas fiksita al PUT; la korpo estas unuopa CallLi kodita per icode:

- id_li: listo de voksinsekvoj; la voksinsekvoj estas unikaj ene de la sama loteto.
- func_li: Listo de ordinaloj de la funkcioj laŭ la enumo
- arg_li: Listo de bajtaj ŝarĝoj koditaj per icode por la koncernaj argumentoj

La respondo donas HTTP 200, uzante eksplícitan kadrigadon bazitan sur longo ene de HTTP/1.1 Transfer-Encoding: chunked aŭ en la DATA-fluo de HTTP/2 kaj HTTP/3; la parsado estas sendependa de la limoj de segmentado en la transporta tavolo:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Ene de la sama loteto, malsamaj call_id-oj estas reskrib

### Definoj de statuskodoj

La subkuŝa reprezentado uzas u8 por la statuso de unuopa voko; la kadro rezervas la jenajn semantikojn:

- Ok: Unara voko sukcesis; la utila ŝarĝo estas la icode-oktoj de la revenvaloro
- StreamItem: Unu fluanta datumero; la utila ŝarĝo estas la icode-oktoj de la ero-tipo
- StreamEnd: La fluado normale finiĝis; la utila ŝarĝo estas malplena
- Err: Eraro de la komerca tavolo estis redonita; la utila ŝarĝo estas la icode-oktoj de la erarotipo de la finpunkto
- Captcha: Homara kontrolo estas postulata; la utila ŝarĝo estas opcia defia dateno de Captcha
- NeedSignin: Ne ensalutita aŭ la sesio elpoviĝis
- NoPermission: Nesufiĉaj permesoj
- RateLimit: Kvota limo estis aktivigita
- MissFunc: Funkcia ordinalo ne trovita aŭ estis malkomisiita
- ArgsInvalid: malsukceso dekodi la petkorpon, enirajn argumentojn aŭ la Captcha-petkapon.
- BatchLimit: La nombro de vokoj aŭ la utila ŝarĝo po grupo superis la limon
- Internal: Neatendita interna servila eraro
- MiddlewareErr: Mezanaro rifuzis aŭ malsukcesis plenumiĝi

### Reproviga mekanismo de Captcha

Kiam pluraj samtempaj subvokoj samtempe aktivigas Captcha, la antaŭflanko ne kunigas la Captcha-petojn; anstataŭe, ĝi sendepende vokas la de la uzanto registritan asinkronan Captcha-funkcion por ĉiu call_id, kaj poste resendas unu solan PUT-peton, kiu portas la base64url-kredentaĵon en la HTTP-peta kaptilo `c` rekte al la servilo.

## Generado de kodo kaj iama evoluo

### Skanado kaj argumentoj de la komandlinio

La komandlinia ilo parsas argumentojn per clap_args kaj skanas publikajn modulojn kaj funkciojn sub specifita fonta direktorio:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Poza argumento: vojo al la fonta direktorio de la Rust-API (enhavanta mod.rs aŭ lib.rs).
- --rs: Eliga direktorio por generitaj Rust-enumoj, vojruliĝoj kaj la dissendilo
- --js: Eliga direktorio por generitaj antaŭflankaj kodiloj, finpunktaj funkcioj kaj tipo-deklaroj
- --runtime: Importa vojo al la antaŭflanka rultempo en la generita kodo; defaŭlte estas ./_.js
- --icode-pkg: la nomo de la import-pakaĵo por la baza icode-rultempo en la generita kodo; defaŭlte estas @i18n.site/icode.
- --bigint-type: mapas specifitan tipan aliaĵon al la BigInt-kodilo (u64n aŭ i64n); subtenas per komoj apartigitajn valorojn aŭ ripetajn flagojn.

### Iame stabilaj enumoj kaj generado de argument-strukturoj

Ĉiu skanado unue legas la ekzistantajn generitajn dosierojn kaj alĝustigas la numeradon laŭ la plena nomo de la funkcio; novaj funkcioj ricevas la sekvan sinsekvan numeron, forigitaj funkcioj konservas sian numeron kiel komentan rezervilon, kiu neniam estas reakirita, kaj reakirita funkcio kun la sama nomo plu uzas sian originan numeron, certigante protokolan kongruecon inter versioj dum grizaj eldonoj kaj rapidaj restartigoj:

```rust
// NE REDAKTU, GENERITE DE hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Por argumentoj de komercaj funkcioj (krom kadraj parametroj), la jenaj reguloj aplikiĝas aŭtomate:

- Nul komercaj argumentoj: sendu rekte malplenan enhavon; neniu strukturo estas generita.
- Unuopaj komercaj argumentoj, kiuj jam estas propra strukturo: reuzu tiun strukturon rekte.
- Unuopaj skalaj, ujojaj aŭ enumaj eniraj parametroj, same kiel plurparametraj funkcioj, aŭtomate sintezas kaŝitan eniran strukturon en la generita dosiero por porti la postajn notaciojn de icode-metainformoj, tiel ke oni povas facile aldoni opcionajn parametrojn ĉe la fino poste sen rompi kongruecon kun malnovaj klientoj.
- Se komerca funkcio akceptas argumentojn kiel &str aŭ &[u8], la generita argumenta strukturo aŭtomate portas vivtempajn parametrojn kaj pruntas el la petbufero per senkopia malkodigo; sekvaj konsekvaj Option-parametroj estas aŭtomate notitaj per icode-markiloj por defaŭltaj valoroj.

### Sekvado kaj kontrolo de atingebleco de tipoj

La skanilo komencas ĉe la radaj interfacaĵaj tipoj elmontritaj de ĉiu vojo kaj spuras malsupren tra argumentoj, revenvaloroj, StreamTx-elementoj kaj komercaj eraroj por sekvi proprajn strukturojn, enumojn kaj tipajn aliaĵojn referencitajn tra moduloj kaj la laborspaco:

- Nur tipoj efektive atingeblaj el la interfacaĵo estas generataj; internaj privataj datumstrukturoj ne estas elmontritaj al la antaŭflanko.
- Ĝeneraj strukturoj estas monomorfigitaj laŭ la argumentaj tipoj de ĉiu interfacaĵo; tipaj aliaĵoj estas travideble solvataj.
- Kampnivaj atributoj por preterirado kaj konstanta defaŭlto estas sinkronigitaj; se defaŭlta valoro enhavas kompleksan esprimon, kiu ne estas taksinda statike, eraro dum skanado estas raportata.
- Por entjeraj tipoj bezonantaj plenan sesdek-kvarbitan precizecon, --bigint-type mapas specifitan aliaĵon al la kodilo BigInt por eviti precizezperdon pro duobleprecizaj floskomaj nombroj de retumiloj.
- Se atingebla propra tipo mankas la icode-derivaĵojn Encode aŭ Decode, la skanfazo raportas eraron kun la ekzakta dosierpado.

### Strukturo de JS-artefaktoj kaj transdono de komentoj

Sekvante la stilon de statika kompilado de [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), la genero de antaŭflanka kodo estas efektivigita en pura Rusto sen dependeco de gastiga Node- aŭ Bun-runtenco:

- Strukturoj kaj tuploj konservas sian kompaktan poziciajn-araran reprezenton; dum kompilo, plurfoje uzataj naturaj kombinatoroj estas elprenitaj en la komunalajn _e.js kaj _d.js; tipoj kun sama flosilsignaturo estas aŭtomate re-eksportitaj por reuzo, kio ebligas al la pakilo arboretran senpezigon laŭbezone.
- Konstanta objekto de kampaj indeksoj estas generata samtempe kun ĉiu strukturo, subtenante kaj araran malkonstruadon kaj nombazitan kampaliron per indeksoj, sen ajna kosto pro objekta ĉirkaŭado.
- Enumoj sen ŝarĝo generas nomitajn entjerajn konstantajn objektojn; enumoj kun ŝarĝo generas distingitajn tuplajn uniojn; komercaj eraraj enumoj kaj strukturoj estas aŭtomate ligitaj al la erarmalkodilo de la kongrua alvoko.
- Ĉiu interfacaĵa dosiero importas la bazajn alvokajn primitivojn el ./_.js, aŭtomate ligante la funkcion-ID-on, enigan kodilon, eligan malkodilon kaj erarmalkodilon.
- Ĝi ankaŭ sinkrone generas kompletajn .d.ts-deklarajn dosierojn, uzante nomitajn tuplojn de TypeScript por konservi ĉiujn kampnomojn, konstantajn tipojn de kampaj indeksoj kaj difinojn de enum-variantoj.
- Ĝi elprenas dokumentajn komentojn el la Rust-fontkodo kaj aŭtomate transdonas ilin al funkcioj, parametroj, strukturoj, kampoj kaj enum-variantoj en la generitaj .js- kaj .d.ts-dosieroj.

## Frontenda ergonomieco

### Konfiguro de la runtime

La frontenda runtime ./_.js eksportas State, StatusError kaj la jenajn medio-konfigurajn kromĉenĝojn:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Agordu la API-bazan adreson aŭ la rutpafikson
setBase('/api')

// Opcie: ĝustigu la gruplimon (defaŭlte: ĝis 64 eroj kaj 256 KiB por grupo).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Registru asinkronan logikon por la CAPTCHA-pop-up; ĉiu aktivigo invokas ĝin aparte, sen kunfandiĝo
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Registru tutgloban kromĉenĝon por statuskodoj; la revena valoro povas servi por malaboniĝo.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Komercaj alvokoj kaj aŭtomata grupado

Generitaj frontendaj funkcioj kondutas idente kiel ordinaraj asinkronaj funkcioj; la runtime tenas atendan vicon por ĉiu rutpado kaj subtenas la transdonon de signalo kaj kapo per laŭvola fina parametro:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Alvokoj al la sama rutpado ene de la sama eventciklo estas aŭtomate kunfandataj en unu PUT-ordo per mikrotaskoj
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Kampoj povas esti alireblaj per detruktado aŭ per struktura indekso-konstantoj, sen pliaj envolvaj objektoj
const [uid, name] = user
console.log(uid, name, user[User.name])

// Forte tipecigitaj komercaj eraroj estas aŭtomate malkodigitaj kaj poste ĵetataj
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Serverflanka fluanta sendado revenas AsyncIterable kaj subtenas aktivan nuligon per AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Reguloj

- Unaraj vokoj sur la sama vojo estas metataj en vicon, kaj mikrotasko estas planita por la unua elemento por masive malplenigi la vicon; kiam la nombro de elementoj en la vico aŭ la nombro de koditaj baitoj atingas la limon, la grupo estas tuj sendata.
- Rekomencitaj vokoj portantaj la CAPTCHA-ĉepstron c, trograndaj ŝarĝoj superantaj la bajtan sojlon de unuopa grupo, kaj serverflankaj fluaj vokoj aŭtomate preterpasas la grupan vicon kaj eldonas sendependajn PUT-petojn, por preventi ke frontflanka nuligo de flua peto hazarde interrompu mallongajn vokojn en la sama grupo.

## Dinamika atestila kaŝmemoro

Por plurdomajnaj TLS- kaj QUIC-scenaroj, ĝi provizas kontrakton pri ŝargado de atestiloj kaj senŝlosilan unukernan kaŝmemoron:

- Sendependa konservada adaptiĝo: hio_cert_trait::CertLoader ne postulas Send-limon, do la suba tavolo povas rekte teni fadenlokan konektpuŝon; load akceptas opcionan SNI (redonas CertScope::Default kiam SNI forestas) kaj subtenas la amplekojn Exact kaj Wildcard.
- Samtempa kunigo kaj forigo: hio_cert::CertStore estas dividata per per-kerna Rc; samtempaj malvarmaj ŝargoj por la sama domeno estas kunigitaj en ununuran supran prenon kun tempolima regado; subtenas la forigpolitikojn S3-FIFO kaj LRU, negativan kaŝmemoron por malplenaj rezultoj kaj eraroj, kaj periodan fonan purigon.
- Forigo sekura kontraŭ eksvalidiĝo: kiam detektas eksvalidiĝintan atestilon, ExpiredCert enhavanta la SHA-256-impreson de la folia atestilo estas transdonita al CertLoader::remove, por preventi hazardan forigon de ĵus eldonita atestilo dum samtempa renovigo.
- Interprotokola reuzo: la sama CertStore generas kaj kaŝmemoras TCP- kaj QUIC-serverajn agordojn per resolve_tcp kaj resolve_quic laŭ la agorditaj ALPN-listoj, kaj efektivigas la interfacon SniResolve por rekta integriĝo kun la TLS-manpremo.

## Gracia malŝalto kaj seninterrupciaj restartigoj

### Malŝaltaj signaloj kaj elĉerpiĝo de konektoj

La servero monitoras interrompajn kaj terminajn signalojn per hio_signal::ShutdownFlag (Server::with_shutdown_flag aŭ la fasado Server::with_ctrl_c):

- Ricevinte la signalon, tuj ĉesi akcepti novajn konektojn, voki kaj fermi inaktivajn longdaŭrajn konektojn; samtempe sendi GOAWAY-kadrojn al aktivaj HTTP/2- kaj HTTP/3-konektoj por sciigi la klientojn, ke ili migru.
- Atendi, ke subprocesantaj petoj kaj aktivaj fluoj nature finiĝu ene de la periodo drain_timeout, poste gracie repreni la restantajn konektojn kaj termini la procezon je tempoelfino.

### Linuksa varma restartigo kaj integriĝo kun systemd

Celante linuksan arkitekturon kun sendependaj event-cikloj por ĉiu kerno, hio_restart kaj hio_quic_dcid kunlaboras por realigi varman restartigon sen paketa perdo:

- Kernalsupra trafika divido kaj TCP-migrado: ĉiu labor-kerno aŭskultas sur la porto per SO_REUSEPORT; sub Linux, KernelRouter kreas komunan mapon kaj alkroĉas BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Kiam la nova instanco estas preta, la active_gen-generacio estas ŝanĝita por direkti novajn konektojn al la nova procezo, dum net.ipv4.tcp_migrate_req migras manŝanĝajn konektojn, kiujn accept ankoraŭ ne prenis.
- DCID-bazita QUIC-rutado: la QUIC-servero enkodas la magian version, la generacian numeron kaj la identigon de la labor-kerno en la celkonektan identigilon DcidRoute. Dum la ĝisdatiga fenestro, la eBPF-programo direktas manŝanĝajn paketojn kun longaj kapoj al la nova generacio kaj datumpaketojn kun mallongaj kapoj, kiuj portas la malnovan generacion, reen al la koresponta kerno de la malnova procezo, kiu kunlaboras per elsendo de HTTP/3 GOAWAY por gvidi klientan migradon.
- Koordinada fluo de systemd: la servounuo uzas la reĝimon Type=notify; SdNotify raportas al systemd la statojn Ready, Reloading kaj Stopping, kaj transdonas la dosier-deskrivilon de la BPF-mapo per Uniksa domajna soketo antaŭ ol sciigi la malnovan instancon pri drainigo.
- Retropreno por disvolvmaŝinoj kaj limigitaj medioj: sub macOS aŭ en medioj sen la privilegioj CAP_BPF / CAP_NET_ADMIN, la sistemo aŭtomate falas al transdono de la aŭskulta dosier-deskrivilo per Uniksa domajna soketo SCM_RIGHTS (handoff_listener) kaj kompletigas la drainadon de konektoj kune kun GOAWAY.

## Konstruado de ĉi tiu laborspaco

La kargoj dependas de la rultempo tra `path`-postulo, kune kun registra `version`, do elŝuto de [hio](https://atomgit.com/net3/hio) devas troviĝi apud ĉi tiu deponejo. `cargo publish` forigas la `path`-postulon kaj konservas la `version`-postulon, do la loka aranĝo ne ŝanĝas la eldonon.
