# hio_api

Isang pinag-isang framework para sa HTTP (HTTP/1.1, HTTP/2, HTTP/3), dinamikong pag-cache ng sertipiko, at streaming batch processing na binuo sa ibabaw ng hio thread-local async runtime at ng [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) columnar binary codec.

Lahat ng RPC request ay pare-parehong gumagamit ng PUT; ang mga input, output, at business error ay naka-encode lahat gamit ang icode. Sinusuportahan ng isang request ang multiplexed na sabay-sabay na invocation at server-side streaming push, at awtomatikong nabubuo ang isang incremental enum at browser-side calling module sa pamamagitan ng purong convention-based, zero-macro na pag-scan.

## Mga Layunin ng Disenyo

- Pinag-isang multi-protocol server: Default na ibinibigay ang HTTP/1.1, habang ang TLS, HTTP/2 (ganap na in-house na QUIC), at HTTP/3 ay ina-activate ayon sa pangangailangan sa pamamagitan ng mga feature, na naglalantad ng konsistenteng abstraction para sa routing at streaming response.
- Thread-local na arkitekturang lock-free: Minamana ang per-core exclusive event-loop model ng hio; ang mga hot path ay hindi nagpapasok ng cross-core lock, atomic operation, o dynamic-dispatch boxing, at ang middleware chain ay monomorphized sa compile time.
- Pinagsama-samang batch processing at multiplexed streaming: Sinusuportahan ang pag-mount ng magkakahiwalay na middleware sa mga route. Ang sabay-sabay na tawag sa iisang route ay pinagsasama sa isang PUT; sabay-sabay itong isinasagawa ng server at ibinabalik ayon sa pagkakasunod-sunod ng pagkumpleto sa pamamagitan ng malinaw na frame-delimited streaming, habang sinusuportahan din ang tuloy-tuloy na server-side push para sa isang tawag.
- Mekanismo ng write-head barrier: Iini-scan ng code generator ang mga interface signature sa compile time para sa SetCookie o SetHeader at bumubuo ng RpcHandler::writes_head. Ipinagpapaliban ng server ang pag-flush ng response header hanggang sa makumpleto ang lahat ng write-head call, pagkatapos ay pinagsasama ang mga header at ipinagpapatuloy ang streaming output.
- Single-core na lock-free na dinamikong certificate cache: Ilo-load ayon sa pangangailangan batay sa SNI at pinagsasama-sama ang sabay-sabay na request; sinusuportahan ang wildcard sharing at expiry callback. Ang parehong cache instance ay naglalabas ng mga configuration para sa TCP at QUIC server ayon sa ALPN.
- Purong convention-based, zero-macro na code generation: Gumagamit ng Rust syntax parsing para i-scan ang convention directory at mga pampublikong async function, habang unti-unting nagpapanatili ng function enumeration na may mga ID na hindi na muling ginagamit at isang dispatcher; bumubuo rin ito ng on-demand, tree-shakable na JS module at kumpletong type declaration na naaayon sa [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Walang-putol na awtomatikong pag-batch at CAPTCHA retry: Awtomatikong pinapangkat ng browser runtime ang mga microtask bawat route; ang mga server-side streaming call ay ipinapadala nang hiwalay at sumusuporta sa pagkansela. Kapag na-trigger ang isang CAPTCHA status code, hindi pinagsasama-sama ang mga popup—bawat call ay muling sinusubukan nang paisa-isa gamit ang mga credential na ibinabalik sa pamamagitan ng request headers.
- Zero-interruption restart at maayos na shutdown: Nag-i-integrate ng ShutdownFlag signal para sa draining, at nagbibigay ng zero-packet-loss hot-restart flow sa Linux katuwang ang systemd, na sumasaklaw sa TCP migration at kernel-level QUIC routing batay sa DCID encoding.

## Layout ng Module

Ang workspace na ito ay naglalaman lamang ng upper-level RPC suite:

- core (hio_api_core): Ang icode-based na streaming batch-processing kernel, na tumutukoy sa malinaw na response framing, State status codes, Ctx request context at property access, per-batch extractor caching, ang RpcHandler::writes_head write-head barrier, at StreamTx.
- cookie (hio_api_cookie): Device Cookie middleware at DeviceId extractor; ang isang i Cookie ay may fixed-length identifier at petsa ng pag-isyu.
- captcha (hio_api_captcha): Captcha retry credential extractor, na nagde-decode ng unpadded base64url sa c header.
- gen (hio_api_gen / hio-api-gen): isang Rust syntax scanning at code-generation CLI tool na nagpa-parse ng mga argumento gamit ang clap_args at gumagawa ng isang incrementally stable na Func enum, isang server-side dispatcher, mga frontend codec module, at mga type declaration.
- js: ang browser-side runtime na _.js, na nagbibigay ng microtask-based na auto-coalescing batch queue, streaming frame parsing, independent captcha retry, at mga status-code hook.

## Ergonomics ng Backend

### Depinisyon ng Interface na Pure-Convention, Zero-Macro

Alinsunod sa mga directory convention ng [hpc](https://github.com/i18n-site/hpc), ang mga pampublikong submodule sa ilalim ng root ay ini-scan at tumutugma sa mga route group; ang mga pampublikong async function sa loob ng isang submodule ay direktang inilalantad bilang mga interface nang hindi nangangailangan ng procedural-macro annotations sa mga business function.

Halimbawa, ang directory mapping ay ang sumusunod:

- Ang pub mod pub_api sa api/mod.rs ay inilalantad bilang routing module na gen::pub_api
- Ang pub async fn signin sa api/auth.rs ay inilalantad bilang isang interface sa ilalim ng grupong iyon.

Ang mga parameter ay awtomatikong inuuri ayon sa uri sa panahon ng syntax parsing:

- Ang mga framework primitive at handle, kabilang ang &Ctx, SetCookie, SetHeader, at StreamTx, ay hindi kasama sa frontend parameter list.
- Ang mga extractor ay pare-parehong idinedeklara gamit ang Ext, hal. Ext(user): Ext<AuthUser>; ang mga business type ay gumagamit ng buong path, hal. Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, na awtomatikong kinukuha ng server-side context.
- Ang lahat ng natitirang parameter ay inia-assign sa mga argument ng front-end call ayon sa pagkakasunod-sunod ng deklarasyon, at ang buong payload ay ipinapadala bilang icode.

Halimbawa ng business function:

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

// Unary call: alisin ang pangalawang generic parameter kapag hindi kailangan ng custom error type.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Mga custom extractor at strongly-typed na business error.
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

// Write-head interface: minarkahan bilang true sa generated writes_head kapag kasama sa signature ang SetCookie o SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Nagbabalik ng CAPTCHA status code na may opsyonal na challenge payload.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Ang mga business error ay awtomatikong kinokonwer sa strongly-typed na error frame gamit ang ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server-side streaming push: patuloy na ipadala ang mga entry gamit ang StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Kapag nag-disconnect ang client, magbabalik ng error ang send; agad na lumabas at pakawalan ang upstream task.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Mga Extractor at Intra-Batch Caching

Ang mga sabay-sabay na call sa iisang batch ay nagbabahagi ng request context na Ctx. Kapag naipatupad na ng isang custom extractor ang Extract, i-ca-cache ito gamit ang TypeId sa thread-local context sa loob ng batch na iyon, na pumipigil sa maraming sabay-sabay na sub-call na paulit-ulit na mag-query ng login state o database.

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
      // Itigil ang kasalukuyang sub-call nang direktang may framework status code.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Harang sa Pagsulat ng Header at Sabay-sabay na Pagpapatakbo

Ang mga HTTP response header ay dapat ipadala bago ang unang bahagi ng body; kung hindi, hindi na makakapagpadala ang server ng Set-Cookie.

Lumilikha ang code generator ng RpcHandler::writes_head(&self, func_id: u32) -> bool batay sa mga business function signature; binabago ng server ang output mode depende kung ang batch ay naglalaman ng mga write-head call:

- Para sa isang normal na batch na walang write-head interface, agad na inilalabas ng pinakalabas na middleware ang mga HTTP response header pagkatapos isulat ang mga ito; sabay-sabay na isinasagawa ang mga sub-invocation at ibinabalik ang mga frame ayon sa pagkakasunod-sunod ng pagkumpleto.
- Kapag ang batch ay naglalaman ng mga write-head interface, sabay-sabay pa ring inilulunsad ang lahat ng sub-invocation, ngunit ipinagpapaliban ang paglabas ng mga HTTP response header hanggang sa makumpleto ang bawat write-head call; ang mga frame mula sa mga normal na call na mas maagang natapos ay inilalagay sa isang memory buffer. Kapag natapos o maagang lumabas ang huling write-head call, pinagsasama at agad na ipinapadala ang mga response header, inuubos ang buffer, at ipinagpapatuloy ang direktang streaming output.

### Pag-route, Middleware, at Pagsisimula

Gumagamit ang pag-route ng chain-based generic assembly, na sumusuporta sa sabay na pag-iral ng mga plain HTTP route at mga naka-grupong batch-processing route; lahat ng route at middleware ay minomorphize sa compile time nang walang dinamikong dispatch overhead. Ang mga layer ay nakabalot mula loob palabas ayon sa pagkakasunod-sunod ng pagpaparehistro; ang mga huling narehistro na layer ay nasa panlabas na bahagi at unang tumatanggap ng mga request.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Pampublikong grupo: i-mount ang device-identifier Cookie middleware
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Grupo ng Auth: opsyonal na ikabit ang independiyenteng middleware bago pagsamahin sa pangunahing route
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Karaniwang HTTP route.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Pinagsasaluhang panlabas na middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Kailangan eksplusitong buksan ang mga credentials para sa mga cross-origin device cookie
        .with_credential(true)
        // Nangangailangan ang captcha retry header ng eksplusitong allowlisting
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

Ang hio_srv::Server sa ilalim ay nagbibigay ng mga driver-explicit na entry point na Server::on(core, addr) at Server::with_listener(listener); kapag naka-enable ang h3 feature, ang with_alt_svc at serve_h3(app, h3_cfg) ay nagpapayari ang paglilingkod ng HTTP/1.1, HTTP/2, at HTTP/3 sa iisang port nang sabay-sabay, na nagbabahagi ng iisang routing, middleware, at shutdown flag.

### Mga Middleware at Utility ng Request

Kinuha at iniba mula sa [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) at [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) patungo sa thread-local middleware at extractor. Ang mga Device Cookie ay ibinigay ng `hio_api_cookie`, ang pangkalahatang HTTP middleware ay ibinigay ng `hio_srv_mw`, at ang mga credentials ng captcha ay ibinigay ng `hio_api_captcha`:

- CookieI: gumagamit ng isang i cookie na ang halaga nito ay isang sixteen-byte na device identifier na may nakakabit na fixed na apat na letrang issue date; kapag wala o hindi maayos, ang mga random na byte ay ginagawa at idinadala nang base64url-encoded, na may mga attribute na HttpOnly, Secure, Path=/, Partitioned, at maximum na 400-araw na expiry.
- Auto-renewal: kapag ang issue date ay lumampa sa default na ~12-ariwang renewal interval o nasa hinaharap, ang iisang i ay muli ibinibigay na may napapanahon na issue date; walang response header ang isinusulat para sa mga request sa loob ng interval. Ang mga edge proxy ay gumagamit ng unang 22 karakter bilang isang stable na routing key.
- Domain policy: ang default ay CookieDomain::AUTO_TLD, na kinukuha ang trailing public-suffix label mula sa request Host (maaring baguhin sa pamamagitan ng with_tld_level); ang CookieDomain::fixed para sa isang tinukoy na fixed na domain at ang CookieDomain::HOST_ONLY para sa kasalukuyang Host ay suportado rin.
- RealIp: ang mga proxy header ay hindi pinagkakatiwalaan sa default; pagkatapos tumawag sa .trusted(), ang tunay na address ng client ay na-resolve sa priority order na CF-Connecting-IP, X-Real-IP, X-Forwarded-For, na bumabalik sa peer connection address kapag walang header na tumutugma o hindi naka-enable ang trust.
- CaptchaToken: binabasa ang base64url na captcha credential mula sa retry header c at iniax sa context para sa API verification.
- Cors: sinusuportahan ang CorsOrigin::Any, CorsOrigin::Echo, at CorsOrigin::Fixed; awtomatikong hinaharang ang mga OPTIONS preflight request at ibinabalik ang 204; sa default, content-type lamang ang pinapayagan, at idinadagdag ang captcha header sa pamamagitan ng allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: sinusuri ang limitasyon sa haba ng byte ng request body sa yugto ng middleware at ibinabalik ang 413 Payload Too Large kapag nalampasan.
- TraceLog: kapag naka-enable ang kaukulang Info log target, itinatala nito ang method, path, status code, peer address, at tagal sa microsecond ng bawat request.

## Wire Protocol at mga Status Code

### Paggugmang ng Request at Response

Ang request method ay nakatutok sa PUT; ang body ay isang solong icode-encoded na CallLi:

- id_li: isang listahan ng mga call sequence number; ang mga sequence number ay natatangi sa loob ng iisang batch.
- func_li: Listahan ng mga function enum ordinal
- arg_li: Listahan ng mga icode-encoded na byte payload para sa mga kaukulang argument

Ang response ay ibinabalik ang HTTP 200, gamit ang tahasang length-based framing sa loob ng HTTP/1.1 Transfer-Encoding: chunked o sa DATA stream ng HTTP/2 at HTTP/3; ang parsing ay independiyente sa mga transport-layer segmentation boundary:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Sa loob ng iisang batch, ang iba't ibang call_id ay isinusulat pabalik ayon sa aktwal na pagkakasunod-sunod ng pagkumpleto; ang isang server-side streaming endpoint ay naglalabas ng maraming magkakasunod na StreamItem frame para sa iisang call_id, na sinusundan ng isang StreamEnd o error frame. Kapag ang call_id ay 0, ipinapahiwatig nito ang isang batch-level framing error tulad ng pagkabigo sa decode, count overflow, o nalampasan ang limitasyon sa laki.

### Mga Kahulugan ng Status Code

Ang pinagbabatayang representasyon ay gumagamit ng u8 para sa indibidwal na call status; inilalaan ng framework ang mga sumusunod na semantika:

- Ok: Matagumpay ang Unary call; ang payload ay ang icode bytes ng return value
- StreamItem: Isang solong streaming data item; ang payload ay ang icode bytes ng uri ng item
- StreamEnd: Normal na natapos ang streaming; walang laman ang payload
- Err: Error sa business-layer na ibinalik; ang payload ay ang icode bytes ng uri ng error ng endpoint
- Captcha: Kinakailangan ang human verification; opsyonal ang captcha challenge data sa payload
- NeedSignin: Hindi naka-sign in o nag-expire na ang session
- NoPermission: Hindi sapat ang mga pahintulot
- RateLimit: Na-trigger ang rate limit
- MissFunc: Hindi natagpuan o hindi na ginagamit ang function ordinal
- ArgsInvalid: pagkabigo sa pag-decode ng request body, mga input argument, o ng captcha request header.
- BatchLimit: Nalampasan ang limitasyon sa bilang ng call o sa laki ng payload bawat batch
- Internal: Hindi inaasahang internal server error
- MiddlewareErr: Tinanggihan o nabigo ang middleware na isagawa ang operasyon

### Mekanismo ng Pagsubuk muli sa Captcha

Kapag sabay-sabay na pinapagaan ang maraming magkakasabay na sub-call na nag-trigger ng Captcha, hindi pinagsasama ng frontend ang mga captcha prompt; sa halip, hiwalay nitong tinatawag ang user-registered na async captcha function para sa bawat call_id, at pagkatapos ay muling ipinapadala ang isang PUT request na naglalaman ng base64url credential sa HTTP request header na `c` nang direkta sa server.

## Pagbuo ng Code at Unti-unting Ebolusyon

### Pag-scan at mga Argumento ng CLI

Binibigyang-kahulugan ng CLI tool ang mga argumento gamit ang clap_args at ini-scan ang mga pampublikong module at function sa ilalim ng tinukoy na source directory:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Positional argument: path sa source directory ng Rust API (na naglalaman ng mod.rs o lib.rs).
- --rs: Output directory para sa mga nabuong Rust enum, route binding, at dispatcher
- --js: Output directory para sa mga nabuong frontend codec, endpoint function, at type declaration
- --runtime: Import path para sa frontend runtime sa nabuong code; default ay ./_.js
- --icode-pkg: pangalan ng import package para sa icode base runtime sa nabuong code; default ay @i18n.site/icode.
- --bigint-type: ini-mapping ang tinukoy na type alias sa BigInt codec (u64n o i64n); sumusuporta sa mga value na pinaghihiwalay ng kuwit o paulit-ulit na flags.

### Unti-unting Matatag na Enum at Pagbuo ng Argument Struct

Bawat scan ay una nang binabasa ang umiiral nang nabuong file at inaayon ang numbering batay sa buong pangalan ng function; ang mga bagong function ay tumatanggap ng susunod na sequential number, ang mga tinanggal na function ay nananatili ang kanilang number bilang isang comment placeholder na hindi na muling ginagamit, at ang isang ibinalik na function na may parehong pangalan ay patuloy na gumagamit ng orihinal nitong number, upang tiyakin ang protocol compatibility sa pagitan ng mga bersyon sa pagitan ng mga gray release at hot restart:

```rust
// HUWAG I-EDIT, BINUO NG hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Para sa mga argumento ng business function (maliban sa mga framework parameter), awtomatikong nalalapat ang mga sumusunod na tuntunin:

- Walang business argument: direkta nang ipadala ang walang laman na payload; walang bubuuing struct.
- Isang business argument na isa nang custom struct: diretang gamitin muli ang iyon.
- Ang mga single scalar, container, o enum input parameter, pati na rin ang mga multi-parameter function, ay awtomatikong bumubuo ng isang nakatagong input struct sa nabuong file upang dalhin ang icode metadata trailing annotation, na nagpapadali sa pagdaragdag ng mga optional parameter sa dulo sa hinaharap nang hindi nasisira ang compatibility sa mga lumang client.
- Kung tumatanggap ang isang business function ng mga argumento bilang &str o &[u8], awtomatikong may kasamang lifetime parameter ang nabuong argument struct at kumukuha mula sa request buffer gamit ang zero-copy decoding; ang mga magkakasunod na trailing na Option parameter ay awtomatikong nilalagyan ng icode default-value markers.

### Pagsubaybay at Pagpapatunay ng Type Reachability

Nagsisimula ang scanner mula sa mga root interface type na inilalantad ng bawat route at sinusundan pababa sa pamamagitan ng mga argumento, return value, item ng StreamTx, at business error upang masubaybayan ang mga custom struct, enum, at type alias na tinutukoy sa iba't ibang module at sa buong workspace:

- Tanging ang mga type na talagang naaabot mula sa interface ang binubuo; hindi inilalantad sa frontend ang mga panloob na pribadong data structure.
- Ang mga generic struct ay minomonomorphize ayon sa mga type argument ng interface; ang mga type alias ay transparent na nireresolba.
- Ang mga field-level skip at const default attribute ay nagsi-sync; kung ang isang default value ay naglalaman ng kumplikadong expression na hindi maaaring i-evaluate sa static side, inilalabas ang isang scan-time error.
- Para sa mga integer type na nangangailangan ng buong sixty-four-bit na precision, inilalagay ng --bigint-type ang tinukoy na alias sa BigInt codec upang maiwasan ang pagkawala ng precision mula sa browser na double-precision float.
- Kung ang isang naaabot na custom type ay walang icode Encode o Decode derive, inilalabas ng scan phase ang error kasama ang eksaktong file path.

### Istraktura ng JS Artifact at Pagpasa ng Comment

Sumusunod sa static compilation style ng [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), ipinatupad ang frontend code generation sa purong Rust nang walang dependency sa host na Node o Bun runtime:

- Pinapanatili ng mga struct at tuple ang kanilang compact na positional-array representation; sa compile time, inililipat ang mga paulit-ulit na ginagamit na native combinator sa shared na _e.js at _d.js; awtomatikong muling inilalabas ang mga type na may parehong wire signature para sa paggamit muli, na nagbibigay-daan sa tree-shaking ng bundler ayon sa pangangailangan.
- Isang field-index constant object ang binubuo kasabay ng bawat struct, na sumusuporta sa parehong array destructuring at name-based field access sa pamamagitan ng mga index constant, nang walang object-wrapping overhead.
- Ang mga payload-less na enum ay bumubuo ng mga named integer constant object; ang mga payload-carrying na enum ay bumubuo ng mga discriminated tuple union; ang mga business error enum at struct ay awtomatikong iniuugnay sa error decoder ng kaukulang call.
- Ang bawat interface file ay nag-i-import ng mga pangunahing invocation primitive mula sa ./_.js, at awtomatikong iniuugnay ang function ID, input encoder, output decoder, at error decoder.
- Nagbibigay rin ito nang synchronous ng kumpletong .d.ts declaration files, gamit ang TypeScript named tuples upang mapanatili ang lahat ng field name, field-index constant type, at enum variant definition.
- Kinukuha ang mga doc comment mula sa Rust source at awtomatikong ipinapasa ang mga ito sa mga function, parameter, struct, field, at enum variant sa nabuong .js at .d.ts files.

## Ergonomics ng frontend

### Konfigurasyon ng runtime

Ang frontend runtime na ./_.js ay nag-e-export ng State, StatusError, at ng mga sumusunod na environment configuration hook:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Itakda ang API base address o route prefix
setBase('/api')

// Opsyonal: i-adjust ang batch limit (default: hanggang 64 na item at 256 KiB bawat batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Irehistro ang asynchronous na CAPTCHA popup logic; bawat trigger ay mag-i-invoke nito nang hiwalay nang walang paghihilaan
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Irehistro ang isang global status-code hook; ang return value ay maaaring gamitin para mag-unsubscribe.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Mga business call at awtomatikong batching

Ang mga nabuong frontend function ay kumikilos nang katulad ng mga regular na async function; pinapanatili ng runtime ang isang pending queue bawat route at sinusuportahan ang pagpasa ng signal at headers sa pamamagitan ng isang opsyonal na trailing parameter:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Ang mga call sa parehong route sa loob ng iisang event loop ay awtomatikong pagsasamahin sa isang solong PUT sa pamamagitan ng mga microtask
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Maaaring ma-access ang mga field sa pamamagitan ng destructuring o struct-index constant, nang walang karagdagang wrapper object
const [uid, name] = user
console.log(uid, name, user[User.name])

// Ang mga strongly typed na business error ay awtomatikong nade-decode at pagkatapos ay inihahagis
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Maling password')
  }
}

// Ang mga server-side streaming push ay nagre-return ng AsyncIterable at sumusuporta sa aktibong pagkansela sa pamamagitan ng AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Mga tuntunin para sa batching at direct-send:

- Ang mga unary call sa parehong route ay inilalagay sa queue, at isang microtask ang isinuschedule sa unang item para i-flush ang buong queue nang maramihan; kapag umabot na sa limitasyon ang bilang ng mga item sa queue o ang encoded byte count, agad na ipinapadala ang batch.
- Ang mga retry call na may captcha header c, mga payload na lumalampas sa single-batch byte threshold, at mga server-side streaming call ay awtomatikong lumalagpas sa batch queue at nag-iisyu ng magkakahiwalay na PUT request, upang maiwasan na ang pagkansela ng isang streaming request sa frontend ay hindi sinasadyang maputol ang mga maikling call sa parehong batch.

## Dinamikong Certificate Cache

Para sa mga multi-domain na TLS at QUIC na senaryo, nagbibigay ito ng isang certificate-loading contract at isang single-core na lock-free cache:

- Decoupled na storage adaptation: hindi nangangailangan ang hio_cert_trait::CertLoader ng Send bound, kaya maaaring direktang hawakan ng underlying layer ang isang thread-local na connection pool; tumatanggap ang load ng opsyonal na SNI (nagbabalik ng CertScope::Default kapag walang SNI) at sumusuporta sa mga scope na Exact at Wildcard.
- Concurrent coalescing at eviction: ang hio_cert::CertStore ay ibinabahagi sa pamamagitan ng isang per-core na Rc; ang sabay-sabay na cold load para sa parehong domain ay pinagsasama sa isang upstream fetch na may kontrol sa timeout; sumusuporta ito sa mga eviction policy na S3-FIFO at LRU, negatibong caching para sa mga walang laman na resulta at error, at pana-panahong background cleanup.
- Pag-almis na ligtas sa expiry: kapag natukoy ang isang expired na certificate, isang ExpiredCert na naglalaman ng SHA-256 fingerprint ng leaf certificate ang ipinapasa sa CertLoader::remove, upang maiwasan ang aksidenteng pagbura ng isang bagong-isyung certificate sa ilalim ng concurrent renewal.
- Cross-protocol na muling paggamit: ang parehong CertStore ay bumubuo at nagca-cache ng mga server configuration para sa TCP at QUIC sa pamamagitan ng resolve_tcp at resolve_quic ayon sa mga naka-configure na ALPN list, at ipinapatupad ang SniResolve interface para sa direktang integrasyon sa TLS handshake.

## Maayos na pag-shutdown at mga restart na walang interruksyon

### Mga signal sa pag-shutdown at pag-drain ng koneksyon

Binabantayan ng server ang mga interrupt at termination signal sa pamamagitan ng hio_signal::ShutdownFlag (Server::with_shutdown_flag o ang façade na Server::with_ctrl_c):

- Pagkatanggap ng signal, agad na itigil ang pagtanggap ng mga bagong koneksyon, gisingin at isara ang mga idle na long-lived na koneksyon; kasabay nito, magpadala ng mga GOAWAY frame sa mga aktibong HTTP/2 at HTTP/3 na koneksyon upang ipaalam sa mga client na lumipat.
- Hintayin na matapos nang natural ang mga in-flight na request at aktibong stream sa loob ng drain_timeout window, pagkatapos ay maayos na bawiin ang mga natitirang koneksyon at tapusin ang proseso kapag lumipas na ang timeout.

### Linux Hot Restart at Integrasyon sa systemd

Para sa isang Linux na per-core na independent na event-loop architecture, ang hio_restart at hio_quic_dcid ay magkatutulungan upang makamit ang zero-packet-loss na hot restart:

- Pagkahati ng trapiko sa antas ng kernel at paglipat ng TCP: bawat worker core ay nakikinig sa port sa pamamagitan ng SO_REUSEPORT; sa Linux, lumilikha ang KernelRouter ng isang shared map at nakakakabit ng isang BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Kapag handa na ang bagong instance, inililipat ang active_gen generation upang i-route ang mga bagong koneksyon sa bagong proseso, habang inililipat naman ng net.ipv4.tcp_migrate_req ang mga handshake connection na hindi pa nakukuha ng accept.
- Pag-route ng QUIC batay sa DCID: ini-encode ng QUIC server ang magic version, generation number, at worker core ID sa destination connection identifier na DcidRoute. Sa panahon ng upgrade window, ini-route ng eBPF program ang mga long-header handshake packet sa bagong generation, at ibinabalik ang mga short-header data packet na may lumang generation sa kaukulang core ng lumang proseso, na nakikipagtulungan sa pamamagitan ng pag-isyu ng HTTP/3 GOAWAY upang gabayan ang paglipat ng client.
- Daloy ng koordinasyon ng systemd: gumagamit ang service unit ng Type=notify mode; iniuulat ng SdNotify ang mga estado ng Ready, Reloading, at Stopping sa systemd, at ipinapasa ang BPF map file descriptor sa pamamagitan ng isang Unix domain socket bago pa upang ipaalam sa lumang instance na tapusin ang mga koneksyon.
- Fallback para sa development machine at limitadong environment: sa macOS o sa mga environment na walang mga pribilehiyong CAP_BPF / CAP_NET_ADMIN, awtomatikong bumababa ang sistema sa pagpasa ng listening file descriptor sa pamamagitan ng Unix domain socket SCM_RIGHTS (handoff_listener) at tatapos ang pag-drain ng koneksyon kasabay ng GOAWAY.

## Pagbuo ng Workspace na Ito

Nakadepende ang mga crate sa runtime sa pamamagitan ng isang `path` requirement na katabi ng isang registry `version`, kaya kailangang nasa tabi ng repository na ito ang isang checkout ng [hio](https://atomgit.com/net3/hio). Tinatanggal ng `cargo publish` ang path at pinapanatili ang version requirement, kaya hindi binabago ng lokal na layout ang release.
