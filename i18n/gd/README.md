# hio_api

Freumh HTTP aonaichte (HTTP/1.1, HTTP/2, HTTP/3) stèidhichte air ruith-ama asonach thread-àiteach hio is codachd dà-phàirteach colbaich [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), le stòr-cùmra teisteanais dinimigeach is pròiseas bath sruthach.

Iarraidhean RPC aon-ghnè le PUT, codadh icode airson cur-a-steach, às-dhèaltachd is mearachdan gnìomhachaidh; tha aon iarraidh a' cur taic ri iol-adhair gairmean co-roinn is stèidhe sruthach air taobh na seirbheis, agus tha e a' cruthachadh enumaraidhean àrdachaidh is modullan gairm brabhsair fèin-ghnàthaichte tro sgrùdadh cumhanta gun mheadhron.

## Amas an dealbhaidh

- Seirbheiseach iol-phrotocail aonaichte: a' toirt seachad HTTP/1.1 gu dearbhach, a' curnachadh TLS, HTTP/2 is QUIC gu lèir dhandach is HTTP/3 air dòigh tro fheartan, a' nochdadh abstractachd rùin is freagairt sruthach co-ionann don taobh a-muigh.
- Àirdeag fada thread-àiteach: a' leanail ìomhaigh lùib-tùis eadar-dhealaichte gach niùclis hio, chan eil ceangal eadar-niùclis, obrachadh atomach no bogsa sgiobadh dinimigeach air a chur a-steach air na slighean te, tha an seòrsa eadar-epharaich air a aon-ghnèach aig ìre compaidearaidh.
- Pròiseas bath buidhneach is iol-sruth: a' cur taic ri eadar-epharaich eadar-dhealaichte a chur ri slighean rùin, a' pacadh gairmean co-roinn don aon rùin gu aon PUT, a' cur an gnìomh gu co-roinn air an seirbheiseach is a' sgrìobhadh air ais ann an òrdugh crìoch a' chomplead tro sheòrsachd sruthach soilleir, agus a' cur taic ri stèidhe sruthach leantainneach airson gairmean singilte.
- Bann-ceàrnaig cead-sgrìobhaidh: tha an cruthadaiche còd a' sgrùdadh aig ìre compaidearaidh a bheil fo-sgrìobhadh an eadar-aghaidh a' toirt a-steach SetCookie no SetHeader agus a' cruthachadh RpcHandler::writes_head, bidh an seirbheiseach a' toirt air falbh a' chur a-mach nan ceàrnaig freagairt gus an crìochnaich gach gairm cead-sgrìobhaidh, an uair sin a' cur an cothlamhaidh is a' cur a-mach na ceàrnaig agus a' toirt air ais an t-sruthadh a-mach.
- Stòr-cùmra teisteanais dinimigeach niùclas singilte gun cheangal: a' luchdadh gu dearbhach a rèir SNI agus a' cur an cothlamhaidh iarraidhean co-roinn, a' cur taic ri co-roinn wilgocaid is gluais-aisg giorrachaidh, bidh an aon stòr-cùmar a' cur a-mach cunntas TCP is QUIC seirbheiseach a rèir ALPN.
- Cruthachadh còd gun mheadhron stèidhichte air cumhantas: a' cleachdadh parsadh cànan Rust gus sgrùdadh a dhèanamh air fo-thagan cumhanta is gnìomhan asonach fosgla, a' cumail enumaraidhean ghnìomh air aithneachadh a cha b' eil a-riamh air an ath-chleachdadh is searbhadairean àrdachaidh, agus a' cruthachadh modullan JS a chaidh a theasachadh is dearbhaidhean seòrsa iomlan a rèir [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Co-thlamh fèin-ghnàthach gun bhriseadh is ath-aidion captcha: bidh an ruith-ama brabhsair a' co-thlamh microtask gu fèin-ghnàthach a rèir rùin, bidh gairmean sruthach seirbheiseach air an cur a-mach ann an dòigh neo-eisimeileach le taic airson cur dheth; nuair a bhios staid captcha air a thragadh, chan eil pop-up air a chur a-mach còmhla, bidh gach gairm air ath-chur gu h-neo-eisimeileach le dearbhadh air a thairgse tro cheàrnaig iarraidh.
- Ath-thòiseachadh gun bhriseadh is sgaoileadh gràdhaich: a' toirt a-steach ShutdownFlag comharra sgaoilidh, a' toirt seachad slighe ath-thòiseachaidh the gun caol phacaidh airson Linux le systemd, a' còmhdach gluasad TCP is riaghladh niùclas QUIC stèidhichte air codachd DCID.

## Roinn nan modullan

Chan eil am fo-thag airson api ach an seata RPC uachdair:

- core (hio_api_core): Crìoch-bhàrr pròiseas bath sruthach stèidhichte air icode, a' mìneachadh seòrsachd freagairt soilleir, còd staid State, cunntas iarraidh Ctx is leughadh feartan, stòr-cùmra toirt-a-mach anns an aon bhat, bann-ceàrnaig cead-sgrìobhaidh RpcHandler::writes_head is StreamTx.
- cookie (hio_api_cookie): Eadar-epharaich Cookie dèide is toirt-a-mach DeviceId, aon Cookie i a' giùlan aithneachadair fad stèidhichte is là dhèid.
- captcha (hio_api_captcha): Toirt-a-mach dearbhadh ath-aidion captcha, a' dhì-chodachd base64url gun lìonadh anns a' cheàrnaig c.
- gen (hio_api_gen / hio-api-gen): Inneal loidhne-chomanta sgrùdadh cànan Rust is cruthachadh còd, a' parsadh argamaidean stèidhichte air clap_args, a' toirt seachad enumaraidh Func seasmhach àrdachaidh, searbhadaireach seirbheiseach, modull codachd brabhsair is dearbhaidhean seòrsa.
- js: Ruith-ama taobh brabhsair _.js, a' toirt seachad cuan co-thlamh fèin-ghnàthach microtask, parsadh seòrsachd sruthach, ath-aidion captcha neo-eisimeileach is clàran staid.

## Èaraganaig cùil

### Mìneachadh eadar-aghaidh gun mheadhron stèidhichte air cumhantas

Le bheachd air cumhantas fo-thag [hpc](https://github.com/i18n-site/hpc), bidh sgrùdadh air fo-mhodullan fosgla fon phrìomh-thag a' freagairt air buidhnean rùin, bidh gnìomhan asonach fosgla taobh a-staigh nam fo-mhodullan air an nochdadh gu dìreach mar eadar-aghaidh, gun mheadhron prosaid air na gnìomhan gnìomhachaidh.

Mar eisimpleir, tha an stiùirich fo-thag mar a leanas:

- pub mod pub_api ann an api/mod.rs air a nochdadh mar mhodull rùin gen::pub_api
- pub async fn signin ann an api/auth.rs air a nochdadh mar eadar-aghaidh fo an bhuidheinn sin

Tha paramaidean air an sgaradh gu fèin-ghnàthach a rèir seòrsa aig ìre parsaidh cànain:

- Prìomh-bheagan is dealanachan an fhreumh, 'sann &Ctx, SetCookie, SetHeader is StreamTx, chan eil iad a' dol a-steach don liosta paramaidean brabhsair.
- Tha toirt-a-mach air an iar-ghnàthachadh tro Ext gu dearbhach, m.e. Ext(user): Ext<AuthUser>; sgrìobh seòrsaichean gnìomhachaidh an slighe iomlan, m.e. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, air an toirt a-mach gu fèin-ghnàthach le cunntas seirbheiseach.
- Tha gach paramaide eile air a chur an cothrom a rèir òrdugh aigreachadh mar pharamaid gairm brabhsair, air a ghluasad gu lèir tro chodachd icode.

Eisimpleir sgrìobhaidh gnìomh gnìomhachaidh:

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

// Gairm aon-pharamaid: sguire an dàrna paramaide seòrsa nuair nach eil feum air seòrsa mearachh fhèin
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Toirt-a-mach fhèin is mearachh gnìomhachaidh le seòrsa làidir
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

// Eadar-aghaidh sgrìobhadh ceàrnaig: nuair a bhios a' bho-sgrìobhadh a' toirt a-steach SetCookie no SetHeader, comharrach gu dearbhach ann an writes_head a' chòd air a chuthachadh
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // A' tilleadh staid captcha le iuchair roghainneil challenge
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Mearachh gnìomhachaidh air a thionndadh gu mearachh seòrsa làidir tro ?
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Stèidhe sruthach seirbheiseach: a' cur a-mach eileamaidean gu leantainneach tro StreamTx
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Nuair a bhios an neach-cleachdaidh a' briseadh, bidh send a' tilleadh mearachh, stad sa bhad is leig an t-obair suas-sruth air falbh
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Toirt-a-mach is stòr-cùmra aon bhat

Bidh aon bhat de ghairmean co-roinn a' roinn cunntas iarraidh Ctx, às deidh toirt-a-mach fhèin a' cur an gnìomh Extract, bidh e air a stòradh a rèir TypeId ann an cunntas thread-àiteach taobh a-staigh an aon bhath, gus earrannan ath-riochdachaidh air staid logaidh no bàsag-dàta a sheachnadh eadar gairmean fo-cho-roinn.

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
      // Stad an gairm fo-roinneil sa bhad le staid fhreumh
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Bann-ceàrnaig cead-sgrìobhaidh is cur an gnìomh co-roinn

Feumaidh ceàrnaig freagairt HTTP a bhith air an cur a-mach mus tòisich an toiseach pearas bodhaig a' fhreagairt, mura bheil, chan urrainn don seirbheiseach Set-Cookie a chur a-mach tuilleadh.

Bidh an cruthadaiche còd a' cruthachadh RpcHandler::writes_head(&self, func_id: u32) -> bool stèidhichte air a bho-sgrìobhadh gnìomh gnìomhachaidh, bidh an seirbheiseach a' sgaoileadh modh a-mach a rèir a bheil gairm cead-sgrìobhaidh anns a' bhat:

- Ann an bhat àbhaisteach gun eadar-aghaidh cead-sgrìobhaidh, bidh an t-eadar-epharaich a-muigh a' sgrìobhadh nan ceàrnaig an uair sin a' cur a-mach ceàrnaig freagairt HTTP sa bhad, bidh gairmean fo-roinneil a' cur an gnìomh gu co-roinn is a' sgrìobhadh air ais pearaisean ann an òrdugh crìoch a' chomplead.
- Nuair a tha eadar-aghaidhean ceann-sgrìobhaidh ann am pasgan, thèid na gairmean fo-cheann uile a thòiseachadh a-rithist gu co-shìnte, ach cha tèid ceann fhreagairt HTTP a chur a-mach gus an cuir na h-eadar-aghaidhean ceann-sgrìobhaidh uile crìoch orra; stòr na frèamaichean gairme àbhaisteach a chrìochnaicheas nas tràithe ann am bufer cuimhne, agus nuair a chrìochnaicheas an t-eadar-aghaidh ceann-sgrìobhaidh mu dheireadh no a thèid a dhùnadh tràth, thèid na ceann-freagairt aonachadh agus a chur a-mach sa bhad, an uair sin falamhaidh am bufer agus thèid tilleadh gu toradh srutha dìreach.

### Ruitheam, meadhan-bhathar agus tòiseachadh

Tha an ruitheam air a thogail le slabhraidh chinealach, a' toirt taic do ruitheam HTTP àbhaisteach agus ruitheam pròiseasaidh-bhuidhne a bhith a' co-existeachadh; thèid an ruitheam agus an meadhan-bhathar uile a chur ri chèile ann an staid aon-riaraichte aig ùine compaileachaidh, gun chosgais sgaoilidh dhinimigeach. Thèid na sreathan a chòmhdach bhon taobh a-staigh a-mach a rèir an òrduigh chlàraidh; bidh an t-sreath a chaidh a chlàradh mu dheireadh air an taobh a-muigh agus gheibh i an t-iarrtas an toiseach.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Buidheann fosgailte: meadhan-bhathar comharra inneil Cookie a chur suas
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Buidheann dearbhaidh: faodar meadhan-bhathar fa leth a chur suas a rèir feumalachd mus tèid a chur ris a' phrìomh ruitheam
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Ruitheam HTTP àbhaisteach
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Meadhan-bhathar coitcheann a-muigh
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Feumar creideasan a ghnìomhachadh gu soilleir airson Cookie inneil tro-sgìre
        .with_credential(true)
        // Feumar ceann ath-dhèanaimh còd-creideis a leigeil troimh gu soilleir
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

Tha hio_srv::Server aig an ìre ìosal a' solarachadh phuingean-tòiseachaidh soilleir airson dràibhidh: Server::on(core, addr) agus Server::with_listener(listener); nuair a thèid feart h3 a ghnìomhachadh, faodar with_alt_svc agus serve_h3(app, h3_cfg) a chleachdadh gus HTTP/1.1, HTTP/2 agus HTTP/3 a sheirbheiseachadh aig an aon phort aig an aon àm, a' roinn an aon ruitheam, meadhan-bhathar agus comharra stad.

### Meadhan-bhathar agus innealan iarrtais

Thoir sùil air [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) agus [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) airson meadhan-bhathar agus tarraingearan ionadail-snaithleach a thoirt a-mach. Tha `hio_api_cookie` a' solarachadh Cookie inneil, `hio_srv_mw` a' solarachadh meadhan-bhathar HTTP coitcheann, agus `hio_api_captcha` a' solarachadh creideasan còd-creideis:

- CookieI: chan eil ach aon i Cookie air a chleachdadh, agus is e an luach comharra inneil de dheich sia-bhuidheannan còmhla ri ceithir caractaran de dh'fhaid shuidhichte airson ceann-latha foillseachaidh; ma tha e a dhìth no mì-laghail, thèid baithealan air thuaiream a ghineadh agus an còdachadh mar base64url, le comharran HttpOnly, Secure, Path=/, Partitioned, agus ùine-beatha air a suidheachadh aig uachdar 400 latha.
- Ùrachadh fèin-obrachail: ma tha an ceann-latha foillseachaidh nas fhaide na an ìre ùrachaidh àbhaisteach de thimcheall air dà sheachdain, no ma tha e san àm ri teachd, thèid an aon i ath-sgaoileadh agus an ceann-latha foillseachaidh ùrachadh; cha sgrìobh iarrtasan taobh a-staigh na h-ìre ceann-fhreagairt. Gabhaidh procsaidh oirleach an 22 caractar toiseach mar iuchair ruitheam seasmhach.
- Pòlas an ainm-sgìre: mar àbhaist, cleachdar CookieDomain::AUTO_TLD gus an leubail phrìomh-shgìre aig deireadh Host an iarrtais a tharraing a-mach (faodar an àireamh de leubail atharrachadh le with_tld_level); tha CookieDomain::fixed airson ainm-sgìre stèidhichte agus CookieDomain::HOST_ONLY airson dìreach an Host làithreach cuideachd.
- RealIp: mar àbhaist, chan eil earbsa ann an ceannan iarrtais procsaidh; às dèidh .trusted() a ghairm, thèid seòladh fìor an neach-cleachdaidh a pharsadh a rèir an òrduigh buileachais CF-Connecting-IP, X-Real-IP agus X-Forwarded-For; mura tèid co-fhreagairt a lorg no mura tèid earbsa a ghnìomhachadh, thèid tilleadh gu seòladh an neach-conaltraidh cho-cheangailte.
- CaptchaToken: leugh creideas còd-creideis base64url bho cheann iarrtais ath-dhèanaimh c agus cuir a-steach e don cho-theacsa airson dearbhadh le eadar-aghaidh.
- Cors: tha e a' toirt taic do CorsOrigin::Any, CorsOrigin::Echo agus CorsOrigin::Fixed, agus bidh e a' cur bacadh gu fèin-obrachail air iarrtasan ro-sgrùdaidh OPTIONS agus a' tilleadh 204; mar àbhaist, chan eilear a' ceadachadh ach content-type, agus thèid ceann còd-creideis a chur ris le allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: dearbhaich uachdar meud baithealan bodhaig an iarrtais aig ìre meadhan-bhathar; ma thèid a dhol seachad air, tilleadh 413 Payload Too Large.
- TraceLog: nuair a thèil amas logachaidh Info co-fhreagarrach a ghnìomhachadh, clàraich modh, slighe, còd-staid, seòladh an neach-conaltraidh agus ùine-ruith nan mìcheud-mionaidean airson gach iarrtas.

## Pròtacan loidhne agus còdan-staid

### Frèamadh iarrtais agus freagairt

Tha modh an iarrtais stèidhichte air PUT, agus is e CallLi aon-fhillte còdaichte le icode a tha sa bhodhaig iarrtais:

- id_li: liosta de àireamhan-sreath gairm; chan eil àireamhan-sreath dùbailte taobh a-staigh an aon phasgain
- func_li: liosta de àireamhan eun-seòrsa gnìomhan
- arg_li: liosta de bhaithealan còdaichte le icode airson nam prìomh chomharran-iarrtais co-fhreagarrach

Thèil HTTP 200 a thilleadh san fhreagairt, agus taobh a-staigh sruth DATA de HTTP/1.1 Transfer-Encoding: chunked no HTTP/2 agus HTTP/3, thèil frèamadh le fada soilleir a chleachdadh; tha am pasadh neo-eisimeileach bho oirean pacaideadh an t-sreath-tionndaidh:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Taobh a-staigh an aon phasgain, thèil call_id eadar-dhealaichte a sgrìobhadh air ais a rèir an òrduigh chrìochnachaidh fhìor; airson eadar-aghaidh srutha an t-solaraiche, thèil grunn fhrèamaichean StreamItem a chur a-mach gu leantainneach airson an aon call_id, agus an uair sin thèil StreamEnd no frèama mhearachd a chur a-mach. Nuair a tha call_id co-ionann ri 0, tha e a' ciallachadh mhearachd ìre-pasgain leithid fàilligeadh de-chòdachaidh airson a' phasgain gu lèir, no gun deach crìoch àireimh no meud a shàrachadh.

### Mìneachadh còdan-staid

Tha u8 air a chleachdadh aig an ìre ìosal airson staid gairm aon-fhillte, agus tha am frèam a' glèidheadh nam brìgh seo:

- Ok: chaidh gairm aon-ghnìomhach a dhèanamh gu soirbheachail; is e am pasgan baithealan icode an luach tilleadh
- StreamItem: thèil aon earrann dàta a chur a-mach tro shruth; is e am pasgan baithealan icode an seòrsa earrainn
- StreamEnd: chaidh an sruth a chur a-mach gu ceart; tha am pasgan falamh
- Err: chaidh mearachd a thilleadh bho ìre a' ghnìomhais; is e am pasgan baithealan icode seòrsa mearachd an eadar-aghaidh
- Captcha: tha feum air dearbhadh daonna-mac-meanmnach; is e am pasgan dàta dùbhlan còd-creideis roghnach
- NeedSignin: chan eil an neach-cleachdaidh air logadh a-steach no tha an staid logaidh-a-steach air falbh
- NoPermission: chan eil cead gu leòr ann
- RateLimit: chaidh cuingealachadh reata a ghnìomhachadh
- MissFunc: chan eil an àireamh ghnìomh ann no chaidh a thoirt far-loidhne
- ArgsInvalid: chaidh fàilligeadh air bodhaig an iarrtais, na prìomh chomharran-iarrtais no ceann còd-creideis a pharsadh
- BatchLimit: chaidh àireamh gairmean no meud pasgain a shàrachadh
- Internal: mearachd taobh a-staigh nach robh an t-solaraiche an dùil
- MiddlewareErr: chaidh meadhan-bhathar a dhìùltadh no chaidh e a chur gu bàs

### Mèanachd ath-dhèanaimh còd-creideis

Nuair a thèil Captcha a ghairm aig an aon àm le grunn gairmean fo-cheann cho-shìnte, cha chuir an taobh-clì pògaidhean còd-creideis còmhla; an àite sin, thèil gnìomh còd-creideis asynchroneach a chlàraich an neach-cleachdaidh a ghairm fa leth airson gach call_id. Às dèidh creideas fhaighinn, thèil iarrtas PUT aon-fhillte ath-sgaoileadh, agus thèil an creideas base64url a ghiùlan tron cheann iarrtais HTTP c dìreach chun an t-solaraiche.

## Gineadh còd agus mean-fhàs mean air mhean

### Sganadh agus paramadairean òrduigh

Tha an t-inneal òrduigh stèidhichte air clap_args airson paramadairean a pharsadh, agus a' sganadh nam modalan agus nan gnìomhan fosgailte ann an raon-còd sònraichte:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Paramadairean suidheachaidh: slighe raon-còd API Rust (a' gabhail a-steach mod.rs no lib.rs)
- --rs: an raon-taibhse airson an t-eun-seòrsa Rust, ceanglaichean ruitheam agus an sgaoileadair a thèil a ghineadh
- --js: An t-àile far a sgrìobhar an còdadh, an de-chòdadh, na gnìomhan eadar-aghaidh is na mìneachaidhean seòrsa a chaidh a ghineadh don aghaidh-clàraichte
- --runtime: Slighe a' toirt a-steach runtime an aghaidh-clàraichte san còd a chaidh a ghineadh; an àbhaist ./_.js
- --icode-pkg: Ainm a' phacaid runtime bunaiteach icode a thèid a thoirt a-steach san còd a chaidh a ghineadh; an àbhaist @i18n.site/icode
- --bigint-type: maapaidh an ainm-seòrach sònraichte gu còdadh is decòdadh BigInt (u64n no i64n), le taic airson sgaradh le comas no aithris

### Àireamh seasmhach àireamhach is ginneadh structaran paramadair ionnaird

Air gach sganadh, leughaidh e an toiseach na faidhlichean ginnte mu thràth, a' cur an àireamh tùsail an coibhneas ris an ainm-làn a' ghnìomh; gheibh gnìomhan ùra àireamh a' leantainn air adhart, thèid gnìomhan air an toirt air falbh a chumail nan àiteachan àireamh mar dhealbh gun ath-ghleusd, ma thilleas gnìomh le ainm co-ionann anns na cùisean, cumaidh e a' cleachdadh an àireamh tùsail, a' dèanamh cinnteach gu bheil com-pàirteachd phròtacail eadar dreachan air adhart is air ais aig ùine foillseachadh liath is ath-thòiseachadh teat:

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

Airson paramadairean ionnaird gnìomhan gnothaich (gun a bhith a' gabhail a-steach paramadairean an fhrèim), thèid an dealbhachadh gu fèin-ghluasadach a rè na riaghailtean a leanas:

- Nuair nach eil paramadairean gnothaich ann, cuiridh e pàig falamh dìreach, gun structar a bharrachd a gineadh.
- Ma tha aon pharamadair gnothaich a-mhàin na structar sònraichte mu thràth, ath-ghleusd an structar sin dìreach.
- Airson paramadair ionnaird sgalar, coitich no enum aon-pharamadair, agus gnìomhan le iomadh pharamadair, thèid structar ionnaird falaichte a chruthachadh gu fèin-ghluasadach anns an fhaidhle ginnteach, gus nota deireannach meata-dhàta icode a ghiùlan, a' dèanamh furasta paramadairean roghainneil a chur aig an deireadh anns na cùisean gun còrdalachd iomraichean ùra a bhriseadh.
- Ma gheibh gnìomh gnothaich paramadairean le &str no &[u8], cumaidh an structar ionnaird ginnte paramadair fad-beatha gu fèin-ghluasadach agus bhuailidh e decòdadh gun chòip bho bhùfar tagraidh; thèid comharra luach làithreach icode a chur ris paramadairean Option leantainneach aig an deireadh gu fèin-ghluasadach.

### Lorg ruigsinneachd seòrach is dearbhadh

Bho bhun-seòraich an eagarraich a tha aig gach slighe, lorgaidh an sganair structaran, enums is ainmean-seòrach sònraichte air an toirt iomradh eadar mhòduilean is raon-obrach a' leantainn paramadairean ionnaird, luachan tilleadh, earrainn StreamTx is mearachdan gnothaich a-nuas:

- Ginidh seòraichean a tha gu fìor ruigsinneach don eagarraich a-mhàin; chan eil structaran dàta prìobhaideach a-staigh air an nochdadh don aghaidh-ghnìomhaiche.
- Leathnaich structaran coitcheann gu monomorphism a rèir paramadairean fìor an eagarraich; thèid ainmean-seòrach 'type' a shìolbh gu fèin-ghluasadach.
- Syncrichear feartan skip is default seasmhach air raointean; ma tha an luach làithreach a' toirt a-steach abairt chàirdeach nach urrainn a luachadh air an taobh staitigeach, mheasg an sganair aig ùine an sganaidh.
- Airson seòraichean slàn-àireimh a dh'fheumas mionaideachd lèirshìneach 64-bit, tha taic ann le --bigint-type gus ainm-seòrach sònraichte a mhapadh gu còdadh is decòdadh BigInt, a seachnadh call mionaideachd flos-adàithe dà-mhionaideach anns an bhrausair.
- Ma tha seòrach sònraichte ruigsinneach a' dol a dhìth aithris icode Encode no Decode, lorgaidh an ìre sganaidh slighe an fhaidhlich gu dìreach is mheasg i.

### Structar toradh JS is glacadh còmaidh troimhe

A' toirt iomradh air stoidhle coimpiledh staitigeach [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), gineadh còd aghaidh-ghnìomhaiche le Rust fìor-ghlan, gun eisimeileachd air teist-làithreach Node no Bun:

- Cùm structaran is tupailean a' cleachdadh eadar-obrachadh sreath sàmhchair; aig ùine coimpiledh, thèid co-chomharran tùsail air an cleachdadh a-rithist a thogail gu _e.js is _d.js co-roinnte, ath-às-mhalairt seòraichean foirmleadh a' linne chidhe gu fèin-ghluasadach, le buanaireachd a' cur às do dhreumhaichean mar a dh'fheumar.
- Ginidh seòrsa cunbhalach raon-inneis airson structaran gu co-thaobh, a' toirt taic do dh'earr-dhìomhachadh sreath is ro-inneachadh raointean ainmichte tro chunbhalaichean inneis gun chosgais a bharrachd pacaidh-oinnid.
- Ginidh àireamhan gun phàig cunbhalaichean slàn-àireimh ainmichte, ginidh àireamhan le pàig aonadh tupailean aithnichte, ceangail àireamhan mearachdan gnothaich is structaran gu fèin-ghluasadach ri decòdair mearachd an gairid co-fhreagairt.
- Bho gach faidhle eagarraich, thèid prìomh-ghnìomhan bunaiteach a thoineachadh bho ./_.js, ceangail àireamh gnìomh, co-còdair ionnaird, decòdair tuiteam is decòdair mearachd gu fèin-ghluasadach.
- Ginidh faidhle dearbhaidh .d.ts slàn gu co-thaobh, a' cleachdadh tupailean ainmichte TypeScript gus gach ainm raointe, seòrach cunbhalach inneis raointe is mìneachadh seòraich àireamhan a chumail.
- Thoir a-mach còmaidh docaimeintean bho chòd tùs Rust, agus an cuir gu fèin-ghluasadach troimhe chun ghnìomh, paramadair, structar, raon is seòrach àireamh san .js is .d.ts a ghearas.

## Erganamaig aghaidh-ghnìomhaiche

### Suidheachadh teist-làithreach

Às ./_.js aig ùine ruith aghaidh-ghnìomhaiche, thèid State, StatusError is nan gabhail suidhichidh àrainneachd a leanas a mhalachd:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Suidhich seòladh bunaiteach eagarraich no ro-làrach slighe
setBase('/api')

// Roghnach: atharraich uachdard baidh (le taobh aon bhaidh gu 64 slat, 256 KiB aig an àirde)
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Clàraich loidsig uinneag dhìon fhoirmeil asincheanach, gach trìghear na gairde singilte, gun aonachadh eatarra
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Clàraich gabhail còd stoidhneachaidh iomlan, faodar luach tilleadh a chleachdadh airson cur-a-ghluasad a chur dheth
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Gairmean gnothaich is aonachadh baidh fèin-ghluasadach

A tha co-ionann ri gnìomh asincheanach àbhaisteach a tha ginnte, a' cumail sreath gairmean a dh'fhaodas a chur aig ùine ruith a rèir slighe, a' gabhail ri signal is headers tro pharamadair roghainneach mu dheireadh:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Taobh a-staigh aon chothrom tachartais, thèid gairmean gu an aon shligh a aonachadh gu fèin-ghluasadach aon PUT le micro-task
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Faodaidh tu raointean a ruigsinn le dhiomhachadh no cunbhalaichean inneis structar, gun oidhirp a bharrachd
const [uid, name] = user
console.log(uid, name, user[User.name])

// Thèid mearachdan gnothaich tighichte a dhìonadh gu fèin-ghluasadach an uair sin a bhailteachadh
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Mearachd facal-faire')
  }
}

// Thilleas putadh strea-meadain oisean-lìn AsyncIterable, a' gabhail ri AbortSignal airson cur-dheth gnìomhach
const ac = new AbortController()
for await (const chunk of complete('Halò', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Riaghailtean aonachadh baidh is cur dìreach:

- Thèid gairmean singilte gu an aon shligh a chur san t-sreath agus thèid micro-task a shiòladh nuair a thèid a' chiad earrachd a chur ris gus a h-uile càil a dhìon aig aon àm; ma ruigeas an àireamh earrachdan no an àireamh bhyta chòdaichte an uachdard, cuiridh e rompa a dh'fhaighneachd sa bhad.
- Gairmean atharrachaidh le còmhla tagraidh dhìon-fhoirmeil c, pàig mòra thar uachdard bhyta aon bhaidh, is gairmean strea-meadain oisean-lìn, thèid an aonachadh baidh a sheachnadh gu fèin-ghluasadach, gairmean PUT neo-eisimeileach a thòiseachadh, gus seachnadh gu bheil gairmean goirid ann an aon bhaidh air a bhriseadh nuair a chuireas an aghaidh-ghnìomhaiche an tagradh strea dheth.

## Cnàmh teist-eileamaid dinamach

Airson sgèilean ioma-dhaoimhneach TLS is QUIC, tabhaich còrdadh lùd teist-eileamaid is cnàmh gun chlas air aon chruth:

- Sgiathachadh stòrachaidh: chan eil hio_cert_trait::CertLoader a' feàrrainn cùmhnant Send, faodaidh an taobh as ìosal cumail pool ceangal eadar-theòthach gu dìreach; ghabh load SNI roghnach (faodaidh CertScope::Default tilleadh gun SNI), agus taic le raon Exact is Wildcard.
- Aonachadh co-thàmhach is toirt a-mach: roinn hio_cert::CertStore mar Rc aon chruth, aonraich lùd fuanach co-thàmhach dhaomhnaidh chionn an aon airson aon thill gu tùs le smachd fada-mharaich; taic le poileasaidhean toirt a-mach S3-FIFO is LRU, cnàmh àicheil toradh falamh is mearachd, is glanadh ùine-chuimseach cùlaud.
- Dìon toirt air falbh ceàrr: nuair a lorgar teist-eileamaid a dh'fhalbh, cuir ExpiredCert a tha a' toirt a-steach geàrd SHA-256 teist-eileamaid duile gu CertLoader::remove, gus seachnadh toirt air falbh teist-eileamaid ùra gu ceàrr ann an sgèilean ath-chlàraidh co-thàmhach.
- Ath-ghleusd eadar-phròtacail: le an aon CertStore, ginidh is cnàmh suidheachadh oisean-lìn TCP is QUIC tro resolve_tcp is resolve_quic a rèir liosta ALPN shuidhichte, agus dèan cinnteachd SniResolve airson ceangal dìreach ri làmh-lìn TLS.

## Dùnadh gràdhach is ath-thòiseachadh gun bhriseadh

### Comhar sgrìobhadh is fualachadh ceangal

Bidh am frithealaiche a' cluinntinn airson comharran brisidh is dùnaidh tro hio_signal::ShutdownFlag (Server::with_shutdown_flag no facas Server::with_ctrl_c):

- Cho luath 's a gheibhear an comharra, cuir stad air ghabhail ceanglaichean ùra a-steach, dùisg na ceanglaichean fada sgaoilte agus dhùin iad; aig an aon àm, cuir fhrèaman GOAWAY gu ceanglaichean HTTP/2 is HTTP/3 gnìomhach gus an abradh iad do luchd-cleachdaidh gu gluais iad.
- Fuirich gus an tèid iarrtasan ann an siubhal agus sruthan gnìomhach a chrìochnachadh gu nàdarra taobh a-staigh na h-uinneig drain_timeout; às dèidh don ùine a ruighinn, thoir air ais na ceanglaichean a tha air fhàgail gu òrdugh agus falbh às a' phròiseas.

### Ath-thòiseachadh teth Linux ann an co-òrdanachadh le systemd

Airson ailtireachd lùb thachartasan neo-eisimeileach gach cridhe air Linux, bidh hio_restart agus hio_quic_dcid ag obair còmhla gus ath-thòiseachadh teth gun chall pacaid sam bith a choileanadh:

- Sgaradh sa chridhe is gluasad TCP: bidh gach cridhe-obrach a' cluinntinn air a' phort tro SO_REUSEPORT; air Linux, cruthaich KernelRouter clàr-mapaichte co-roinnte agus ceangail BpfProg (BPF_PROG_TYPE_SK_REUSEPORT); às dèidh don t-suidheachadh ùr a bhith deiseil, atharraich an ìre active_gen gus am bi ceanglaichean ùra a' dol don phròiseas ùr, agus còmhla ri net.ipv4.tcp_migrate_req, gluais na ceanglaichean làimhseachaidh nach deach accept a ghabhail a-mach fhathast.
- Ruidheadh QUIC stèidhichte air DCID: bidh frithealaiche QUIC a' còdachadh an t-suidheachaidh mhagical, an àireamh ìre agus àireamh a' chridhe-obrach a-steach do chomharra an ceangail targaid DcidRoute; rè na h-uinneig ùrachaidh, cuiridh prògram eBPF na pacaidhean làimhseachaidh le ceann fada chun na h-ìre ùire, agus cuiridh e na pacaidhean dàta le ceann goirid a tha a' giùlan an t-seann ìre air ais chun a' chridhe iomchaidh san t-seann phròiseas; cuidichidh an seann phròiseas le bhith a' cur a-mach HTTP/3 GOAWAY gus na luchd-cleachdaidh a stiùradh gu gluasad.
- Pròiseas co-òrdanaichte systemd: cleachdaidh aonad an t-seirbheis modh Type=notify, agus cuiridh SdNotify fios gu systemd mu staidhean Ready, Reloading agus Stopping; tro shocaid raoin Unix, thèig dearbh-àireamh faidhle clàr-mapaichte BPF a thoirt seachad mus tèig fios a chur chun an t-seann shuidheachaidh gus a chur falamh.
- Ath-ghluasad airson innealan leasachaidh is àrainneachdan cuibhrichte: air macOS no ann an àrainneachdan gun cheadan CAP_BPF / CAP_NET_ADMIN, thèig an siostam a lùghdachadh gu fèin-ghnìomhach gus dearbh-àireamh faidhle cluinntinn a thoirt seachad tro shocaid raoin Unix SCM_RIGHTS (handoff_listener), agus còmhla ri GOAWAY, thèig na ceanglaichean a chur falamh.
