# hio_api

Comhtháthú HTTP (HTTP/1.1, HTTP/2, HTTP/3), taisceadh dinimiciúil teastas, agus comhtháthú próiseála baitséad sruthaithe atá tógtha ar an rúnraon asioncronach hio atá suite go háitiúil i ngáintiúil agus ar chódaitheoir dénártha colúrach [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Úsáideann gach iarratas RPC an modh PUT go comhchuibheasach; déantar na hionchuir, na h-aschuir agus na hearráidí gnó go léir a chódú le icode. Tacaíonn iarratas aonair le tarmlabhairt chomhuaineach ilmhódach agus le puiseadh sruthaithe ar thaobh an fhreastalaí, agus gintear go huathoibríoch eintéas incriminteach agus modúl glaonna ar thaobh an bhrabhsálaí trí scanadh glan bunaithe ar chomhghairdeas, gan aon mhacraí.

## Spriocanna Dearaidh

- Freastalaí comhtháite ilphrótacail: Soláthraítear HTTP/1.1 mar rogha réamhshocraithe, agus cumasaítear TLS, HTTP/2 (QUIC iomlán inmheánach) agus HTTP/3 de réir mar is gá trí ghnéithe, ag nochtadh abstracht chomhsheasmhach rúthaithe agus freagarthaí sruthaithe.
- Ailtireacht gan ghlasáil atá suite go háitiúil sa tsnáithe: Faigheann sé múnla hio de lúb imeachtaí eisiach do gach croí le hoidhreacht; ní thugann na bealaí teasa glasálacha traschroí, oibríochtaí atamacha ná boscaíocht sheolta dhinimiciúil isteach, agus déantar slabhra an mheánbogearraí a mhonamorfú ag am an chomhlaithe.
- Próiseáil bhaitséad ghrúpáilte agus sruthú ilmhódach: Tacaíonn sé le meánbogearraí neamhspleácha a shuiteáil ar bhealaí. Pacáiltear glaonna comhuaineacha ar an mbealach céanna in aon PUT amháin; cuireann an freastalaí chun cinn iad go comhuaineach agus scríobhann sé ar ais iad de réir ord an chríochnaithe trí shruthú soiléir le teorainneacha frámaí, agus tacaíonn sé freisin le puiseadh leanúnach ón bhfreastalaí do ghlao aonair.
- Meicníocht bhacainn an cheann scríofa: scanann an gineadóir cód sínithe comhéadain ag am an chomhlaithe chun SetCookie nó SetHeader a aimsiú agus gineann sé RpcHandler::writes_head. Cuireann an freastalaí moill ar shruthú cheannairí an fhreagartha go dtí go gcríochnaíonn gach glao ceann scríofa, ansin comhcheanglaíonn sé na ceannairí agus leanann sé ar aghaidh leis an aschur sruthaithe.
- Taisce dinimiciúil teastas gan ghlasáil ar aonchroí: lódálann sé de réir mar is gá trí SNI agus comhcheanglaíonn sé iarratais chomhuaineacha; tacaíonn sé le comhroinnt ath-ionad agus le haisghairmeacha éaga. Astaíonn an tsampla taisce chéanna cumraíochtaí freastalaí TCP agus QUIC faoi seach bunaithe ar ALPN.
- Giniúint cód glan bunaithe ar chomhghairdeas, gan aon mhacraí: Úsáideann sé parsáil chomhréire Rust chun an comhadlann chomhghairdeas agus feidhmeanna asioncronacha poiblí a scanadh, ag cothabháil go hincriminteach eintéas feidhmeanna le haitheantóirí nach n-úsáidtear arís agus díspachóir, agus gineann sé modúil JS is féidir a chrapadh de réir mar is gá agus dearbhuithe iomlána cineáil atá ailínithe le [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Uathphacáilíocht shleamhain agus athdhéanamh CAPTCHA: Déanann an riteog brabhsálaí micreathascail a phacáil go huathoibríoch de réir bealaigh; seoltar glaoiteacha sruthaithe ar thaobh an fhreastalaí go neamhspleách agus tacaítear lena gcuirtear ar fionraí iad. Nuair a tharlaíonn cód stádais CAPTCHA, ní chuirtear na fuinneoga pop suas le chéile—déantar gach glao a athdhéanamh ar leithligh agus seoltar na sonraí cruthúnais ar ais trí cheannteidil iarratais.
- Atosú gan bhriseadh agus múchadh réidh: Cuireann sé comhartha ShutdownFlag san áireamh chun dréanadh a dhéanamh, agus soláthraíonn sé sreabhadh atosaithe teo gan chailliúint páicéad ar Linux i gcomhordú le systemd, lena n-áirítear aistriú TCP agus rúthú QUIC ag leibhéal an chroí ar bhonn códú DCID.

## Leagan amach na modúl

Ní bhíonn sa spás oibre seo ach an tsraith RPC ardfhaisnéis:

- core (hio_api_core): An croí próiseála pacáistí sruthaithe bunaithe ar icode, lena sainítear frámaíocht shoiléir freagartha, cóid stádais State, comhthéacs iarratais Ctx agus rochtain ar airíonna, taisceadh tarraingtheora in aghaidh an phacáiste, bacainn scríofa RpcHandler::writes_head, agus StreamTx.
- cookie (hio_api_cookie): Meánbhogearraí Chóicís Ghléise agus tarraingtheora DeviceId; iompraíonn aon i Cookie aonair aitheantóir d’fhad seasta agus dáta eisithe.
- captcha (hio_api_captcha): Tarraingtheora sonraí cruthúnais le haghaidh athdhéanamh CAPTCHA, ag déchódú an base64url gan líontán sa cheannteideal c.
- gen (hio_api_gen / hio-api-gen): Uirlis CLI chun sintacs Rust a scanadh agus cód a ghiniúint, a pharsálann argóintí trí clap_args agus a ghineann enum Func atá cobhsaí go méadaitheach, díspiseoir ar thaobh an fhreastalaí, modúil chóideála tosaigh, agus dearbhuithe cineáil.
- js: an riteog ar thaobh an bhrabhsálaí _.js, a sholáthraíonn ciseal pacáistí uath-chomhtháite bunaithe ar mhicreathascail, déchódú frámaí sruthaithe, athdhéanamh neamhspleách CAPTCHA, agus crocaí cóid stádais.

## Earganamaic an taobh thiar

### Sainmhíniú Comhéadain ar Bhunús Conbhinsiún Glan, Gan Mhacra

Ag leanúint chomhchleachtais threoráin [hpc](https://github.com/i18n-site/hpc), scanfar na fo-mhodúil phoiblí faoin bhfearas bunaidh agus freagróidh siad do ghrúpaí bealaigh; nochtfar feidhmeanna poiblí asynchrónacha laistigh de fho-mhodúl go díreach mar chomhéadain, gan aon mharcáil mhacra nósimeadraíoch a bheith de dhíth ar fheidhmeanna gnó.

Mar shampla, seo a leanas an mhapáil threoráin:

- Nochtar an pub mod pub_api in api/mod.rs mar an modúl rúthaithe gen::pub_api
- Nochtar pub async fn signin in api/auth.rs mar chomhéadan faoin ngrúpa sin.

Aicmítear paraiméadair go huathoibríoch de réir cineáil le linn pharsáil na sintéise:

- Ní áirítear bunphrimitíveanna agus láimhseálaithe an fhréamhchórais, lena n-áirítear &Ctx, SetCookie, SetHeader, agus StreamTx, i liosta paraiméadar an tosaigh.
- Declaráitear na hiontógálaithe go hionfhoirmeach trí Ext, mar shampla Ext(user): Ext<AuthUser>; úsáideann cineálacha gnó bealaí iomlána, mar shampla Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, agus baintear amach iad go huathoibríoch ag an gcomhthéacs taobh-fhreastalaí.
- Mapáiltear na paraiméadair eile go léir chuig argóintí glao an tosaigh i gordú na ndearbhuithe, agus seoltar an t-íospartach iomlán mar icode.

Sampla feidhme gnó:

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

// Glao aonair: fág an dara paraiméadar ginearálta ar lár nuair nach bhfuil cineál earráide saincheaptha de dhíth.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Iontógálaithe saincheaptha agus earráidí gnó láidre-típeáilte.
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

// Comhéadan scríbhneoireachta tosaigh: marcáilte mar fhíor i writes_head a ghintear nuair a chuimsíonn an sín SetCookie nó SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Filleann cód stádais CAPTCHA le híosluchtú dúshláin roghnach.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Tiontaítear earráidí gnó go huathoibríoch chuig frámaí earráide láidre-típeáilte trí ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Brú sruthaithe taobh-fhreastalaí: seol iontrálacha go leanúnach trí StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Nuair a dhícheanglaíonn an cliant, filleann send earráid; téigh amach láithreach agus scaoil an tasc uachtair.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Iontógálaithe agus Taisce Laistigh den Bhaisc

Comhroinneann glaonna comhuaineacha sa bhaisc chéanna an comhthéacs iarratais Ctx. A luaithe a chuireann iontógálaí saincheaptha Extract i bhfeidhm, déantar é a thaisceadh de réir TypeId sa chomhthéacs snáithín-áitiúil laistigh den bhaisc sin, rud a chuireann cosc ar fho-ghlaonna comhuaineacha iolracha staid logála isteach nó an bunachar sonraí a cheistiú arís agus arís eile.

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
      // Cuir stop ar an bhfo-ghlao reatha go díreach le cód stádais an fhréamhchórais.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Bacainn Uachtair-Scríobhtha agus Rith Comhuaineach

Ní mór ceannteidil fhreagra HTTP a sheoladh roimh an chéad píosa den chorp; mura ndéanfar é, ní féidir leis an bhfreastalaí Set-Cookie a chur amach a thuilleadh.

Gineann an gineadóir cóid `RpcHandler::writes_head(&self, func_id: u32) -> bool` bunaithe ar shainchomharthaí feidhme gnó; athraíonn an freastalaí mód aschuíreach de réir a bhfuil glaoiteanna write-head sa bhaisc nó nach bhfuil:

- I ngeárchás ghnáth gan chomhéadainn write-head, fuascailtear na ceannteidil fhreagra HTTP láithreach ag an meánbhogearra is seachtracha go díreach tar éis iad a scríobh; rithtear na fo-tharmlaíochtaí go comhuaineach agus scríobhtar na frámaí ar ais de réir ord na gcomhlánuithe.
- Nuair a bhíonn comhéadainn write-head sa bhaisc, cuireann na fo-tharmlaíochtaí go léir chun cinn fós go comhuaineach, ach cuirtear fhuascailt na gceannteidil fhreagra HTTP ar fionraí go dtí go gcomhlánaíonn gach glao write-head; stálaítear frámaí ó ghlaonna gnáth a chríochnaigh níos luaithe i mbafar cuimhne. Nuair a chríochnaíonn an glao write-head deireanach nó nuair a théann sé as go luath, comhcheanglaítear na ceannteidil fhreagra agus seoltar iad láithreach, foláitear an bafar, agus athosaítear aschur sruthaithe díreach.

### Róiteoireacht, Meánbhogearraí agus Tosach

Baineann an róiteoireacht úsáid as comhdhéanamh ginearálta bunaithe ar shlabhra, agus tacaíonn sí le comhchónaíocht bealaí HTTP simplí agus bealaí próiseála baisc ghrúpáilte; déantar na bealaí agus na meánbhogearraí go léir a mhonomorfú ag an am comhchlárúcháin gan aon chostas seolta dinimiciúil. Cuimsíonn na ciseail ón gceann is inmheánaí go dtí an ceann is seachtracha de réir ord na clárúcháin; tá na ciseail a chlaireodh níos déanaí ar an taobh seachtrach agus faigheann siad na hiarratais ar dtús.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Grúpa poiblí: cuir meánbhogearra Cookie an t-aitheantóra gléise ar bun
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grúpa fíorúcháin: ceangail go roghnach meánbhogearraí neamhspleácha roimh aonú isteach sa phríomh-rás
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Rás HTTP gnáth.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Meánbhogearraí seachtracha comhroinnte.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Éilíonn fianáin fheiste tras-thionscnaimh go ndéanfar dintiúir a chumasú go sainráite
        .with_credential(true)
        // Ní mór ceanntásc athtriail captcha a chur ar liosta ceadaithe go sainráite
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

Tugann an hio_srv::Server bunúsach pointeáilteacha ionchaidh do dhreifeadóir ar leith: Server::on(core, addr) agus Server::with_listener(listener); nuair atá an gné h3 cumtha, ligeann with_alt_svc agus serve_h3(app, h3_cfg) seirbhís a thabhairt do HTTP/1.1, HTTP/2, agus HTTP/3 ar an bport céanna ag an am céanna, ag roinnt an chéanna rúitéar, mideochóir, agus comhartha díonaithe.

### Mideochóir agus Uirlisí Iarratais

Díolann sé ó [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) agus [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) go mideochóir agus tarracáin áitiúla snáithín. Soláthraítear Cookies Gléas ag `hio_api_cookie`, mideochóir ginearálta HTTP ag `hio_srv_mw`, agus aicmí captcha ag `hio_api_captcha`:

- CookieI: úsáideann sé cookie i amháin a bhfuil ainscneacht gléise seasca bhuaite agus dáta scaoilte caraictir cheithrecharach seasta mar luach aige; nuair atá eascairte nó mí-úsáidte, giniúnaítear bearnaí randamacha agus seoltar iad eancódithe le base64url, le hairíonna HttpOnly, Secure, Path=/, Partitioned, agus tréimhse mhéadaithe ceithre chuid de chéad lá.
- Athnuaigh uathoibríoch: nuair a sháraíonn an dáta scaoilte an eatramh athnuachta ~12 lá atá mar dhíaulta nó má bhuaileann sé sa todhchaí, athshcaoiltear an i céanna le dáta scaoilte nuashonraithe; ní scríobhtar ceannán freagra d'iarrataí laistigh den eatramh. Úsáideann seirbhíseacha imeachta na 22 caraictir ar dtús mar eochair rúitéar seasta.
- Polasaí foirme: is é CookieDomain::AUTO_TLD an díaulta, a dhéanann an lipéad iarscríbhíní poiblí dheireanach a bhaint as Host an iarratais (in athrú trí with_tld_level); tacaítear freisin le CookieDomain::fixed do fhoirne sheasta shonraithe agus le CookieDomain::HOST_ONLY chun an réimse a chur isteach sa Host reatha.
- RealIp: ní chredítear ceannacha seirbhiseach de ghnáth; tar éis .trusted() a ghearadh, déantar seiceáil ar sheoladh fíor an chliainte de réir na seichimh fothaíochta CF-Connecting-IP, X-Real-IP, X-Forwarded-For, ag titim ar ais go seoladh ceangail na gcomharba nuair nach gcomhmaipeann aon cheannán nó nach bhfuil an t-arthú ciontaithe cumtha.
- CaptchaToken: léann sé aicme captcha base64url ón gceanntán aththriail c agus scaoileann sé isteach sa chomhthéacs do threimhse API.
- Cors: tacaíonn sé le CorsOrigin::Any, CorsOrigin::Echo, agus CorsOrigin::Fixed; ghabhann sé go huathoibríoch iarratais réamhseolta OPTIONS agus cuireann sé 204 ar ais; mar rogha réamhshocraithe, ní cheadaítear ach content-type, agus cuireann allow_header(hio_api_captcha::CAPTCHA_HEADER) an ceannteideal captcha leis.
- BodyLimit: déanann sé bailíochtú ar theorainn fad beart gutháin an iarratais ag céim an mheánbhogearra agus cuireann sé 413 Payload Too Large ar ais nuair a sháraítear í.
- TraceLog: nuair a chuirtear sprioc logála Info chomhfhreaghrach i ngleas, taifeadann sé modh, bealach, cód stádais, seoladh comhpháirtí, agus fad i micreashoicindí gach iarratais.

## Prótacail Sreinge agus Códacha Stádais

### Framáil Iarratais agus Freagartha

Tá modh an iarratais socraithe mar PUT; is CallLi aonair a chódáladh le icode atá sa ghuthán:

- id_li: liosta uimhreacha seicheimh ghlao; tá na huimhreacha seicheimh uathúil laistigh den bhaisc chéanna.
- func_li: Liosta ordshonraí eintéise feidhmeanna
- arg_li: Liosta fuilsean beart arna gcódú le icode do na hargóintí chomhfhreagraigh

Cuireann an freagra HTTP 200 ar ais, ag úsáid framáil fhaid shaibhrithe laistigh de HTTP/1.1 Transfer-Encoding: chunked nó de shruthanna DATA HTTP/2 agus HTTP/3; tá an parsáil neamhspleách ar theorainneacha roinnte céim iompair:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Laistigh den bhaisc chéanna, scríobhtar call_ids éagsúla ar ais de réir ord críochnaithe a fheidhmíonn i ndáirí; soláthraíonn deireadh sruthaithe ar thaobh an fhreastalaí ilfhreaimh StreamItem as a chéile don call_id céanna, agus ansin fhráma StreamEnd nó earráide. Nuair is 0 é call_id, léiríonn sé earráid fhramála ar leibhéal na baisce, amhail teip dhíchódaíochta, ró-mhéadaíocht ar an gcunntas, nó sárú ar theorainn mhéide.

### Sainmhínithe Cód Stádais

Úsáideann an léiriú bunúsach u8 le haghaidh stádas gach glao aonair; cuitheann na bríonna seo a leanas leis an gcreat:

- Ok: d'éirigh leis an nglao aonair; is iad bearta icode an luach ar ais atá sa fhilleadh
- StreamItem: aon rud sonraí sruthaithe; is iad bearta icode cineál an ruda atá sa fhilleadh
- StreamEnd: críochnaíodh an srutháil go gnáth; tá an filladh folamh
- Err: earráid ar leibhéal ghnó a cuireadh ar ais; is iad bearta icode cineál earráide an deireáin atá sa fhilleadh
- Captcha: teastaíonn fíorú daonna; is sonraí dúshláin captcha roghnach atá sa fhilleadh
- NeedSignin: níor shíníodh isteach nó tá an seisiún imithe in éag
- NoPermission: ceadanna neamhleor
- RateLimit: cuireadh teorainn ráta i bhfeidhm
- MissFunc: níor aimsíodh ordshonraigh na feidhme nó cuireadh as feidhm í
- ArgsInvalid: theip ar dhíchódú guthán an iarratais, ar na hargóintí ionchuir, nó ar cheannteideal iarratais captcha.
- BatchLimit: sháraigh líon na nglao nó méid an fhillte in aghaidh na baisce an teorainn
- Internal: earráid inmheánach gánte ar an bhfreastalaí
- MiddlewareErr: dhiúltaigh an meánbhogearra nó theip air é a fheidhmiú

### Mecánach Atdhearfaithe Captcha

Nuair a spreagann roinnt fo-ghlao comhuaineach Captcha ag an am céanna, ní chomhcheanglaíonn an tosach na fógraí captcha; ina ionad sin, glaochfaidh sé go neamhspleách ar an bhfeidhm captcha asioncronach a chláraigh an t-úsáideoir do gach call_id, agus ansin seolfaidh sé aon iarratas PUT amháin arís chuig an bhfreastalaí, ina bhfuil an dearbhán base64url i gceannaire iarratais HTTP `c`.

## Giniúint Cód agus Forbairt Chéimnitheach

### Scanadh agus Argóintí CLI

Próiseálann an uirlis CLI argóintí trí clap_args agus scanann sí modúlacha agus feidhmeanna poiblí faoi threorach foinse arna sonra:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Argóint shuímh: an bealach chuig an treorach foinse API Rust (ina bhfuil mod.rs nó lib.rs).
- --rs: an treorach aschuir do na heanóim Rust, na nascleanúna bealaigh agus an díspiseoir a ghintear
- --js: an treorach aschuir do na cóidéir tosach, na feidhmeanna deiridh agus na dearbhuithe cineáil a ghintear
- --runtime: an bealach allmhairiúcháin don réamhaimsear tosach sa chód a ghintear; is é ./_.js an luach réamhshocraithe
- --icode-pkg: ainm an phacáiste allmhairiúcháin don réamhaimsear bhunúsach icode sa chód a ghintear; is é @i18n.site/icode an luach réamhshocraithe.
- --bigint-type: mapálann sé ainm cliste cineáil arna sonra chuig cóidéar BigInt (u64n nó i64n); tacaíonn sé le luachanna scartha le camóga nó le bratacha arísithe.

### Eanóim Chobhsaí Céimnitheacha agus Giniúint Struchtúir Argóintí

Le gach scanadh, léitear ar dtús na comhaid ghinte reatha agus cothromaítear an uimhriú de réir iomlánainm na feidhme; faigheann feidhmeanna nua an chéad uimhir shéideantach eile, coinníonn feidhmeanna scriosta a n-uimhir mar áitfháinne trácht nach n-athúsáidtear riamh, agus leanann feidhm atáaisithe den ainm céanna ag úsáid a h-uimhir bhunaidh, rud a chinntíonn comhoiriúnacht phrótacail idir leaganacha le linn scaoilteacha liatha agus athshlánuithe te:

```rust
// NÍ CHUAIGH LE , GINTHE AG hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Maidir le hargóintí feidhme gnó (seachas paraiméadair an fhráma oibre), feidhmíonn na rialacha seo a leanas go huathoibríoch:

- Argóintí gnó nialasacha: seol páigheadh folamh go díreach; ní ghintear aon struchtúr.
- Argóint ghno amháin atá ina struchtúr custaim cheana: athúsáid an struchtúr sin go díreach.
- Paraiméadair ionadais inscáile inscailte, coimeádach nó eanóim, mar aon le feidhmeanna iolparaiméadach, chomhluchtaíonn siad go huathoibríoch struchtúr ionadaithe fiúsaithe sa chomhad a ghintear chun meta-shonraí icode agus nótaí cúlaithe a iompar, rud a dhéanann é suaimhneach paraiméad roghnach a chur leis ar an deireadh níos déanaí gan comhoiriúnacht fhréamhchliaintí sean a bhriseadh.
- Má ghlacann feidhm gnó argóintí mar &str nó &[u8], iompraíonn an struchtúr argóinte a ghníthear páiriméadacha saoil go huathoibríoch agus é ag iompar ó bhuafar an iarratais le déchóideáil gan chópú; déantar tagartha do pharáiméid Option seicseacha tréimhe anuas go huathoibríoch le marcanna luach réamhshocraithe icode.

### Rianáil Inrochtaineachta Cineálacha agus Deimhniú

Tosaíonn an scánóir ó chineálacha comhéadain bhunaidh a nochtann gach bealach agus leanann sé anuas trí argóintí, luachanna ar ais, nithe StreamTx agus earráidí gnó chun struchtúir saincheaptha, enumanna agus ainmneacha cineáil a rianú a dhéantar tagairt dóibh thar mhodúin agus thar an spás oibre:

- Ní ghintear ach cineálacha atá inrochtaine go fíor ón gcomhéadan; ní nochtar struchtúir sonraí príobháideacha inmheánacha don chuid tosaigh.
- Monamorfófaítear struchtúir ghinearálta de réir argóintí cineáil an chomhéadain; réitítear ainmneacha cineáil go trédhearcach.
- Comhchuibhrithear tréithe scipeála agus réamhshocaithe const ag leibhéal an réimse; má tá slonn casta i luach réamhshocraithe nach féidir a mheas ar an taobh statach, tuairiscítear earráid ag an am scáinithe.
- Maidir le cineálacha slánuimhreacha a bhfuil cruinneas iomlán seasca a mbít acu, mapálann --bigint-type ainmneachán sonrúcháin chuig cóideac BigInt chun caillteanas cruinnis ó luachanna snámhphointe dúbailte na brabhsálaí a sheachaint.
- Mura bhfuil na derive icode Encode nó Decode ag cineál saincheaptha inrochtaine, tuairiscíonn an chéim scáinithe earráid le slí cruinn an chomhaid.

### Struchtúr Oibreán JS agus Pas Tríd Nótaíochta

Ag leanúint stíl an chomhchlú stataigh de [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), cuirtear giniúint cód tosaigh i bhfeidhm i Rust glan gan aon spleáchas ar rúnóir Node nó Bun ón óst:

- Coinníonn struchtúir agus teaghlacha a léiriú dlúth mar ailtreacha suímh; ag an am comhchlú, tógtar comhcheanglaitheoirí dúchasacha a úsáidtear go minic amach chuig _e.js agus _d.js comhroinnte; ath-easpórtáiltear cineálacha a bhfuil an comhartha sreinge céanna acu go huathoibríoch chun iad a athúsáid, rud a chuireann scoileadh crainne in ann don bhunaitheoir de réir iarratais.
- Gintear oibiacht thairiseach innéacs-réimse i gcomhshamhla le gach struchtúr, ag tacú le scoráil ailtreacha agus le rochtain ar réimsí bunaithe ar ainm trí thairisigh innéacs, gan aon ualach cuimsiú oibiachta.
- Gintear oibiachtaí tairiseacha slánuimhreacha ainmnithe do enumanna gan lucht; gintear aontais theaghlach idirdhealaithe do enumanna a iompraíonn lucht; nascann enumanna agus struchtúir earráidí gnó go huathoibríoch le déchódóir earráide an ghlaonna comhfhreagrach.
- Importálann gach comhad comhéadain na bunphrimitíve gairim ó ./_.js, agus nascann sé go huathoibríoch ID an fheidhme, an códóir ionchuir, an déchódóir aschuir agus an déchódóir earráide.
- Gineann sé comhthráthach freisin comhaid dearbhaithe iomlána .d.ts, ag úsáid teipil ainmnithe TypeScript chun gach ainm réimsí, cineálacha tairiseacha innéacs réimsí, agus sainmhínithe cásanna enum a chaomhnú.
- Asctarraíonn sé tráchtanna cáipéise ó fhoinsí Rust agus cuireann sé tríothu go huathoibríoch chuig feidhmeanna, paraiméadair, struchtúir, réimsí agus cásanna enum sna comhaid .js agus .d.ts a ghintear.

## Eirgeanamaic an chéadphointe

### Cumraíocht rite

Easpórtálann rithchóras an chéadphointe ./_.js State, StatusError, agus na crocaí cumraíochta comhshaoil seo a leanas:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Socraigh seoladh bun an API nó roicéad roimhe
setBase('/api')

// Roghnach: coigeartaigh teorainn an bhearta (réamhshoc: suas le 64 earra agus 256 KiB in aghaidh an bhearta).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Cláraigh loighic phop-up CAPTCHA asiontrach; gach spreagadh í a chur i ngníomh go neamhspleách gan cumasc
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Cláraigh croca cód stádais domhanda; is féidir an luach ar ais a úsáid chun an clárú a fhuascailt.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Glaocha gnó agus beartú uathoibríoch

Feidhmíonn feidhmeanna a ghintear don chéadphointe ar an mbealach céanna le feidhmeanna asiontracha ginearálta; coinníonn an rithchóras eagarthóireacht foscáite in aghaidh an roicéid agus tacaíonn sé le comharthaí agus ceannairí a chur ar aghaidh trí pharaiméadar roghnach ag an deireadh:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Cumascfar glaocha chuig an roicéad céanna sa chéad chiorcal imeachta go huathoibríoch ina nglaoch amháin PUT trí mhicreathascailtí
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Is féidir réimsí a rochtain trí dhíchóimeáil nó trí thairiseach innéacs struchtúir, gan aon chulaith bhreise
const [uid, name] = user
console.log(uid, name, user[User.name])

// Déantar earráidí gnó láidir-chineálaithe a dhíchódú go huathoibríoch agus ansin iad a chaitheamh
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Incorrect password')
  }
}

// Tugann brú sruthaithe ar thaobh an fhreastalaí ar ais AsyncIterable agus tacaíonn sé le dícheangal gníomhach trí AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Rialacha beartaithe agus seolta díreach:

- Cuirtear glaocha aonair ar an roicéad céanna san eagarthóireacht, agus socraítear micreathascailt ar an gcéad earra chun an t-eagarthóireacht a fholúsú go mór; nuair a shroicheann líon na n-earraí san eagarthóireacht nó méid na mbiteanna códaithe an teorainn, seoltar an beart láithreach.
- Cealaíonn glaocháin athdhéanta a iompraíonn an ceannteideal captcha c, luchtanna asmhótha a sháraíonn tairseach na mbaitheanna aonair, agus glaocháin sruthaithe ar thaobh an fhreastalaí an scuaine bhaithe go huathoibríoch agus déanann siad iarratais neamhspleácha PUT, rud a chuireann cosc ar chanceláil ón taobh tosaigh ar iarratas sruthaithe deireadh gan fhios a chur le glaocháin ghearra sa bhaithe céanna.

## Stóras Teastas Dinimiciúil

Do chásanna TLS agus QUIC il-domhaine, soláthraíonn sé conradh luchtaithe teastas agus stóras gan ghlas aon-choire:

- Oibrithe stórála neamhspleách: ní éilíonn hio_cert_trait::CertLoader teorainn Send, mar sin féadfaidh an sraith íochtarach carnadh naisc atá ar leith don snáithe a choinneáil go díreach; glacann load le SNI roghnach (tugann sé CertScope::Default ar ais nuair nach bhfuil SNI ann) agus tacaíonn sé le scóipeanna Exact agus Wildcard.
- Comhtháthú agus díbhéim comhuaineach: roinntear hio_cert::CertStore trí Rc in aghaidh an choir; comhtháthaítear luchtuithe fuara comhuaineacha don domhan céanna ina aon tógtáil uachair amháin le rialú ama; tacaíonn sé le beartais dhíbhéime S3-FIFO agus LRU, cadhnraíú diúltach le haghaidh toradh folamh agus earráidí, agus glanadh tréimhsiúil ar chúlra.
- Baint sábháilte ó thaobh na himeachta: nuair a aithnítear teastas imithe in éag, seoltar ExpiredCert ina bhfuil méarloirg SHA-256 an teastais duilleoige chuig CertLoader::remove, rud a chuireann cosc ar dhíothú dearmadta teastais nua eisiachta faoi dhaonnuachan comhuaineach.
- Athúsáid idir-phrotacail: gineann an CertStore céanna agus cadhnraíonn sé socrúcháin fhreastalaí TCP agus QUIC trí resolve_tcp agus resolve_quic de réir na liostaí ALPN socraithe, agus curann sé an comhéadan SniResolve i bhfeidhm chun é a chomhtháthú go díreach le lámhach TLS.

## Múchadh grástach agus athshocrú gan bhriseadh

### Comharthaí múchta agus draenáil naisc

Monaraíonn an freastalaí comharthaí briste agus comharthaí cur in ord trí hio_signal::ShutdownFlag (Server::with_shutdown_flag nó an comhéadan Server::with_ctrl_c):

- Ar fheabhas an chomhartha a fháil, stopann sé ó naisc nua a ghlacadh láithreach, agus cuitimíonn sé agus dhúnann sé naisc fhad-mharpthacha neamhghníomhacha; ag an am céanna, seolann sé frámaí GOAWAY chuig naisc ghníomhacha HTTP/2 agus HTTP/3 chun fógra a thabhairt do chliaint go n-aistríonn siad.
- Fanann sé go gcríochnófar iarratais atá i mbun feidhme agus sruthanna gníomhacha go nádúrtha laistigh de bhfuinneog an drain_timeout, ansin aisghabhann sé naisc atá fágtha go grástach agus múchann sé an próiseas nuair a théann an t-am thart.

### Athshocrú Teachta Linux agus Comhtháthú systemd

Ag cur ailtireacht lúbthachta imeachta neamhspleách in aghaidh an choir i Linux mar sprioc, oibríonn hio_restart agus hio_quic_dcid le chéile chun athshocrú teachta gan chailliúint pacáistí a bhaint amach:

- Roinnt tráchta ar leibhéal an chroí agus aistriú TCP: éisteacht gach croí oibreora ar an port trí SO_REUSEPORT; ar Linux, cruthaíonn KernelRouter léarscáil chomhroinnte agus ceanglaíonn BpfProg (BPF_PROG_TYPE_SK_REUSEPORT) léi. A luaithe a bheidh an t-ionchas nua réidh, aistrítear ginearáil active_gen chun nascanna nua a dhíriú chuig an bpróiseas nua, agus aistríonn net.ipv4.tcp_migrate_req nascanna láimhdeachais nach bhfuil gafa ag accept fós.
- Rialóireacht QUIC bunaithe ar DCID: déanann freastalaí QUIC an leagan draíochta, an uimhir ghinearála, agus ID an chroí oibreora a chódú isteach san aithneoid ceangail dhírithe DcidRoute. Le linn fhuinneog uasghráduithe, déanann clár eBPF pacáistí láimhdeachais fathaigh a dhíriú chuig an ngeinearáil nua agus pacáistí sonraí gearrthaigh a iompraíonn an seanginearáil a sheoladh ar ais chuig croí chomhfhreagrach an tseanphróisis, a chomhoibríonn trí HTTP/3 GOAWAY a eisiúint chun aistriú an chliaint a threorú.
- Sreabhadh comhordaithe systemd: úsáideann an aonad seirbhíse mód Type=notify; tuairiscíonn SdNotify stádais Ready, Reloading, agus Stopping do systemd, agus aistríonn sé deascraigh comhad na léarscáile BPF trí shocáil domhain Unix sula ndeirtear le hionchas ársa draenáil.
- Meaisín forbartha agus cúltaca don timpeallacht theoranta: ar macOS nó i dtimpeallachtaí nach bhfuil na sochair CAP_BPF / CAP_NET_ADMIN acu, ísliúnn an córas go huathoibríoch chun an deascraigh éisteachta a aistriú trí shocáil domhain Unix SCM_RIGHTS (handoff_listener) agus críochnaíonn sé draenáil na nascanna i gcomhar le GOAWAY.

## Ag Tógáil an Spáis Oibre Seo

Braitheann na crates ar an rithchlár trí éileamh `path` in éineacht le `version` ón gclár, mar sin caithfidh leagan aistrithe de [hio](https://atomgit.com/net3/hio) a bheith in aice leis an stór seo. Baineann `cargo publish` an `path` de agus coinníonn sé an t-éileamh `version`, mar sin ní athraíonn an leaganlódáil áitiúil an leagan foilsithe.
