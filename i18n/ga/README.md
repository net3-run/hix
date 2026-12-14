# hio_api

Fráma oibre aonfhoirmithe HTTP (HTTP/1.1, HTTP/2, HTTP/3), glicéar deimhin dinimiciúil agus próiseáil baice sreabhaigh, bunaithe ar rialtas comhuaineasúin aonaid na snáithe le hio agus ar codec bhiniúil cholúin [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Úsáidtear PUT go huathúil do gach iarratas RPC; codlaítear ionchur, aschur agus earráidí gnothaí le icode; tacaíonn aon iarratas le gairithe comhuaineacha iolra agus le sreabhadh ón gceannlár; gineantar ainmlístaí incrimintiúla agus moduile gairithe don fhréamh-ghuaillí go huathoibríoch trí scannáil phéireamhach gan macró.

## Spéicseanna dearaithe

- Freastalaí iolra-phrótacail aonfhoirmithe: soláthraítear HTTP/1.1 go bhfoláir; cuirtear TLS, HTTP/2 agus QUIC ar fad leantachtach, HTTP/3 i bhfeidhm ar éileamh trí fheidhmíochtaí; tagraítear abstracht aonfhoirmithe cuairt agus freagra sreabhaigh amach.
- Architectúr gan ghlas aonaid na snáithe: leanann sé an mhodéil léarscáil fhreastail exlúise gach cnámh le hio; ní chuirtear glúnaí idir-chnúchartha, oibreanna adamhaigh ná boscaí dinimiciúil ar an bhealach te; déantar monomorphaisiú an slabhaird mheánghníomhaí ag an am comhiompraíochta.
- Próiseáil baice grúpaigh agus sreabhadh ilshreangach: tugtar tacaíocht do mheánghníomhaí ar leith a bhunú ar chuaire; pácktaítear gairithe comhuaineacha ar an gcuaire chéanna mar aon iarratas PUT; ritheann an ceannlár iad i gcomhuaineacht agus scríobhann siad ar ais sa réamh-órduintreacht trí shreabhadh frám soiléire, ag tacú go comhcheangailte le sreabhadh leanúnach ón gceannlár do ghlúine ar leith.
- Meicníocht scáthán ceann: deimhníonn an gineadóir cód ag an am comhiompraíochta an bhfuil SetCookie nó SetHeader sa shainmhíniú comhéagair agus gineann sé RpcHandler::writes_head; máirealaíonn an ceannlár brú cheann an fhreagra go dtí go gcríochnóidh gach glúine ceann, ansin cuimsítear na ceannaí go léir ar chomhcheangail agus aisghabhann sé aschur sreabhaigh.
- Glicéar deimhin dinimiciúil gan ghlas aon chnámh: lódáil de réir SNI ar éileamh agus cuimsiú iarratáin comhuaineacha; tacaíonn sé le roinn shainiúil agus ar aghaidh chur i gcás dífhostaithe; soláthraíonn an eagrán glicéir céanna seoladh TCP agus QUIC chun cinn gceannlára de réir ALPN.
- Giniúint cód péireamhach gan macró: úsáideann sé parséar gramadair Rust chun scannáil a dhéanamh ar chomhaid shainaitheanta agus ar fheidhmeanna asinchronacha poiblí; coinníonn sé go heincrimintiúil ainmlísta fheidhmeanna le huimhir nach n-aistreoidh riamh agus an t-ionsnámh; gineann sé moduile JS a scaoileann de réir éilimh agus sainmhíniú slán cineál i gcomparáid le [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Cuimsiú baice uathoibríoch gan aon bhriseadh agus athrá captcha: rithann an runtime fráma ag glacadh micrealtasc na n-éileamh de réir chuaire; cuirtear gairithe sreabhaigh ón gceannlár siar go neamhspleách agus tacaíonn siad le cealú; nuair a bhreathnaíonn cód státais captcha, ní chuingítear fanuasán amháin, athchuirtear gach glúine go neamhspleách agus seoltar deimhniú ar ais trí cheann an t-iarratais.
- Aistríocht gan athshoileá agus stopáil réidh: cuimsíonn sé comhartha ShutdownFlag chun dréanú a dhéanamh; ar Linux, soláthraíonn sé sreabhadh tinníocht aistrithe gan caillteanas páicéid in aghaidh systemd, ag áiriuighiú aistríocht TCP agus cuair chéarnach QUIC bunaithe ar eangaíocht DCID.

## Rannáin mhoduile

Ní choinníonn an comhaid api ach slándán RPC uachtair:

- core (hio_api_core): croí próiseála baice sreabhaigh bunaithe ar icode, sainmhíníonn sé frámú freagra soiléire, cód státa State, comhchontext iarratais Ctx agus léamh airí, gléasglicéar eangraithe an aonbhaice, scáthán ceann RpcHandler::writes_head agus StreamTx.
- cookie (hio_api_cookie): meánghníomhaí Cookie álainn agus eangairt DeviceId; iompraíonn aon Cookie i aithint fad shainiúil agus dáta sealbhaithe.
- captcha (hio_api_captcha): eangairt deimhniú athrá captcha, díchodlaíonn sé base64url gan lánach sa cheann c.
- gen (hio_api_gen / hio-api-gen): uirlis chaibidil-eangairt do scannáil gramadair Rust agus giniúint cód, parsálann sí paraiméid bunaithe ar clap_args, táirgeann sí ainmlísta Func incrimintiúil cobhsaí, ionsnámh ceannlára, moduile códú/díchódú tosaigh agus sainmhíniú cineál.
- js: runtime fráma _.js, soláthraíonn sí cros micrealtasc cuimsiú baice uathoibríoch, parsáil frám sreabhaigh, athrá captcha neamhspleách agus hocaí cód státa.

## Erganómaitheacht an chinnlára

### Sainmhíniú comhéagar péireamhach gan macró

Ag tagairt don ghlacadh chomhaid [hpc](https://github.com/i18n-site/hpc), is ionann gach módúl fo-phoiblí sa chomhad fréamh agus grúpa cuairte; sainmhínítear gach feidhm asinchronach phoiblí isteach sa mhódúl fo mar chomhéagar, gan gá mearú gníomhaí a chur ar fheidhmeanna gnothaí.

Mar shampla, máipíonn an chomhad mar seo a leanas:

- pub mod pub_api i api/mod.rs tagraítear mar mhadras cuairte gen::pub_api
- pub async fn signin i api/auth.rs tagraítear mar chomhéagar faoin ghrúpa sin

Aicmítear paraiméid de réir cineál go huathoibríoch ag an gcéim parsála gramadaí:

- Prionsabail bhunúsaigh an fhráma agus lámha, lena n-áirítear &Ctx, SetCookie, SetHeader agus StreamTx, ní thagann siad isteach san liosta paraiméad tosaigh.
- Sainmhínítear eangairt go huathúil trí Ext, mar shampla Ext(user): Ext<AuthUser>; scríobhtar cineálacha gnothaí slán, mar shampla Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, agus tógtar iad go huathoibríoch ón gcomhchontext ceannlára.
- Máipítear gach paraiméad eile sa seicheamh sainmhínithe mar inpharaiméad glúine tosaigh, iompráiltear an chuid iomlán le códú icode.

Sampla scríbhneoireachta fheidhme gnothaí:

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

// Glúine aon-eintreach: má níl aon chineál earráide sainiúil agat, imlínn an dara paraiméad géinearaigh
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Eangairt sainiúil agus earráid gnothaí cineál-lámhdhearg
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

// Comhéagar ceann freagra: má bhíonn SetCookie nó SetHeader sa shainmhíniú, sainmhínítear é mar true i writes_head sa chód gineadach
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Fillear ar ais cód státa captcha le iompar challenge roghnach
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Tiontaítear earráid gnothaí go huathoibríoch isteach i bfráma earráide cineál-lámhdhearg trí ?
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Sreabhadh ón gceannlár: seolann sé eintreachtaí i gcuradh leanúnach tríd StreamTx
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Nuair a bhriseann an t-úsáideoir, filleann send earráid, imíonn sé láithreach agus scaoileann sé an tasc uachtair
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### // Eangairt agus gléasglicéar an aonbhaice

// Roinn gairithe comhuaineacha sa bhaic chéanna an comhchontext iarratais Ctx; nuair a chomhlíonann eangairt sainiúil Extract, caithtear é faoi TypeId sa chomhchontext aonaid na snáithe laistigh den aonbhaic chéanna, chun earráid a sheachaint iolra gairithe isteach don stáit logáil isteach nó don bhunachar sonraí.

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
      // Dún an glúine fo-sheachtu láithreach le cód státa an fhráma
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### // Scáthán ceann agus cúiteacht

// Caithfear ceannaí HTTP a scaoileadh sula scríobhtar an chéad bhlóca corp-freagra, seachain sin ní féidir leis an gceannlár Set-Cookie a scaoileadh a thuas.

// Gineann an gineadóir cód RpcHandler::writes_head(&self, func_id: u32) -> bool bunaithe ar shainmhíniú an fheidhme gnothaí; athraíonn an ceannlár an mhodh aschair de réir an bhfuil glúine ceann sa bhaic:

- // Nuair nach bhfuil aon ghlúine ceann i bhaic ghinearálta, brúnn an meánghníomhaí seachtrach an chéad cheann de réir a cheile agus sáinníonn sé ceannaí an fhreagra HTTP; rithtear gairithe fo i gcomhuaineacht agus scríobhtar ar ais frám sa réamh-órduintreacht.
- Nuair a chuimsíonn sraith comhéadan scríbhneoireachta ceannaire, tá gach glaoch fho-thrasnach fós áos go comhuaineach, ach cuirfear moill ar sheoladh ceannairí freagartha HTTP go dtí go mbeidh na comhéadan scríbhneoireachta ceannaire go léir críochnaithe; stórálfar fhrámaí glaoch ghnátha a chríochnaíonn níos luaithe i mbafar cuimhne, agus nuair a chríochnóidh an comhéadan scríbhneoireachta ceannaire deireanach nó a théann sé as feidhm roimh ré, comhcheanglófar na ceannairí freagartha agus seolfar iad láithreach, ansin folófar an bafar agus fillfear ar aschur sreafa dhíreach.

### Róitear, meánbhogearraí agus tosú

Úsáideann an róitear comhcheangal chainníochtaí slabhra ginearálta, agus tacaíonn sé le róitear HTTP gnáth agus róitear próiseála grúpaí a bheith i bhfeidhm ag an am céanna; comhcheanglaítear gach róitear agus meánbhogearra go monamaithe ag am compaillithe, gan chostas dáileacháin dinimiciúil. Cuimsítear na cinn de réir ord clárúcháin ón taobh istigh amach; tá na cinn a chláraítear níos déanaí sa sraith sheachtrach agus iad ar dtús a fhaigheann an t-iarratas.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grúpa oscailte: cuir meánbhogearraí chun aitheantais gléine i bhfeidhm
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grúpa údarúcháin: féadfar meánbhogearraí neamhspleácha a chur i bhfeidhm de réir gá sula n-ionsúnn iad sa phríomh-róitear
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Róitear HTTP gnáth
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Meánbhogearraí seachtracha coiteann
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Ní mór creidiúnacht a chumasú go follasach chun comharthaí gléine a sheoladh thar theorainneacha domhain
        .with_credential(true)
        // Ní mór ceannairí athdhéanaimh deimhnithe a cheadú go follasach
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

Tugann hio_srv::Server ag an leibhéal íochtarach isteach soiléir tiománaí Server::on(core, addr) agus Server::with_listener(listener); nuair a chumasófar an gné h3, féadfar HTTP/1.1, HTTP/2 agus HTTP/3 a sheirbhí ar an gceangal céanna trí with_alt_svc agus serve_h3(app, h3_cfg), agus an róitear céanna, na meánbhogearraí agus comhartha stoptha a roinnt.

### Meánbhogearraí agus uirlisí iarratais

Ba e [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) agus [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) atá á n-úsáid mar bhunús chun meánbhogearraí agus tarraintoirí áitiúla snáithín a tháirgeadh. Soláthraíonn `hio_api_cookie` an comhartha gléine, soláthraíonn `hio_srv_mw` na meánbhogearraí HTTP coiteanna, agus soláthraíonn `hio_api_captcha` na creidiúnais deimhnithe:

- CookieI: Ní úsáidtear ach aon gharsona i amháin, agus is é a luach aitheantas gléine de shé bhite déag in éineacht le ceithre charachtar fadseasta don dáta eisithe; má tá sé in easnamh nó mídhleathach, gintear baithe randamacha agus déantar iad a chódú mar base64url chun iad a seoladh, le hairíonna HttpOnly, Secure, Path=/ agus Partitioned, agus le tréimhse bailíochta uasta ceithre chéad lá.
- Athnuachan uathoibríoch: má sháraíonn an dáta eisithe an spás athnuachana réamhshocraithe, thart ar dhá lá déag, nó má tá sé sa todhchaí, athsheoltar an t-i céanna agus nuashonraítear an dáta eisithe; ní scríobhtar ceannairí freagartha do na hiarratais laistigh den spás. Glacann próiseálaí imeallacha an chéad 22 carachtar mar eochair róiteáin chobhsaí.
- Beartas domhain: úsáidtear CookieDomain::AUTO_TLD mar réamhshocrú chun an leibhéal domhain deireanach a bhaint as Host an iarratais (is féidir líon na dteidil a choigeartú le with_tld_level); tacaítear freisin le CookieDomain::fixed chun domhan seasta a shonrú, nó le CookieDomain::HOST_ONLY chun é a chur i bhfeidhm ar an Host reatha amháin.
- RealIp: Ní chreidtear ceannairí iarratais próiseálaí mar réamhshocrú; tar éis .trusted() a ghairm, déantar seoladh fíor an chliaint a pharsáil de réir ord tosaíochta CF-Connecting-IP, X-Real-IP agus X-Forwarded-For; mura n-éiríonn leis nó mura bhfuil an creidiúnacht cumasaithe, filltear ar sheoladh an chéannais ar an gceangal.
- CaptchaToken: Laidear an creidiúnas deimhnithe base64url ón gceannairí iarratais athdhéanaimh c agus cuirtear isteach é sa chomhthéacs chun go ndéanfaidh an comhéadan é a fhíorú.
- Cors: Tacaíonn sé le CorsOrigin::Any, CorsOrigin::Echo agus CorsOrigin::Fixed, agus cuireann sé bac go huathoibríoch ar rogha OPTIONS agus seolann sé 204 ar ais; mar réamhshocrú, ní cheadaítear ach content-type, agus cuirtear an ceannairí deimhnithe leis trí allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: Déantar an teorainn uasta d'fhaid bhaithe an iarratais a fhíorú ag céim na meánbhogearraí; má sháraítear í, seoltar 413 Payload Too Large.
- TraceLog: Nuair a bhíonn sprioc logála Info comhfhreagrach cumasaithe, logáiltear modh gach iarratais, an bealach, an cód stádais, seoladh an chéannais agus an t-am feidhmiúcháin i míicreashoicindí.

## Prótacal sreinge agus cód stádais

### Roinnt iarratais agus freagartha ina bhfrámaí

Tá modh an iarratais socraithe mar PUT, agus is é an t-íospartach iarratais CallLi aonair atá códaithe in icode:

- id_li: liosta d'uimhreacha glaocháin; ní dhéantar aon uimhir a dhúblú laistigh den sraith chéanna
- func_li: liosta d'uimhreacha eintéiseanna feidhme
- arg_li: liosta de bhaitheanna códaithe icode do na comhpháirteanna ionchuir chomhfhreagracha

Seolann an freagra HTTP 200; laistigh de shreabhán DATA HTTP/1.1 Transfer-Encoding: chunked nó HTTP/2 agus HTTP/3, úsáidtear frámaí le fad soiléir, agus ní bhraitheann an parsáil ar theorainneacha roinnte pacáistí an tsraithe tarchuir:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Laistigh den sraith chéanna, scríobhtar call_idí éagsúla ar ais de réir ord iomlánaithe iarbhír; má bhíonn comhéadan sreafa ag an bhfreastalaí, seolfar il-frámaí StreamItem le haghaidh an call_id chéanna, agus seolfar StreamEnd nó fráma earráide sa deireadh. Má tá call_id cothrom le 0, ciallaíonn sé earráid leibhéal sraithe, amhail teip ar dhíchódú na sraithe iomláine nó sárú ar theorainn uimhreacha nó toirte.

### Sainmhínithe cód stádais

Úsáideann an leibhéal íochtarach u8 chun stádas glaocháin aonair a léiriú; coinníonn an fráma na bríonna seo a leanas:

- Ok: d'éirigh leis an nglaoch aonair; is é an t-íospartach baitheanna icode an luach ar ais
- StreamItem: brúitear aon eilimint sreafa; is é an t-íospartach baitheanna icode cineál na heiliminte
- StreamEnd: críochnaíonn an brú sreafa go gnáth; tá an t-íospartach folamh
- Err: thug an tsraith ghnó earráid ar ais; is é an t-íospartach baitheanna icode cineál earráide an chomhéadain
- Captcha: tá deimhniú daonna de dhíth; is é an t-íospartach sonraí roghnach dúshláin deimhnithe
- NeedSignin: ní logáladh isteach nó tá an stádas logála isteach éagobhsaí
- NoPermission: níl an cead ceart agat
- RateLimit: cuireadh teorainn ráta i bhfeidhm
- MissFunc: níl an uimhir feidhme ann nó tá sí as feidhm
- ArgsInvalid: theip ar dhíchódú an iarratais, na gcomhpháirteanna ionchuir nó an cheannairí deimhnithe
- BatchLimit: sháraigh líon na nglaoch nó toirt an iarratais teorainn na sraithe
- Internal: earráid inmheánach nach raibh roimhme ag an bhfreastalaí
- MiddlewareErr: dhiúltaigh an meánbhogearra nó theip ar a fheidhmiú

### Mecanachas athdhéanaimh deimhnithe

Nuair a spreagann il-glaocháin fho-thrasnacha comhuaineacha Captcha ag an am céanna, ní chuirfidh an tosaigh pop-up deimhnithe le chéile; ina ionad sin, spreagtar feidhm dhíomáirt deimhnithe a chláraigh an t-úsáideoir do gach call_id, agus tar éis na creidiúnais a fháil, athsheolfar iarratas PUT ar leithligh, agus cuirfear an creidiúnas base64url isteach sa cheannairí iarratais HTTP c chun é a sheoladh go díreach chuig an bhfreastalaí.

## Gineadh cód agus forbairt chiseal

### Scanadh agus paraiméadair ordaithe

Úsáideann an t-uirlis líne-ordaithe clap_args chun paraiméadair a pharsáil agus scannann sí na modúl agus na feidhmeanna poiblí sa treoirlíne foinse Rust a shonraítear:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Paraiméadar suímh: treoirlíne foinse API Rust (ina bhfuil mod.rs nó lib.rs)
- --rs: treoirlíne aschuir chun eintéiseanna Rust, nascadh róiteirí agus dáileoir a ghiniúint
- --js：comhadlann aschuir do chódáil/díchódáil front-end, feidhmeanna comhéadain agus dearbhuithe cineálacha a ghintear
- --runtime：cosán chun an t-imscaradh front-end a allmhairiú sa chód a ghintear; is é ./_.js an luach réamhshocraithe
- --icode-pkg：ainm an phacáiste bhunúsach icode a allmhairítear sa chód a ghintear; is é @i18n.site/icode an luach réamhshocraithe
- --bigint-type：maipáil an t-ainm réamhshocraithe cineáil ar leith le códáil/díchódáil BigInt (u64n nó i64n); tugtar tacaíocht do scaradh le camóg nó do chur isteach arís arís

### Gineadh incriminteach cobhsaí d'enumanna agus d'struchtúir ionchuir

Le gach scanadh, léitear ar dtús na comhaid ghintithe atá ann cheana agus comhordóitear na huimhreacha de réir iomlánainm na bhfeidhmeanna; cuirtear uimhreacha le feidhmeanna nua i ndiaidh a chéile, agus coinnítear uimhreacha feidhmeanna a scriosadh mar nótaí chun áiteanna a ghlacadh gan iad a athúsáid choíche. Má athbhunaítear feidhm den ainm céanna níos déanaí, leanfar den uimhir bhunaidh, rud a chinntíonn comhoiriúnacht phrótacail idir leaganacha roimhe agus leaganacha nua le linn sheolta gréisce agus athshlánuithe te:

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

Maidir le hionchuir feidhmeanna gnó seachas paraiméadair an fhráma, déantar iad a láimhseáil go huathoibríoch de réir na rialacha seo a leanas:

- Mura bhfuil aon pharaiméadar gnó ann, seoltar barróg fholamh go díreach agus ní ghintear aon struchtúr breise.
- Má tá an t-aon pharaiméadar gnó ann ina struchtúr saincheaptha cheana féin, athúsáidtear an struchtúr sin go díreach.
- Má tá paraiméadar ionchuir amháin de chineál scálach, coimeádáin nó enum ann, nó má tá ilpharaiméadair i gceist, comhcheanglaítear go huathoibríoch struchtúr ionchuir folaithe sa chód a ghintear chun fo-thrácht sonraí maitreata icode a iompar; fágann sé seo gur féidir paraiméadair roghnach a chur leis sa deireadh níos déanaí gan chomhoiriúnacht le cliantí seanleagain a bhriseadh.
- Má ghlacann feidhm gnó paraiméadair mar &str nó &[u8], cuirfidh an struchtúr ionchuir a ghintear paraiméadair shaolré leis go huathoibríoch agus déanfar díchódú trí iasacht gan chóipeáil ó bhafar an iarratais; cuirfear comhartha luach réamhshocraithe icode leis go huathoibríoch do pharaiméadair Option a leanann a chéile ag an deireadh.

### Rianú agus fíorú inrochtaineachta cineálacha

Ag tosú ó chineálacha fréamhacha na gcomhéadann a nochtar ag gach bealach, rianaíonn an scanóir na struchtúir shaincheaptha, na enumanna agus na réamhshocruithe cineáil a thagann chomh mór agus thar mheadhan agus thar spás oibre trí na hionchuir, na luachanna ar ais, na nithe StreamTx agus earráidí gnó:

- Ní ghintear ach na cineálacha atá inrochtana go fíor ag an gcomhéadan; ní nochtar struchtúir shonraí príobháideacha inmheánacha don fhront-end.
- Leathnaítear struchtúir ghinearálaithe trí shonrú aonstatach de réir argóintí fíor an chomhéadain; déantar réamhshocruithe type a mhapáil go huathoibríoch trí chiseal.
- Comhtháthaítear airíonna skip agus default tairiseach ar réimsí; má tá slonn casta i luach réamhshocraithe nach féidir a mheas ag an taobh statach, tugtar earráid le linn an scánaigh.
- Maidir le cineálacha slánuimhreacha a bhfuil cruas seascaid bit i gceist leo, tá sé indéachtach an t-ainm réamhshocraithe ar leith a mhapáil le códáil/díchódáil BigInt trí --bigint-type, chun caillteanas cruasa a sheachaint i n-ualainn shnámhphointe dhúbailte sa bhrabhsálaí.
- Má tá easpa déantúis Encode nó Decode icode ar chineál saincheaptha inrochtana, aimhrítear an cosán chomhaid go díreach agus tugtar earráid le linn an scánaigh.

### Struchtúr táirgí JS agus trasghlacadh nótaí

Ag leanúint stíl chompaigh statach [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), déantar gineadh chód front-end iomlán in Rust glan, gan aon spleáchas ar imscaradh Node nó Bun:

- Leanann struchtúir agus tuipilí léiriú dlúith ar bhonn ábhar; ag an am compaict, tógtar comhcheanglaithe bunúsacha a úsáidtear arís agus arís eile isteach in _e.js agus _d.js comhroinnte. Athallmhairítear go huathoibríoch chineálacha a bhfuil an tsínith chéanna acu chun iad a athúsáid, agus déantar crios crainn de réir riachtanais trí phacáisteoir.
- Gintear go comhuaineach oibiacht thairisigh eangaille réimsí do gach struchtúr; cuireann sé tacaíocht ar fáil do dhíchruthú ailléireach agus do rochtain ar réimsí trí ainm trí thairiscí eangaille, gan aon chostas breise a phacáistiú oibiachta.
- Gintear oibiacht thairisigh slánuimhreach ainmnithe do enumanna gan barróg; gintear comhthairisí tuipilí inbhéartha do enumanna le barróg; agus nascann enumanna agus struchtúir earráidí gnó go huathoibríoch leis an ndíchódóir earráide a fhreagraíonn don ghlao.
- Allmhairíonn gach comhad comhéadain an phrimitív ghlaoite bhunúis ó ./_.js agus nascann sé go huathoibríoch uimhir na feidhme, an códóir ionchuir, an díchódóir aschuir agus an díchódóir earráide.
- Gintear go comhuaineach comhad dearbhaithe iomlán .d.ts, agus úsáidtear tuipilí ainmnithe TypeScript chun gach ainm réimse, cineál tairisigh eangaille réimse agus sainmhíniú leagan enum a choinneáil.
- Tarraingítear nótaí doicimhinte ó chód foinse Rust agus cuirtear go huathoibríoch iad ar fheidhmeanna, paraiméadair, struchtúir, réimsí agus leagananna enum sa chód .js agus .d.ts a ghintear.

## Eirgeanamaíocht an fhront-end

### Socruithe an imscarthaidh

Onnmhairíonn imscaradh front-end ./_.js State, StatusError agus na crochtaí socruithe comhshaoil seo a leanas:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Socraigh bunúis an chomhéadain nó réimse an bhhealaigh
setBase('/api')

// Roghnach: coigeartaigh an uasteorainn comhtháthaithe (is é an luach réamhshocraithe sé aighí chéad aighí nithe agus 256 KiB in aghaidh an phacáiste amháin)
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Cláraigh loighic phoicéad fíorúcháin asionraithe; glaonnar gach ceann ar leith agus ní chomhtháthaítear iad lena chéile
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Cláraigh crochta uilechoiteann do chódanna stádais; is féidir an luach ar ais a úsáid chun fo-scríobh a chur deireadh
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Ghlaochtaí gnó agus comhtháthú uathoibríoch

Oibríonn na feidhmeanna front-end a ghintear ar an gcaoi chéanna le gnáthfheidhmeanna asionraithe; coinníonn an t-imscaradh ciste feithimh do ghlaochtaí atá le seoladh de réir bealaigh, agus cuireann sé tacaíocht ar fáil chun signal agus headers a chur isteach trí pharaiméadar roghnach ag an deireadh:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// I nglúth na himeachta céanna, comhtháthaítear glaochtaí chuig an mbealach céanna go huathoibríoch ina n-PUT amháin trí mhicreathascailt
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Is féidir réimsí a rochtain trí dhíchruthú ailléireach nó trí thairiscí eangaille struchtúir, gan aon oibiacht bhreise a phacáistiú
const [uid, name] = user
console.log(uid, name, user[User.name])

// Déantar earráidí gnó daingean-chineálaithe a dhíchódú agus a scaoileadh go huathoibríoch
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Earráid pasfhocail')
  }
}

// Tugann brú sreabhach an fhreastalaí AsyncIterable ar ais; tá sé indéanta é a thréigean go gníomhach le AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Dia dhuit', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Rialacha comhtháthaithe agus seolta dhíreach:

- Cuirtear glaochtaí aonair chuig an mbealach céanna sa chiste feithimh agus sceidealítear micreathascailt chun iad a fhuascailt go comhchuibheasach nuair a thagann an chéad nite isteach; má shroicheann líon na nithe sa chiste nó méid na mbiteanna códaithe an uasteorainn, seoltar iad láithreach roimh ré.
- Seachnaíonn glaochtaí athdhéanaimh a bhfuil ceannteideal fíorúcháin c acu, barróga ollmhóra a sháraíonn tairseach bhiot an phacáiste amháin, agus glaochtaí sreabhacha ón bhfreastalaí an ciste comhtháthaithe go huathoibríoch; seoltar iarratais PUT neamhspleácha iontu, ionas nach mbrisfear glaochtaí gearra sa phacáiste céanna de bharr ghearradh iarratais sreabhach sa front-end.

## Taisceadh dinimiciúil teastas

I gcásanna TLS il-dhaimhne agus QUIC, soláthraítear conradh luchtaithe teastas agus taisceadh gan ghlas ar chroí amháin:

- Comhoiriúnacht stórála neamhspleách: ní éilíonn hio_cert_trait::CertLoader an srian Send, agus féadfaidh an leibhéal íochtair pool naisc áitiúil snáithíne a choinneáil go díreach; glacann load le SNI roghnach (nuair nach bhfuil SNI ann, féadfar CertScope::Default a thabhairt ar ais), agus tacaíonn sé le raonta Exact agus Wildcard.
- Comhtháthú comhuaineach agus díothú: comhroinntear hio_cert::CertStore trí Rc ar chroí amháin; comhtháthaítear luchtuithe fionnuara comhdhaimhne a thagann go comhuaineach ina n-aisiompú amháin go bhfoinse, faoi smacht teorainn ama; tá tacaíocht ann do straitéisí díothaithe S3-FIFO agus LRU, do thaisceadh diúltach le haghaidh toradh folamh agus earráid, agus do ghlanadh sceidealaithe cúlra.
- Scriosadh sábháilte tar éis éaga: nuair a aimsítear teasta atá éagtha, seoltar ExpiredCert a chuimsíonn méarchlár SHA-256 an teastais duibhín go CertLoader::remove, chun scriosadh dearmadta teasta nua a sheachaint i gcás athnuachan comhuaineach.
- Athúsáid thar phrótacail: gineann an CertStore céanna socruithe freastalaí TCP agus QUIC, agus taisceann sé iad, trí resolve_tcp agus resolve_quic de réir liostaí ALPN a shocrófar; tugann sé tacaíocht don gcomhéadan SniResolve chun nascadh díreach a dhéanamh le lámhach TLS.

## Dúnadh galánta agus athshlánú gan bhriseadh

### Comhartha stoptha agus folúsú naisc

Éistann an t-íoschóip le comharthaí briste agus múchta trí hio_signal::ShutdownFlag (Server::with_shutdown_flag nó an t-ainmheáin Server::with_ctrl_c):

- A luaithe a fhaightear an comhartha, cuirtear stop láithreach le naisc nua a ghlac isteach, tógannar na naisc fhada fhánaigh ar ais agus dúntar iad; ag an am céanna, seoltar frámaí GOAWAY chuig na naisc ghniomhacha HTTP/2 agus HTTP/3 chun na cliant a chur ar an eolas chun aistriú.
- Fanann sé go gcríochnóidh na hiarratais atá ar siúl agus na sruthanna gníomhacha go nádúrtha laistigh de thréimhse drain_timeout; tar éis an teorainn ama, aisghabhann sé na naisc atá fágtha go hordúil agus téann sé as an bpróiseas.

### Athshlánú te ar Linux agus comhoibriú le systemd

I gcás ailtireacht lúb imeachta neamhspleách in aghaidh an chroí ar Linux, déantar athshlánú te gan pácaistí a chailleadh a chur i bhfeidhm trí hio_restart agus hio_quic_dcid ag obair le chéile:

- Rannánú an chroí agus aistriú TCP: éisteacht gach croí oibre leis an bport trí SO_REUSEPORT; ar Linux, cruthaíonn KernelRouter tábla comhroinnte agus ceanglaítear BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) air; nuair a bheidh an t-íoschóip nua réidh, athraítear an leibhéal active_gen chun naisc nua a thabhairt isteach sa phróiseas nua, agus úsáidtear net.ipv4.tcp_migrate_req chun na naisc láimhdeachais nach bhfuil glactha fós a aistriú.
- Rútáil QUIC bunaithe ar DCID: códálann an t-íoschóip QUIC an leagan uimhir mhagantach, an uimhir leibhéil agus uimhir an chroí oibre isteach in DcidRoute, an t-aitheantóir naisc sprioc; le linn na tréimhse uasghráduithe, seolann an clár eBPF na pacáistí láimhdeachais ceann-fhada chuig an leibhéal nua, agus seolann sé na pacáistí sonraí ceann-gearr a bhfuil an seanleibhéal iontu ar ais chuig an gcroí comhfhreagrach sa phróiseas sean; comhoibríonn an seanphróiseas trí GOAWAY HTTP/3 a sheoladh chun na cliant a threorú chun aistriú.
- Próiseas comhoibrithe systemd: úsáideann an aonad seirbhíse mód Type=notify; trí SdNotify, tuairiscítear stádais Ready, Reloading agus Stopping do systemd, agus tar éis na sonraíoirí comhad do tháblaí BPF a mhalartú trí shocaidh réimse Unix, cuirtear an t-íoschóip sean ar an eolas chun na naisc a fholmhú.
- Cúlú don mheaisín forbartha agus don timpeallacht theoranta: ar macOS nó i dtimpeallachtaí nach bhfuil CAP_BPF ná CAP_NET_ADMIN acu, déantar cúlú go huathoibríoch chun na sonraíoirí comhad éisteachta a mhalartú trí SCM_RIGHTS (handoff_listener) i socaidh réimse Unix, agus úsáidtear GOAWAY chun na naisc a fholmhú.
