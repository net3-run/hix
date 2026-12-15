# hio_api

Frèama aonaichte HTTP (HTTP/1.1, HTTP/2, HTTP/3), caiseading teisteanais dinimeach, agus pròiseachd bhaide sruthaich, togte air an àite-obrach asioncronach thread-àiteach hio agus an codec dà-figearach colbhach [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Gach iarrtas RPC a' cleachdadh PUT gu co-ionann; thèid ionntairtean, toraidhean, agus mearainn gnothaich uile a chòdachadh le icode. Tha gach aon iarrtas a' taicearrachd iomghladh gèilltean co-thaobhach agus put sruthaich taobh an fhrithealaiche, agus thèid enum àraidh agus module gairt taobh a' bhrausaire a ghineadh gu fèin-ghine tro sganadh stèidhichte air dòigh-luaidh glan, gun mhacro.

## Amasan Dealbhadh

- Frithealaiche ioma-èifeachd aonaichte: bidh HTTP/1.1 ri fhaotail gu ìre toisichte, fada TLS, HTTP/2 (QUIC gu tur taighe), agus HTTP/3 air an cùiseadh air iarraidh tro feartan, a' sealltainn abstracadh stèidhachaidh slighe agus freagairt sruthail cunbhalach.
- Àrd-structar gun chràmhachan na dhìlseachd don thrèid: Tha e a' leantainn modail lùb-tharraidhean ghoillean-eisimeil gach cràdh bho hio; cha bhi slighean teth a' toirt a-steach cràmhachan eadar-chrèid, obrachaidhean atomach, no bogsaichidh puist dhealbhadh-dinamach, agus tha slabhraidh meadhan-àmhainnean air a monomorphachadh aig ùine co-dhèanadh.
- Pròiseasadh trì-ri-ri iomlan agus sruthadh ioma-phaidseach: Tha e a' cur taic ris an stàladh meadhan-àmhainnean eisimeil air slighean. Tha gairmean co-fhillte don aon shlìodha air an pacadh a-steach do aon PUT; tha an searbhag a' caiseachd iad gu co-fhillte agus a' sgrìobhadh air ais ann an òrdugh crìochnachaidh tro shruthadh crann-ghearr soilleir, fhad 's a tha e cuideachd a' cur taic ris toir a-mach leantainneach taobh a' shearbhag airson aon ghairm.
- Meacanachd sgàil-sgrìobhadh-cinn: Tha an gineadair-còd a' sganadh foirmheanan eadar-aghaidh aig ùine co-dhèanadh airson SetCookie no SetHeader agus a' gineachd RpcHandler::writes_head. Tha an searbhag a' cur air ais sgaoileadh ceàrnan freagairt gus an bi gach gairm sgrìobhadh-cinn air a crìochachadh, an uair sin a' cur ceàrnan ri chèile agus a' toiseachadh a-rithist a' sruthadh a-mach.
- Cìs-cleachdaidh-dinamach gun chràmhachan aon chrèid: Bidh e a' luchdachadh às am faighneadh le SNI agus a' cur ri chèile gairmean co-fhillte, a' cur taic ris an co-roinn le luathag agus gluaisidhean crìch. Bidh an aon earrach cìs a' toirt a-mach cumhachan searbhag TCP agus QUIC fa leth stèidhichte air ALPN.
- Ginealachd còid glan-conbhainn, gun mhacro: Bidh e a' cleachdadh parsadh sintice Rust airson an roinn-conbhainn is funcshnan async poibliche a sganadh, a' cumail gu sealltainneach air liostaichean funcshnan le IDan nach eil air an ath-choimhead a-riamh agus air seachadair, agus a' gineachd mòdhan JS a ghabhas crann-shèideadh a rèir feum is clàraichean seòrsaichean slàn co-chosmleach le [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Bataichean fèin-obrachail gun bheàrn agus ath-chur CAPTCHA: Bidh àrainneachd-ruith a’ bhrobhsair a’ bataicheachadh micreasgìrean gu fèin-obrachail a rèir slighe; thèid gairmean sruthaidh air taobh an fhrithealaiche a chur gu neo-eisimeileach agus tha iad a’ toirt taic do chur às. Nuair a thèid còd-staid CAPTCHA a thionndadh air, cha tèid am pasganan aonachadh—thèid gairm gach fear a-rithist fa leth, le dearbhadh-airgid air a tilleadh tro cheann-lìn an iarrtais.
- Ath-thòiseachadh gun bhriseadh agus dùnadh grinn: tha e a’ cothlamadh comharra ShutdownFlag airson drèanaidh, agus a’ toirt seachad sruth ath-thòiseachaidh theth gun chall pacaidean air Linux ann an co-òrdanachadh le systemd, a’ còmhdach gluasad TCP agus ruitheadaireachd QUIC aig ìre an eanchainn stèidhichte air còdachadh DCID.

## Cruth nam modalan

Chan eil an t-àite-obrach seo ach a’ gabhail a-steach an t-sreath RPC àrd-ìre:

- core (hio_api_core): An eanchainn phrìomhail airson pròiseasadh-bataichean sruthaidh stèidhichte air icode, a’ mìneachadh frèamadh soilleir fhreagairtean, còdan-staid State, co-theacsa iarrtais Ctx agus ruigsinneachd air maoinnean, stòradh-cach a’ ghlacair airson gach batach, bacaidh RpcHandler::writes_head airson ceann-sgrìobhaidh, agus StreamTx.
- cookie (hio_api_cookie): Meadhan-bhàraiche Cookie inneil agus glacadair DeviceId; tha comharra le fad seasmhach agus ceann-latha foillseachaidh aig aon i Cookie.
- captcha (hio_api_captcha): Glacaidair dearbhadh-airgid airson ath-chur CAPTCHA, a’ de-chòdachadh base64url gun lìonadh ann an ceann-lìn c.
- gen (hio_api_gen / hio-api-gen): Ullachadh CLI airson sgrùdadh sintacs Rust agus gineadh còd, a phàirteas argamaidean tro clap_args agus a dh’fhàsas enum Func a tha seasmhach gu ìre, dìreachair air taobh an fhrithealaiche, modailean codec aghaidh, agus dearbhaidhean seòrsa.
- js: Àrainneachd-ruith taobh a’ bhrobhsair _.js, a’ toirt seachad sreath-bhataichean fèin-cho-aonachaidh stèidhichte air micreasgìrean, de-chòdachadh fhrèamaichean sruthaidh, ath-chur CAPTCHA neo-eisimeileach, agus easgannan còd-staid.

## Èifeachdas an t-sreath chùil

### Mìneachadh eadar-aghaidh stèidhichte air co-chòrdadh glan, gun mhacraichean

A’ leantainn chleachdaidhean treòir [hpc](https://github.com/i18n-site/hpc), thèid fo-mhodalan poblach fon fhreumh a sgrùdadh agus iad a cho-fhreagairt ri buidhnean slighe; thèid gnìomhan async poblach taobh a-staigh fo-mhodail a nochdadh gu dìreach mar eadar-aghaidhean, gun bheilear ag iarraidh leabhraichean-macra obrachail air gnìomhan gnìomhachais.

Mar eisimpleir, seo mar a tha an treòir air a mhapadh:

- Thèid pub mod pub_api ann an api/mod.rs a nochdadh mar am modail ruitheadaireachd gen::pub_api
- Thèid pub async fn signin ann an api/auth.rs a nochdadh mar eadar-aghaidh taobh a-staigh a’ bhuidhne sin.

Thèid paramadairean a rangachadh gu fèin-obrachail a rèir seòrsa rèidh de-chòdachadh sintacs:

- Chan eil prìomh-eileamaidean agus làimhsealaichean a’ fhrèam, a’ gabhail a-steach &Ctx, SetCookie, SetHeader, agus StreamTx, air an gabhail a-steach ann an liosta paramadairean an aghaidh.
- Tha nì-ghabhalairean air an dearbhadh aon-ghnàthach tro Ext, m.e. Ext(user): Ext<AuthUser>; bidh seòrsan gnìomhachais a' cleachdadh slighean slàn, m.e. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, air an glacadh gu fèin-ghluasadach leis an t-sunndachd taobh an neach-seirbheis.
- Tha na paramadairean a tha air fhàgail uile air an mapadh gu argamaidean gairm a' chòmhnaidh-aghaidh ann an òrdugh an dearbhaidh, leis an t-èadard iomlan air a chur seachad mar icode.

Eisimpleir de ghnìomh gnìomhachais:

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

// Gairm aon-earrann: leig seachad an dàrna pharamadair choitcheann nuair nach eil feum air seòrsa mearachd gnàthaichte.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Nì-ghabhalairean gnàthaichte agus mearachdan gnìomhachais làidir-shònrachail.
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

// Eadar-aghaidh sgrìobhaidh-mullach: comharraichte mar fìor anns an writes_head a chaidh a ghineadh nuair a tha SetCookie no SetHeader san fhoirmle.
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // A' tilleadh còd staid CAPTCHA le èadard dùbhalach roghnach.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Tha mearachdan gnìomhachais air an tionndadh gu fèin-ghluasadach gu framan mearachd làidir-shònrachail tro ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Putadh srutha taobh an neach-seirbheis: cur a-mach clàran gu leanbhail tro StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Nuair a bhrist an neach-cleachdaidh an ceangal, a' tilleadh mearachd bho send; falbh gu h-innsgedheil agus saor an tasg os a cionn.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Nì-ghabhalairean agus Cnàimh-chumail Taobh a-staigh Baidh

Tha gairmean choimeasach san aon bhaidh a' roinn sunndachd iarrtais Ctx. Nuair a tha nì-ghabhalaire gnàthaichte a' cur an gnìomh Extract, tha e air a chnàimh-chumail a-rèir TypeId san t-sunndachd earrainn-foirceimh taobh a-staigh na baidh sin, a' cur casg air iomadh fo-gairm choimeasach bhith a' faighneachd gu mì-chòrdail do staid log-a-steach no don bhàs-ràimh.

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
      // Fàg an fo-ghairm làithreach sa bhad le còd-staid na frèama.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Bacadh Ceann-sgrìobhaidh agus Co-ghleus

Feumar ceann-sgrìobhaidhean freagairt HTTP a chur mus tèid a' chiad bhloc-cuirp a chur; air neo, chan urrainn don fhrithealaiche Set-Cookie a chur a-mach tuilleadh.

Gineas an gineadair-còd RpcHandler::writes_head(&self, func_id: u32) -> bool stèidhichte air comharran gnìomhan gnìomhachais; bidh am frithealaiche ag atharrachadh modh-toraidh a rèir a bheil gairmean write-head sa bhaidse:

- Airson baidse àbhaisteach gun eadar-aghaidhean write-head, bidh am middleware as àirde a' sruthadh ceann-sgrìobhaidhean freagairt HTTP sa bhad an dèidh an sgrìobhadh; bidh fo-ghairmean a' ruith còmhla agus a' sgrìobhadh frèaman air ais ann an òrdugh crìochnachaidh.
- Nuair a tha eadar-aghaidhean write-head sa bhaidse, bidh a h-uile fo-ghairm fhathast a' tòiseachadh còmhla, ach thèid sruthadh cheann-sgrìobhaidhean freagairt HTTP a chur dheth gus an crìochnaich gach gairm write-head; bidh frèaman bho ghairmean àbhaisteach a chrìochnaich na bu tràithe air an stàladh ann am bufer-cuimhne. Nuair a chrìochnaicheas no a dh'fhalbh an gairm write-head mu dheireadh tràth, thèid na ceann-sgrìobhaidhean freagairt a mheasgachadh agus an cur sa bhad, thèid am bufer a dhraenadh, agus thèid toradh sruthach dìreach a chur air bhog a-rithist.

### Ruitheadaireachd, Middleware, agus Tòiseachadh

Tha an ruitheadaireachd a' cleachdadh togail choitcheann stèidhichte air slabhraidh, a' toirt taic do cho-shìnte slighean HTTP sìmplidh agus slighean giullachd-baidse buidhne; thèid a h-uile slighe agus middleware a mhonomorfachadh aig àm co-dhèanaimh gun chosgais sgaoilidh dhinimigeach. Bidh sreathan a' cuairteachadh bhon taobh a-staigh chun taobh a-muigh ann an òrdugh clàraidh; bidh sreathan a chaidh a chlàradh nas an dàimhe air an taobh a-muigh agus a' faighinn iarrtasan an toiseach.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Buidheann phoblach: cuir am middleware Cookie airson a' mhearcair-innleachd air bhog
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Buidheann dheimhneachd: ceangail middleware neo-eisimeileach gu roghnach mus tèid a mheasgachadh ris a' phrìomh shlighe
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Slighe HTTP àbhaisteach.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware co-roinnte a-muigh.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Feumaidh cookean inneal thar thùsan creideas a bhith air an comasachadh gu soilleir
        .with_credential(true)
        // Feumar an ceann-riaghailt ath-dhèanamh captcha a chur air liosta-cheadachaidh soilleir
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

Tha an t-ùrlàr hio_srv::Server a' toirt seachad puingean-tòiseachaidh soilleir don dràibhear: Server::on(core, addr) agus Server::with_listener(listener); nuair a tha an comas h3 air a chomasachadh, leigidh with_alt_svc agus serve_h3(app, h3_cfg) le HTTP/1.1, HTTP/2, agus HTTP/3 a bhith air an seirbheiseachadh aig an aon phort aig an aon àm, a' co-roinn an aon ruitheadaireachd, meadhan-bhàraichean, agus comharra dùnaidh.

### Meadhan-bhàraichean agus Innealan Iarrtais

Air am biathadh bho [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) agus [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) gu meadhan-bhàraichean agus tarraingearan ionadail snàithlean. Tha cookean inneal air an toirt seachad le `hio_api_cookie`, meadhan-bhàraichean HTTP coitcheann le `hio_srv_mw`, agus creideasan captcha le `hio_api_captcha`:

- CookieI: Cleachdaidh e aon chooke i aig a bheil luach de shònrachadh inneal sia-deug-bhìot agus ceithir caractaran stèidhichte mar cheann-latha foillseachaidh; nuair nach eil e ann no gu bheil e mì-riaghailteach, thèid baithean air thuaiream a ghineadh agus a lìbhrigeadh ann an cruth base64url, le feartan HttpOnly, Secure, Path=/, Partitioned, agus ùine-riaghlaidh as motha ceithir ceud latha.
- Ùrachadh fèin-obrachail: nuair a bhios an ceann-latha foillseachaidh nas fhaide na an raon ùrachaidh àbhaisteach ~12-latha no nuair a bhios e san àm ri teachd, thèid an aon i a chur a-mach a-rithist le ceann-latha foillseachaidh ùraichte; cha sgrìobhar ceann-riaghailt freagairt airson iarrtasan taobh a-staigh an raoin sin. Cleachdaidh pròiseadairean oirbh na 22 caractar tùsail mar iuchair ruitheadaireachd stèidhichte.
- Pòlas raoin: mar àbhaist, cleachdaidh e CookieDomain::AUTO_TLD, a bhios a' tarraing an leubail suifìcs phoblach mu dheireadh à Host an iarrtais (faodar a ghlacadh le with_tld_level); tha CookieDomain::fixed airson raoin shuidhichte agus CookieDomain::HOST_ONLY gus cuingealachadh ris an Host làithreach air an taic cuideachd.
- RealIp: Cha bheil earbsa aca ann an ceann-riaghailtean pròiseadair mar àbhaist; às dèidh .trusted() a ghairm, thèid seòladh fìor an neach-cleachdaidh a dhearbhadh a rèir òrdugh prìomhachais CF-Connecting-IP, X-Real-IP, X-Forwarded-For, le tilleadh gu seòladh ceangal a' cho-obraiche nuair nach eil ceann-riaghailt a' freagairt no nuair nach eil earbsa air a chomasachadh.
- CaptchaToken: Leughaidh e creideas captcha base64url bhon cheann-riaghailt ath-dhèanamh c agus cuiridh e a-steach e don cho-theacsa airson dearbhadh API.
- Cors: tha e a' cur taic ris CorsOrigin::Any, CorsOrigin::Echo, agus CorsOrigin::Fixed; gheibh e ro-iarrtasan preflight OPTIONS a-mach gu fèin-ghluais agus thilleidh e 204; gu àbhaisteach chan eil ach content-type ceadaichte, agus tha ceann captcha air a chur ris tro allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: deimhnicheas e crìoch fad byte an t-suirbhe aig ìre an middleware, agus thilleidh e 413 Payload Too Large nuair a bhios e os cionn.
- TraceLog: nuair a bhios an targaid log Info co-fhreagarrach air a chur an sàs, clàraichidh e dòigh, slighe, còd staitis, seòladh an cho-dhàimh, agus fad ann am microsecond gach suirbhe.

## Pròtacal an Uèir is Còdan Staitis

### Framing Suirbhe is Freagairt

Tha dòigh an t-suirbhe stèidhichte gu PUT; is e CallLi singilte le icode a th' anns an t-suib:

- id_li: liosta àireamhan seicheim glan; tha àireamhan seicheim sònraichte taobh a-staigh an aon baidis.
- func_li: Liosta àireamhan ordinal enum nam gnìomhan
- arg_li: Liosta cèilean byte le icode airson na h-argamaidean co-fhreagarra

Thilleidh am freagairt HTTP 200, a' cleachdadh framing fad soilleir taobh a-staigh Transfer-Encoding: chunked de HTTP/1.1 no sruth DATA de HTTP/2 agus HTTP/3; tha parsadh neo-eisimeach bho chrìochan eagrachadh an ìre iomraidh:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Taobh a-staigh an aon baidis, sgrìobhar call_ids eadar-dhealaichte air ais ann an òrdugh crìochnachaidh fìor; bidh ceann-làimhe streaming air thaobh an fhrithealla a' toirt a-mach iomadh frama StreamItem leantaichte airson an aon call_id, le frama StreamEnd no frama mearachh a leanas. Nuair a tha call_id 0, tha e a' ciallachadh mearachd framing aig ìre na baidis, leithid millidh dheidheadh, osail àireimh, no meud os cionn na crìche.

### Mìneachadh nan Còdan Staitis

Tha an riochdachadh bunas a' cleachdadh u8 airson staitis gach glan; glèidhidh am frèam na ciall a leanas:

- Ok: chaidh glan unair gu soirbheachail; 's e bytean icode an luach a thilleadh a th' anns a' phayload
- StreamItem: earbsa-dàta streaming aon; 's e bytean icode seòrsa an iarbaibh a th' anns a' phayload
- StreamEnd: chaidh an streaming a chrìochnachadh gu àbhaisteach; tha am payload falamh
- Err: mearachd aig ìre gnìomhachais air a thilleadh; 's e bytean icode seòrsa mearachd a' cheann-làimhe a th' anns a' phayload
- Captcha: feumar dearbhadh daonna; 's e dàta dùbhail captcha roghnach a th' anns a' phayload
- NeedSignin: chan eil thu air a-steach no dh'fhalbh an seisean
- NoPermission: Ceudanachd neo leòn
- RateLimit: chaidh crìoch rèite a bhrùgh
- MissFunc: chan eil ordinal a' ghnìomh air a lorg no chaidh e à seirbheis
- ArgsInvalid: millidh dheidheadh an t-suirbhe, na h-argamaidean ann, no ceann captcha an t-suirbhe.
- BatchLimit: chaidh àireimh glan no meud payload gach baidis os cionn na crìche
- Internal: mearachd fhrithealla a-staigh nach robh dùil ris
- MiddlewareErr: dh'fhaigh an middleware a chur às no dh'fhuiling e gu cur an gnìomh

### Mèacanais Ath-ghoirid Captcha

Nuair a ghlas fo-ghairmean co-ama Captcha aig an aon àm, chan aonaich an t-eadar-aghaidh nan fianais Captcha; an àite sin, thèid an gnìomh async captcha a chaidh a chlàradh le an neach-cleachdaidh a ghairm gu neo-eisimeach airson gach call_id, an uair sin cuirtear aon iarrtas PUT a-rithist a' toirt an creideas base64url ann am ceann iarrtais HTTP `c` gu dìreach don fhrithealaiche.

## Gineadh Còd agus Leasachadh Inntinnach

### Sganadh agus Argamaidean CLI

Tha an uisgean-cuid CLI a' luathachadh argamaidean tro clap_args agus a' sganadh modulan agus gnìomhan poblach fo dhireactòir tùs sònraichte:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argamaid shuidheachaidh: slighe chun dhireactòir tùs API Rust (a' toirt mod.rs no lib.rs).
- --rs: Direactòir tursainn airson enums Rust a chaidh a ghineadh, ceanglaichean slighe, agus an seachadaire
- --js: Direactòir tursainn airson codecs eadar-aghaidh a chaidh a ghineadh, gnìomhan ceann-phuing, agus glaochadh seòrsa
- --runtime: Slighe thigeadh airson an runtime eadar-aghaidh sa chòd a chaidh a ghineadh; co-dhiùil: ./_.js
- --icode-pkg: Ainm pacaid thigeadh airson an runtime bunaiteach icode sa chòd a chaidh a ghineadh; co-dhiùil: @i18n.site/icode.
- --bigint-type: Maidsich alais seòrsa sònraichte gu codec BigInt (u64n no i64n); taic ri luachan air an sgaradh le comas no bhratach ath-chuairteach.

### Gineadh Enums agus Struct Argamaidean seasmhach inntinnach

Tha gach sganadh a' leughadh na failean a chaidh a ghineadh mar-thà an toiseach agus a' co-chòrdadh an àireamhachadh a-rèir ainm slàn an gnìomh; gheibh gnìomhan ùra an ath àireamh seachanta, cumaidh gnìomhan air an toirt air falbh an àireamh aca mar ionad àite cothlamach nach eil a-riamh ga ath-ghnàthachadh, agus gabhadh gnìomh ath-aonachaidh den ainm a' cheanna a' cumail a' cleachdadh an àireamh thùsail aige, a' dèanamh cinnteach de cho-chòrdalachd phrotocail thar bhreacanannan rè sgaoilidhean geal agus ath-thòiseachadh teada:

```rust
// NA DÈAN AOIDH , GIN LE hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Airson argamaidean gnìomhachais (a cèu pharamadairean frèam), thathar a' cur nan riaghailtean a leanas an sàs gu fèin-ghluasadach:

- Argamaidean gnìomhachais neoni: cuir càrn falamh gu dìreach; chan eil struct a' gineadh.
- Aon argamaid ghniomhachais a tha mu thràth struct gnàthaichte: cleachd an struct gnàthaichte sin gu dìreach.
- Paramadairean ionaid aonachar, coitcheann, no enum singilte, agus gnìomhan ioma-pharamadair, a' synthesizeadh struct ionaid fala gu fèin-ghluasadach sa fhaidhle a chaidh a ghineadh airson meata-dhàta icode aithghearan deireannach a ghiùlan, a' dèanamh furasta paramadairean roghnach a chur ris aig an deireadh nas fhaide air adhart gun bhriseadh co-chòrdalachd le cliaint seann:
- Ma ghabhas gnìomh gnothaich ariamhan mar &str no &[u8], bheir an structa ariamhan a ghinear paramaitean beatha gu fèin-ghluais agus ghluaiseas e bho bhuafair an iarrtais le codag gun chopaigeadh; gheibh paramaitean Option leanailach aig an deireadh comharran luach-saoraidh icode gu fèin-ghluais.

### Ruigsineachd Seòrsaichean: Lèirsigh agus Dearbhadh

Tòisichidh an sganair bho sheòrsaichean eadar-aghaidh freumha a chumaidh gach slighe a' cur an cèill agus lèirsichidh e sìos tro ariamhan, luachan tilleadh, nithean StreamTx, agus mearachdan gnothaich gus structaichean gnàthaichte, enuman, agus alias seòrsa a lorg a tha air an iomradh tro mheadhanan agus an oisean obrach:

- Chan eil ach seòrsaichean a tha gu dearbh ruigsinneach bhon eadar-aghaidh a ghinear; chan eil structaichean dàta prìobhaideach a-staigh air an cur an cèill don aghaidh-roimhe.
- Tha structaichean coitcheann air an monomorphachadh gach argamaid sheòrsa eadar-aghaidh; thathar a' rèiteachadh alias seòrsa gu soilleir.
- Tha feartan leum air ìre raon agus luach-saoraidh const co-chòrdte; ma tha luach saoraidh a' toirt a-steach abhartas iom-fhallach nach urrainn a bhith air a luachadh air an taobh staitigeach, thèid mearachd aig ùine sganadh a chur an cèill.
- Airson seòrsaichean slàn-àireamh a dh'fheumas mionaideachd slàn sia-deug-ubit, thathar a' mapadh alias sònaichte gu codec BigInt le --bigint-type gus call mionaideachd bho àireamhan flota dà-dhùblach san bhrausair a sheachnadh.
- Ma tha seòrsa gnàthaichte ruigsinneach nach eil a' toirt a-steach derive Encode no Decode icode, nì an ìre sganadh mearachd ris a' bhealach faile ceart.

### Structar Toradh JS agus Pass-through Dìon-fhaclan

A' leantainn stoidhle coimpiomad staitigeach [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), thathar gineadh co-dhàta aghaidh-roimhe air a chur an gnìomh ann an Rust glan gun eisimeileachd air runtime Node no Bun làitheil:

- Gleidh structaichean agus tuiplean an riochdadh sreath-stàit chompaict aca; aig ùine coimpiodaidh, thathar a' toirt a-mach combinators naidheanta a thathar a' cleachdadh gu cunbhalach don _e.js agus _d.js co-roinnte; thathar a' toirt a-mach seòrsaichean le comharradh-wire co-ionann gu fèin-ghluais airson ath-chleachdadh, a' cheadachadh tree-shaking le an bundler nuair a dh'fheumar.
- Ginear object cunbhalach innleachd-raon ann an co-chòrdadh ri gach structa, a' toirt taic don dà dhì-structaradh sreath agus ruigsinneachd raon stèidhichte air ainm le cunbhalachan innleachd, gun bhuaidh a bharrachd air chur raon.
- Ginear enuman gun phàilltead objectan cunbhalach slàn-àireimh ainmichte; ginear enuman le pàilltead aonaid tuipilean le comharrachadh; thathar a' ceangal enuman mearachdan gnothaich agus structaichean gu fèin-ghluais ri decoder mearachd an gairm co-fhreagarrach.
- Tha gach faile eadar-aghaidh a' toirt a-steach na prìomh eileamaidean gairm bho ./_.js, a' ceangal ID an ghnìomh, an encoder bhothsaidh, an decoder fuaran, agus an decoder mearachd gu fèin-ghluais.
- Tha e cuideachd a' gineadh faidhlichean dearbhaidh .d.ts iomlan gu crìochnach, le bhith a' cleachdadh taidbhean ainmichte TypeScript gus gach ainm raointe, seòrsa cunbhalach in-deàil ràin, agus mìneachaidhean caochladh enum a chumail.
- Tha e a' toirt a-mach beachdan doc bhon tùs Rust agus a' cur troimhe gu feartan, paramadairean, structs, raointean, agus caochlaidhean enum anns na faidhlichean .js agus .d.ts a chaidh a ghineadh.

## Ergaonomiais an t-ath-dhèid

### Suidheachadh rè-ruine

Tha an t-ùine-ruine ath-dhèid ./_.js a' cur a-mach State, StatusError, agus nan hacaichean cuairteachd a leanas:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Suidhich seòladh bunait an API no roinn slighe
setBase('/api')

// Roghainneil: rìghdaich a' chrìoch bhuidhne (àbhaisteach: suas ri 64 nì is 256 KiB gach buidheann).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Clàraich loidsig popup CAPTCHA neo-shioncronach; bidh gach sgaoileadh a' cur an gnìomh gu sgarra gun aonachadh
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Clàraich haca còd-inbheadh farsaing; faodar an luach a thilginn a chleachdadh airson dì-chlàradh.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Gairmean gnìomhachais agus cuibhearsachadh fèin-ghnìomhach

Bidh feartan ath-dhèid a chaidh a ghineadh a' gabhail ri coltas co-ionann ri feartan async àbhaisteach; bheir an t-ùine-ruine slighe-dhùinte ri gach slighe agus a' cur taic ri signal agus cinn a phasgadh tro pharamadair roghainneil aig an deireadh:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Gairmean don aon slighe taobh a-staigh an aon lùib fhiosrachaidh air an aonachadh gu fèin-ghnìomhach ann an aon PUT tro microtasks
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Faodar raointean a ruighinn tro dhì-structar no cunbhaltachan in-deàil struct, gun eileamaidean-lorgan a bharrachd
const [uid, name] = user
console.log(uid, name, user[User.name])

// Tha mearachdan gnìomhachais le seòrsa làidir air an dhì-chòdachadh gu fèin-ghnìomhach an uair sin air an tilgeadh
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Bidh sream air taobh an t-seirbheisear AsyncIterable a thilgeadh, agus bheir e taic do chur às gnìomhail tro AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Riaghailtean cuibhearsachaidh is curaidh dìreach:

- Tha gairmean aon-argamaid air an aon slighe air an cuideachadh, agus thèid microtask a shuidheachadh air a' chiad nì gus an slighe a losgadh ann an cuibhreann; nuair a bhios àireamh nì sa slighe no àireamh bhàit chòdach a' ruighinn na crìoche, thèid an buidheann a chur sa bhad.
- Gairmean atharrachaidh a ghabhas an ceann captcha c, nuimh ro-mhòr a thuit thar tairbse bhiit aon baid, agus gairmean sruthaidh taobh a' seirbheise, a' dol seachad air cuairt baid gu fèin-ghluasadach agus faighneachdan PUT neo-eisimeach a chur a-mach, a' bacadh gun toisgeil gun cur às bho chùis an aghaidh sruthaidh gairmean goirid san aon baid a ghearradh goirid.

## Cùl-stòr Shiosga Dinimigeach

Airson in-èirigh iomadaich TLS agus QUIC, tha contract-luchdaiche siosta agus cùl-stòr aon-chaoran gun chasan air a thoirt seachad:

- Gèilleadh-stòraidh sgaoilte: chan eil hio_cert_trait::CertLoader a' feumachdainn ceangal Send, mar sin faodas an ìre gu h-ìosal bogsa ceanglaichean riathanaiche a chumail gu dìreach; ghabhaidh load SNI roghnach (a' tilleadh CertScope::Default nuair nach eil SNI ann) agus a' cur taic ris na raointean Exact agus Wildcard.
- Ceangal còmhla agus toir a-mach còmhraidh: tha hio_cert::CertStore air a roinn tro Rc gach caor; gheibhear luchdan fuadaich còmhraidh don aon raon a cheangal a-steach do aon fhàgail suas-srutha le smachd ùine; tha e a' cur taic ri poileasaidhean toir a-mach S3-FIFO agus LRU, cùl-stòradh diùraidh airson toraidhean fhalamh agus mearachdan, agus glanadh cùl-achainn cùrsaich.
- Toir a-mach dhaingneachd-dùin: nuair a chithear siost a thàinig seachad, tha ExpiredCert a ghabhas sgrìobhadh-ùr SHA-256 an siost dhuilleig air a phasgadh gu CertLoader::remove, a' bacadh toir a-mach casg air siost ùr a chur a-mach fo ath-nuadhachadh còmhraidh.
- Ais-ghabhail eadar-protacal: tha an aon CertStore a' gineadh agus a' cùl-stòradh stuthan seirbheise TCP agus QUIC tro resolve_tcp agus resolve_quic a rèir na liostaichean ALPN a chaidh a shuidheachadh, agus a' cur an gnìomh eadar-aghaidh SniResolve airson co-thàthadh dìreach ris a' chùil TLS.

## Dàin saor-thailgid is ath-thòiseachadh gun bhuaidh

### Comharran dàin saor is toir a-mach ceanglaichean

Tha an seirbheis a' leantainn comharran bristidh agus stad tro hio_signal::ShutdownFlag (Server::with_shutdown_flag no an fasaid Server::with_ctrl_c):

- Nuair a gheibhear a' chomharra, stad a ghabhail ceanglaichean ùra gu saor-thaillid, thog suas agus dùmhan ceanglaichean fuasgaidh fad-beatha; aig an aon àm, cuir frèamagan GOAWAY gu ceanglaichean HTTP/2 agus HTTP/3 gnìomhach gus teagmhadairean a chur an cèill air gluasad.
- Fan ris na faighneachdan ann an crith agus na sruthan gnìomhach a chur gu crìch gu nàdarra taobh a-staigh uinneag drain_timeout, an uair sin toir air ais gu saor-thaillid na ceanglaichean a dh'fhalbhas agus stad a' phròiseis nuair a thuiteas.

### Ath-thòiseachadh teth Linux is Co-thàthadh le systemd

Aimhrioch a' bheachd-ghnìomhach aon-chaoran neo-eisimeach Linux, bidh hio_restart agus hio_quic_dcid ag obair còmhla gus ath-thòiseachadh teth gun chall-phacaid a choileadh:

- Sgaoileadh trafaig aig ìre a' chàib agus caitreamh TCP: tha gach cridhe-obrach a' èisteachd air a' phort tro SO_REUSEPORT; air Linux, bidh KernelRouter a' cruthachadh mapa co-roinnte agus a' ceangal BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Nuair a bhios an earrann ùr deiseil, thèid gine active_gen a thionndadh gus ceanglaichean ùra a stiùradh chun an phròiseis ùr, fhad 's a tha net.ipv4.tcp_migrate_req a' caitreamh ceanglaichean-làimhse nach fhuaigh le accept fhathast.
- Stiùradh QUIC stèidhichte air DCID: bidh an t-seirbheiche QUIC a' codachadh an dreach-maigis, an àireamh-gine, agus ID a' chridhe-obrach san aithneachair ceangail-mhùchaidh DcidRoute. Rè an uinneag-còdach, bidh prògram eBPF a' stiùradh pacaid-làimhse cinn-fhada gu an gine ùr agus pacaid-dàta cinn-giorra a' giùlan a' ghine shean air ais chun a' chridhe co-fhreagairich den phròiseas sean, a tha ag obair ann an co-bhonn le bhith a' toirt a-mach HTTP/3 GOAWAY gus caitreamh nan cleachdaichean a stiùradh.
- Sruth co-thaobhachaidh systemd: bidh an t-aonad-seirbheis a' cleachdadh an t-modh Type=notify; bidh SdNotify a' deasbad na stadan Ready, Reloading, agus Stopping ris systemd, agus a' lìbhrigeadh an taghadair-faidhne mapa BPF tro shocaid-Unix ro làimh a' sealltainn don earrann shean gu bheil i a' falamhachadh.
- Fallback air innealan-leasachaidh agus comharran-crìochail: air macOS no ann an comharran gun phrìomhachdan CAP_BPF / CAP_NET_ADMIN, bidh an siostam a' leaghadh gu foillseachadh fo dhèidhinn air an taghadair-faidhne èisteachd tro shocaid-Unix SCM_RIGHTS (handoff_listener) agus a' cur an grèim air falamhachadh nan ceanglaichean ann an co-bhonn ri GOAWAY.

## A' Togail an Obair-làir seo

Tha na cratean an urra ris an runtime tro dhìreachadh `path` ri taobh `version` a' chlàraich, mar sin feumaidh leabhar-lùibh de [hio](https://atomgit.com/net3/hio) a bhith suidhte ri taobh an stòr-lìbhris seo. Thèid an t-àite a sguabadh le `cargo publish` agus glèidhidh e an riatanas version, mar sin chan eil an cruth sa mhòr-thuair a' atharrachadh an fhoillseachaidh.
