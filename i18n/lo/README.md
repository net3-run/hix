# hio_api

ເຟີມເວກ HTTP ສະເໜ່ (HTTP/1.1, HTTP/2, HTTP/3), cache ສີນທໍແບບ dynamic ແລະ ການປັບຮຽງ batch ແບບ streaming ທີ່ພື້ນຖານເທິ runtime ແບບ thread-local async ຂອງ hio ແລະ codec ບັນທຶກ binary ລຳແໜ່ງຂອງ [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

ການກ່າວຂໍ RPC ສະເໜ່ໃຊ້ PUT, ສິ່ງປ້ອນ, ສິ່ງອອກ ແລະ ຄວາມຜິດພາດທາງທຸລະກິດ ທັງໝົດແຜງດ້ວຍ icode, ການກ່າວຂໍດຶ່ງໃຫ້ການເອີ້ນຂະໜານຫຼາຍເສດ ແລະ streaming push ຈາກ server, ແລະ ຜ່ານການ scan ແບບ convention ເສີຣໄຣ macro ເພື່ອສ້າງ enum ແບບ incremental ແລະ module ການເອີ້ນຝັ່ງ browser ອັດຕະໂນມັດ.

## ການຫຼັງແມ່ນການ

- ສະເໜ່ server ຫຼາຍ protocol: ງ່າຍກຳນົດ HTTP/1.1 ເປັນ default, ເປີດ TLS, HTTP/2 ແລະ QUIC ທີ່ພັດທະນາເອງ, HTTP/3 ໄດ້ຕາມ feature ທີ່ຕ້ອງການ, ລວມ routing ແລະ streaming response abstraction ທີ່ສະເໜ່ກັນຝັ່ງນອກ.
- ພື້ນຖານ thread-local ເສີຣໄຣ lock: ໃຊ້ແບບ event loop ຕໍ່ core ຂອງ hio, hot path ບໍ່ນຳ lock ລະຫວ່າງ core, atomic ops ແລະ dynamic dispatch boxing ລົງ, middleware chain ຖືກ monomorphize ໃນ compile.
- ການປັບຮຽງ batch ແບບ group ແລະ streaming ຫຼາຍເສດ: ຮອງຮັບການຕິດ middleware ແບບ independent ເທິ route, ການເອີ້ນຂະໜານໃນ route ດຶ່ງຈ່ອງເປັນ PUT ລາຍ ແລ້ວສົ່ງ, server ຕັ້ງປະຕິບັດຂະໜານ ແລະ ຂຽນກັບແບບ streaming ທີ່ມີ explicit framing ຕາມລຳດັບສຳເລັດ, ພ້ອມທັງຮອງຮັບ streaming push ຈາກ server ໃນການເອີ້ນດຶ່ງ.
- ເຄືອຂ່າຍ write-head barrier: code generator scan interface signature ໃນ compile ເພື່ອກວດວ່າມີ SetCookie ຫຼື SetHeader ຫຼືບໍ່ ແລ້ວ generate RpcHandler::writes_head, server ຊົ່ວຖອຍການ flush response headers ຫວ່າງການເອີ້ນ write-head ທັງໝົດສຳເລັດ, ເມື່ອທຸກຢ່າງພ້ອມແລ້ວຈຶ່ງສົ່ງ headers ລວມກັນ ແລະ ປັບ streaming output ອີກຄັ້ງ.
- cache ສີນທໍ dynamic ແບບ lock-free ຕໍ່ core: ລົງໂຫຼດຕາມ SNI ເມື່ອຕ້ອງການ ແລະ ລວມ parallel requests, ຮອງຮັບ wildcard sharing ແລະ callback ເມື່ອອາຍຸໝົດ, cache instance ດຶ່ງອອກ TCP ແລະ QUIC server configs ແຍກກັນຕາມ ALPN.
- ການ generate code ແບບ convention ເສີຣໄຣ macro: ໃຊ້ Rust syntax parsing ເພື່ອ scan directories ແບບ convention ແລະ public async functions, ມັດຕິການ enum ແລະ dispatcher ຂອງ function ແບບ incremental ທີ່ number ບໍ່ຊ້ຳຄືນ, ແລະ ຕາມ [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) generate JS modules ແບບ on-demand tree-shaking ແລະ type declarations ທັງໝົດ.
- ການລວມ batch ອັດຕະໂນມັດໂດຍບໍ່ຮູ້ສຶກ ແລະ ການລ່ວງຫຼຽງ captcha: browser runtime ໃຫ້ microtask auto-batch-merge ຕາມ route, server streaming calls ສົ່ງໂດດດ່າງ ແລະ ຮອງຮັບ cancel; ເມື່ອເກີດ captcha status code ບໍ່ລວມ popup, ສົ່ງຄືນແຕ່ລະດັ່ງ ແລ້ວດຶດ credential ກັບມາຜ່ານ request headers.
- ການລ່ວງຂຶ້ນໂດຍບໍ່ຖຸກຕັດ ແລະ ການປິດແບບມ່ວນ: ນຳ ShutdownFlag signal ເພື່ອ drain ການປິດ, ສຳລັບ Linux ມີ zero-packet-loss hot restart flow ພ້ອມ systemd, ວັບ TCP migration ແລະ DCID-encoded QUIC kernel routing.

## ການແບ່ງ modules

ຕົວຈັດ api ຮັກສາພຽງແຕ່ RPC suite ທ້າງເທິ:

- core (hio_api_core): ກາງຫຼັກການປັບຮຽງ batch ແບບ streaming ທີ່ພື້ນຖານ icode, ກຳນົດ explicit response framing, State codes, Ctx request context ແລະ property reading, same-batch extractor cache, RpcHandler::writes_head write-head barrier ແລະ StreamTx.
- cookie (hio_api_cookie): middleware ຂອງ Device Cookie ແລະ DeviceId extractor, Cookie i ທຶ່ງໃຊ້ single ເກັບ fixed-length identifier ແລະ issue date.
- captcha (hio_api_captcha): extractor ຂອງ credential ສຳລັບການລ່ວງຫຼຽງ captcha, ແຍກ unfpadded base64url ໃນ c header.
- gen (hio_api_gen / hio-api-gen): CLI tool ສຳລັບ Rust syntax scanning ແລະ code generation, ໃຊ້ clap_args ເພື່ອ parse args, ອອກ incremental stable Func enum, server dispatcher, frontend codec modules ແລະ type declarations.
- js: browser-side runtime _.js, ອອກ microtask auto-batch-merge queue, streaming frame parsing, independent captcha retry ແລະ status code hooks.

## ສອດຄ່ອງກັບການອອກແບບທີ່ສະດວກສະບາຍຂອງຜູ້ໃຊ້ໃນສ່ວນຫຼັງບານ

### ການກຳນົດ interface ແບບ convention ເສີຣໄຣ macro

ຂຶ້ນກັບ directory convention ຂອງ [hpc](https://github.com/i18n-site/hpc), ການ scan public submodules ໃນ root directory ຈະກົງກັບ route groups, public async functions ໃນ submodules ເປີດເປັນ interfaces ໂດຍກົງ, ບໍ່ຕ້ອງປ້ອນ procedural macros ເທິ business functions.

ເຊັ່ນ directory mapping ດັ່ງນີ້:

- pub mod pub_api ໃນ api/mod.rs ເປີດເປັນ route module gen::pub_api
- pub async fn signin ໃນ api/auth.rs ເປີດເປັນ interface ໃນ group ດັ່ງກ່າວ

Params ຖືກແຍກອັດຕະໂນມັດຕາມ type ໃນໄລຍະ syntax parsing:

- Framework primitives ແລະ handles, ລວມ &Ctx, SetCookie, SetHeader ແລະ StreamTx, ບໍ່ຮວມໃນ frontend param list.
- Extractors ສະເໜ່ປາກປ້ຳຜ່ານ Ext, ເຊັ່ນ Ext(user): Ext<AuthUser>; business types ຂຽນ full path, ເຊັ່ນ Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, ຖືກ auto-extract ຈາກ server context.
- ທຸກ params ອື່ນ mapping ເປັນ frontend call args ຕາມ order ທີ່ປາກປ້ຳ, ແປ້ນສົ່ງເປັນ icode codec ທັງໝົດ.

ຕົວຢ່າງການຂຽນ business function:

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

// ເອກະພາກ call: ບໍ່ຕ້ອງສ້າງ error type ຕົວເອງ ຈຶ່ງ skip ກຳລັດ 2 ສຳລັບ generic
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Custom extractor ແລະ strong-typed business error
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

// Write response header interface: ເມື່ອ signature ມີ SetCookie ຫຼື SetHeader, ໃນ generated code ກຳນົດ writes_head ເປັນ true
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // ດຶດ captcha status code ພ້ອມ optional challenge payload
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Business error ທີ່ໃຊ້ ? ຈະ auto-convert ເປັນ strong-typed error frame
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server streaming push: ສົ່ງ items ຕໍ່ເນື່ອງຜ່ານ StreamTx
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // ເມື່ອ client disconnect, send ຈະຕອບ error, ສິ້ນສຸດທັນທີ ແລະ ວ່າງ upstream task
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Extractors ແລະ same-batch cache

Parallel calls ໃນ batch ດຶ່ງຮ່ວມ request context Ctx, custom extractors ທີ່ implement Extract ເຮັດ, ທີ່ cache ຕາມ TypeId ໃນ thread-local context ໃນ batch ດຶ່ງ, ເພື່ອຫຼີກເວັ້ນ parallel sub-calls ແອກຄຳ query login state ຫຼື database ຊ້ຳ.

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
      // ຕັດ sub-call ທີ່ກຳລັງສືບຕໍ່ໂດຍກົງຜ່ານ framework status code
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Write-head barrier ແລະ concurrent execution

HTTP response headers ຕ້ອງສົ່ງກ່ອນ response body chunk ດັ່ງສຸດທ້າຍ, ບັ້ງ server ຈະບໍ່ສາມາດສົ່ງ Set-Cookie ອີກ.

Code generator generate RpcHandler::writes_head(&self, func_id: u32) -> bool ຕາມ business function signature, server ປ່ຽນ output mode ຕາມວ່າ batch ມີ write-head calls ຫຼືບໍ່:

- Batch ທີ່ບໍ່ມີ write-head interfaces, outer middleware ສິ້ນການຂຽນ headers ແລ້ວ flush HTTP response headers ທັນທີ, sub-calls ກຳນົດ parallel ແລະ ຂຽນກັບ frames ຕາມລຳດັບສຳເລັດ.
- ເມື່ອ batch ລວມມີ write-head interface, sub-call ທັງໝົດຍັງເລີ່ມເຮັດພ້ອມກັນໃນຂະໜາດເທື່ອດຽວ, ແຕ່ຈະຖະຫວາການ flush HTTP response header ຈົນເປັນແຖວສູດທ້າຍຂອງ write-head interface ທັງໝົດໄດ້ສຳເລັດ; frame ຂອງ sub-call ທຳມະດາທີ່ສຳເລັດກ່ອນຈະຖືກບັນທຶກຢູ່ memory buffer, ເມື່ອ write-head interface ທ້າຍສູດສຳເລັດ ຫຼື ວ່າງອອກກ່ອນ ຈະ merge response header ແລະ ສົ່ງ header ທັນທີ, ຈາກນັ້ນ drain buffer ແລະ ກຳນົດຝຸ່ນສູ່ pass-through streaming output.

### ການ route, middleware ແລະ ການ start

Route ໃຊ້ chain-based generic assembly, ສະໜັບສະໜູນ HTTP route ທຳມະດາ ແລະ grouped batch route ຢູ່ພ້ອມກັນ; route ແລະ middleware ທັງໝົດຖືກ monomorphized ທັງໝົດໃນ compile-time, ບໍ່ມີ dynamic dispatch overhead. Layer ຖືກ wrap ຈາກຂ້າງໃນໄປຂ້າງນອກຕາມ order ຂອງ registration, layer ທີ່ register ທ້າຍຈະຢູ່ຂ້າງນອກ ແລະ ເຮັບ request ກ່ອນສຸດ.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Public group: ໂຈດ device identifier Cookie middleware
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Auth group: ສາມາດ attach middleware ແຍກອອກ ແລ້ວ merge ເຂາງ main route ໄດ້
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // HTTP route ທຳມະດາ
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // middleware ຮ່ວມຂັ້ນນອກ
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Device Cookie cross-origin ຕ້ອງ enable credentials ເປັນ explicit
        .with_credential(true)
        // Captcha retry header ຕ້ອງ allow ເປັນ explicit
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

hio_srv::Server ລະດັບດ້ານລູ່ມ offer explicit driver entry point Server::on(core, addr) ແລະ Server::with_listener(listener); ເມື່ອ enable h3 feature, ສາມາດໃຊ້ with_alt_svc ແລະ serve_h3(app, h3_cfg) ຫານ HTTP/1.1, HTTP/2 ແລະ HTTP/3 ກ່ອນດຽວໃນ port ເດີຍກັນ, ກ່ອນ route, middleware ແລະ shutdown flag ທຳແຕ່ຫົວ.

### Middleware ແລະ ອຸປະກອນ request

ຮຽນຈາກ [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) ແລະ [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) ເພື່ອ distill ເປັນ thread-local middleware ແລະ extractor. Device Cookie ແມ່ນເຊິ່ງຈາກ `hio_api_cookie`, ງໂມນ HTTP middleware ແມ່ນເຊິ່ງຈາກ `hio_srv_mw`, captcha credentials ແມ່ນເຊິ່ງຈາກ `hio_api_captcha`:

- CookieI: ໃຊ້ i Cookie ເທື່ອດຽວ, ຄ່າແມ່ນ 16-byte device identifier ພ້ອມ 4-char fixed-length issue date; ເມື່ອຂາດ ຫຼື ບໍ່ຖືກຕ້ອງ ຈະ generate random bytes ແລະ encode ເປັນ base64url ສົ່ງ, attributes ແມ່ນ HttpOnly, Secure, Path=/, Partitioned, validity ເປັນ 400 ມື້.
- Auto-renewal: issue date ຈຶ່ງ default 12-day renewal interval, ຫຼື ຢູ່ໃນ future, ຈະ re-issue i ເດີຍກັນ ແລະ update issue date; request ໃນ interval ບໍ່ write response header. Edge proxy ໃຊ້ 22 chars ທ້າຍກ່ອນ ເປັນ stable routing key.
- Domain policy: default ໃຊ້ CookieDomain::AUTO_TLD ເພື່ອ extract ຕົວທ້າຍ TLD ຈາກ request Host (ສາມາດ adjust ຈຳນວນ labels ຜ່ານ with_tld_level), ຍັງສະໜັບສະໜູນ CookieDomain::fixed ເພື່ອ specify fixed domain ຫຼື CookieDomain::HOST_ONLY ເພື່ອ apply ໃນ Host ດຽວ.
- RealIp: default ບໍ່ trust proxy request headers, ຫລັງຈາກກະຕິ້ງ .trusted() ຈະ parse client real address ຕາມ priority ຂອງ CF-Connecting-IP, X-Real-IP, X-Forwarded-For, ເມື່ອບໍ່ match ຫຼື ບໍ່ enable trust ຈະ fall back ສູ່ connection peer address.
- CaptchaToken: ຈຶ່ງ retry request header c ລັບ base64url captcha credentials ແລະ inject ເຂາງ context, ເພື່ອໃຫ້ interface verify.
- Cors: ສະໜັບສະໜູນ CorsOrigin::Any, CorsOrigin::Echo ແລະ CorsOrigin::Fixed, auto intercept OPTIONS preflight ກັບ 204; default ໃຫ້ content-type ດຽວ, captcha header ຖືກ append ຜ່ານ allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: ກວດ body byte length limit ໃນ middleware phase, ເມື່ອເກີນຈະ return 413 Payload Too Large.
- TraceLog: ເມື່ອ enable corresponding Info log target ຈະ log method, path, status code, peer address ແລະ microsecond duration ຂອງ request ແຕ່ລະຄັ້ງ.

## Wire protocol ແລະ status code

### Request ແລະ response framing

Request method ຖືກ fixed ເປັນ PUT, request body ເປັນ icode-encoded CallLi ເທື່ອດຽວ:

- id_li: list ຂອງ call sequence numbers, sequence numbers ບໍ່ duplicate ໃນ batch ດຽວກັນ
- func_li: list ຂອງ function enum numbers
- arg_li: list ຂອງ icode-encoded bytes ຂອງ corresponding arguments

Response ກັບ HTTP 200, ໃນ HTTP/1.1 Transfer-Encoding: chunked ຫຼື HTTP/2, HTTP/3 DATA stream ໃນ internal ໃຊ້ explicit length framing, parsing ເປັນ independent ຈາກ transport layer chunk boundaries:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

ໃນ batch ດຽວກັນ, call_id ທີ່ແຕກຕ່າງກັນຈະ write back ຕາມ actual completion order; server streaming interface ຈະ send multiple StreamItem frames ສູ່ call_id ດຽວກັນ, ຕາມນັ້ນ send StreamEnd ຫຼື error frame. ເມື່ອ call_id ເປັນ 0, ໝາຍເຖິງ batch-level framework error ເຊັ່ນ batch decode failure, quantity ຫຼື size limit exceeded.

### ກຳນົດ code ເສີມສະຖານະ

ລະດັບດ້ານລູ່ມໃຊ້ u8 ເພື່ອ represent single call status, framework reserve ສຳລັບ following semantics:

- Ok: unary call ສຳເລັດ, payload ເປັນ icode bytes ຂອງ return value
- StreamItem: streaming push single item, payload ເປັນ icode bytes ຂອງ item type
- StreamEnd: streaming push ສຳເລັດປົກກະຕິ, payload ເປັນ empty
- Err: business layer return error, payload ເປັນ icode bytes ຂອງ interface error type
- Captcha: ຕ້ອງ human-machine verification, payload ເປັນ optional captcha challenge data
- NeedSignin: ບໍ່ login ຫຼື login state invalid
- NoPermission: ບໍ່ພຽງພໍ permissions
- RateLimit: ເກີນ rate limit
- MissFunc: function number ບໍ່ມີ ຫຼື ຖືກ deprecated
- ArgsInvalid: request body, arguments ຫຼື captcha request header decode failure
- BatchLimit: single batch call count ຫຼື payload size ເກີນ limit
- Internal: ຄວາມຜິດພາດພາຍໃນທີ່ບໍ່ຄາດຄິດຂອງ server
- MiddlewareErr: middleware reject ຫຼື execution failure

### ກົນໄກ retry captcha

ເມື່ອ multiple concurrent sub-calls ກະຕຸ້ນ Captcha ກ່ອນດຽວ, frontend ບໍ່ merge captcha popup, ແຕ່ trigger user-registered async captcha function ຕາມ call_id ແຕ່ລະຄັ້ງແຍກກັນ, ຫລັງຈາກໄດ້ credentials ຈະ send PUT request ເທື່ອດຽວ ແລະ carry base64url credentials ຜ່ານ HTTP request header c ທັນໄປ server.

## Code generation ແລະ incremental evolution

### Scan ແລະ command parameters

CLI tool ເຊິ່ງຈາກ clap_args ໃນ parsing parameters, scan public modules ແລະ functions ໃນ specified source directory:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Positional argument: Rust API source directory path (including mod.rs ຫຼື lib.rs)
- --rs: output directory ສຳລັບ generated Rust enums, route bindings ແລະ dispatcher
- --js: ຕີດຕັ້ງ output directory ສຳລັບ code encoder/decoder, ຟັງຊັນ interface ແລະ ຄຳນິຍາມແຮງ ທີ່ generate ໃຫ້ front-end
- --runtime: ເສັ້ນທາງ (path) ທີ່ import front-end runtime ໃນ code ທີ່ generate, ຄ່າເດີມ ແມ່ນ ./_.js
- --icode-pkg: ຊື່ package ຂອງ base runtime icode ທີ່ import ໃນ code ທີ່ generate, ຄ່າເດີມ ແມ່ນ @i18n.site/icode
- --bigint-type: ຮັບ type alias ທີ່ໄວ້ ແລ້ວ map ເປັນ BigInt encoding/decoding (u64n ຫຼື i64n), ຮັບການເຂົ້າແບບ comma-separated ຫຼື ຟອງເຂົ້າຫຼາຍຄັ້ງ

### ການ generate enum ແບບ incremental ທີ່ stable ແລະ input parameter struct

ແຕ່ລະຄັ້ງ scan ຈະດຶງ file ທີ່ generate ລ່າງໜ້າ ກ່ອນ, ແລ້ວ align ເລກທີ່ມີຢູ່ແລ້ວຕາມ function full name; function ໃໝ່ຈະມີເລກຕໍ່ໄປ, function ທີ່ລາກອອກຈະຍັງຄ້າຍເລກໄວ້ເປັນ comment ແລະ ບໍ່ໃຊ້ຄືນ, ຖ້າມາໄປຫຼັງມາ restore function ຊື່ດຽວກັນ ຈະໃຊ້ເລກເດີມຕໍ່, ເພື່ອຮັບປະກັນ protocol ສອດຄ່ອງລະຫວ່າງ version ໃນຂະນະ gray release ແລະ hot restart:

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

ສຳລັບ input parameter ຂອງ business function ທີ່ເປັນອື່ນໆນອກຈາກ framework parameters, ຈະປະຕິບັດຕາມກຳລັງຕົວດັ່ງນີ້:

- ເມື່ອບໍ່ມີ business parameters ຈະ send ໃຫ້ payload ໜີ້ງ ໂດຍບໍ່ generate struct ເພີ່ມ.
- ເມື່ອ business parameter ທີ່ເປັນມີພຽງຕົວດຽວ ແລະ ເປັນ custom struct ແລ້ວ ຈະໃຊ້ struct ດັ່ງກ່າວຕັງໂດຍກົງ.
- Input parameter ທີ່ເປັນ scalar, container ຫຼື enum ທີ່ມີພຽງຕົວດຽວ, ບໍ່ວ່າ function ທີ່ມີຫຼາຍ parameters, ຈະ auto-synthesize hidden input struct ໃນ file ທີ່ generate, ເພື່ອໃຫ້ມີ icode metadata trailing annotation, ເພື່ອໃຫ້ເພີ່ມ optional parameters ແຍກຫຼັງໂດຍບໍ່ເຮັດໃຫ້ old clients ບໍ່ສອດຄ່ອງ.
- ຖ້າ business function ຮັບ parameters ເປັນ &str ຫຼື &[u8], input struct ທີ່ generate ຈະມີ lifetime parameter ອັດຕະໂນມັດ ແລະ ເອົາຂໍ້ມູນ decode ຈາກ request buffer ເປັນ zero-copy; Option parameters ທີ່ຢູ່ທ້າຍຕໍ່ເນື່ອງຈະມີ icode default value marker ອັດຕະໂນມັດ.

### ການ trace ແລະ ກວດສອບ type reachability

Scanner ຈະເລີ່ມຈາກ root types ທີ່ routes ຕ່າງໆ expose, ຕິດຕາມ input parameters, return values, StreamTx entries ແລະ business errors ເພື່ອ trace custom structs, enums ແລະ type aliases ທີ່ cross-module ແລະ workspace references:

- Generate ອາຍແຮງທີ່ interface ສາມາດ reach ຕົວຈິງພຽງເທົ່ານັ້ນ, private data structures ພາຍໃນຈະບໍ່ expose ໃຫ້ front-end.
- Generic structs ຈະ monomorphize ຕາມ actual type parameters ຂອງ interface; type aliases ຈະ auto-transparency map.
- Sync field-level skip ແລະ constant default attributes; ຖ້າ default value ມີ complex expressions ທີ່ບໍ່ສາມາດ evaluate ໄດ້ໃນ static side, ຈະເກີດ error ໃນ stage ທີ່ scan.
- ສຳລັບ integer types ທີ່ຕ້ອງການ 64-bit ຄວາມລະອຽດເຕັມ, ຮັບການໃຊ້ --bigint-type ເພື່ອ map alias ທີ່ໄວ້ ເປັນ BigInt encoding/decoding, ເພື່ອຫຼີກເວັ້ນ browser double-precision floating point ສູນເສຍຄວາມລະອຽດ.
- ຖ້າ reachable custom types ບໍ່ມີ icode Encode ຫຼື Decode derive, ໃນ stage scan ຈະ direct locate ເຖິງ file path ແລະ ສະແດງ error.

### ໂຄງສ້າງ JS output ແລະ ການຜ່ານ comment ຕໍ່

ຄຳນຶ້ງຕາມ [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) ສຳລັບ static compilation style, ໃຊ້ pure Rust ເພື່ອ generate front-end code, ບໍ່ຕ້ອງການ host Node ຫຼື Bun runtime dependency:

- Structs ແລະ tuples ຍັງໃຊ້ compact positional array expression, ໃນ compile time ຈະ extract native combinators ທີ່ໃຊ້ຊ້ວນ ບາງຄ້າງໄປ share _e.js ແລະ _d.js, same-line signature types ຈະ auto re-export ເພື່ອໃຊ້ຊ້ອນ, ຮ່ວມກັບ bundler tree-shaking ຕາມຕ້ອງການ.
- Generate field index constant objects ສຳລັບ structs ກ່ວກັນ, ຮັບການ array destructuring ແລະ field access ດ້ວຍ index constants ໂດຍບໍ່ມີ overhead ຂອງ object wrapper.
- Enum ທີ່ບໍ່ມີ payload ຈະ generate named integer constant objects, enum ທີ່ມີ payload ຈະ generate discriminated tuple union, business error enums ແລະ structs ຈະ auto-bind ກັບ error decoder ຂອງ call ທີ່ກ່ຽວຂ້ອງ.
- ແຕ່ລະ interface file ຈະ import base call primitives ຈາກ ./_.js, auto-bind function numbers, input encoder, output decoder ແລະ error decoder.
- ພ້ອມກັນ output full .d.ts declaration files, ໃຊ້ TypeScript named tuples ເພື່ອຮັກສາ field names ເທັມ, field index constant types ແລະ enum variant definitions.
- Extract doc comments ຈາກ Rust source code, auto pass-through ໄປ function, parameters, structs, fields ແລະ enum variants ໃນ .js ແລະ .d.ts ທີ່ generate.

## ຄວາມສະດວກໃຊ້ front-end

### ການຕັ້ງຄ່າ runtime

Front-end runtime ./_.js export State, StatusError ແລະ environment configuration hooks ດັ່ງນີ້:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// ຕັ້ງ base address ຫຼື route prefix ຂອງ interface
setBase('/api')

// Optional: ແກ້ batch limit (default ປະມານ batch ສູງສຸດ 64 entries, 256 KiB)
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Register async captcha popup logic, ແຕ່ລະ trigger ຈະ call ໂດດດ່ຽວ, ບໍ່ merge ກັນ
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Register global status code hook, ຄ່າທີ່ return ໃຊ້ໄດ້ສຳລັບ cancel subscription
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Business calls ແລະ auto batching

Front-end functions ທີ່ generate ມີໂຣນູນກຸມກັບ async functions ໂດຍປົກກະຕິ, runtime ຈະ maintain pending queue ຕາມ route, ແລະ ຮັບການ pass signal ແລະ headers ດ້ວຍ optional parameter ທ້າຍ:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Calls ໃນ same event loop ໄປ same route ຈະ auto-merge ຜ່ານ microtask ເປັນ single PUT
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// ສາມາດ access fields ດ້ວຍ destructuring ຫຼື struct index constants, ບໍ່ມີ additional wrapper object
const [uid, name] = user
console.log(uid, name, user[User.name])

// Strongly-typed business errors ຈະ auto-decode ແລ້ວ throw
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('password ຜິດ')
  }
}

// Server-side streaming push return AsyncIterable, ຮັບການ interrupt ດ້ວຍ AbortSignal
const ac = new AbortController()
for await (const chunk of complete('ສະບາຍດີ', { signal: ac.signal })) {
  processChunk(chunk)
}
```

ກຳລັງ batch ແລະ direct send:

- Unary calls ໄປ same route ຈະ enqueue ແລະ ສະເໜີ microtask ເມື່ອ entry ທຳອິດເຂົ້າ queue; ຈຳນວນ queue entries ຫຼື encoded byte count ໄຮ່ upper limit, ຈະ send ໄວໂດຍກົງ.
- Retry calls ທີ່ມີ captcha request header c, oversized payloads ທີ່ເກີນ single-batch byte threshold ແລະ server-side streaming calls ຈະ auto-bypass batch queue, ເລີ່ມ PUT requests ພາດດຽວ, ເພື່ອຫຼີກເວັ້ນ front-end cancel streaming request ທີ່ຈະ break short calls ໃນ same batch.

## cache ສະຖານະແບບ dynamic

ສຳລັບ multi-domain TLS ແລະ QUIC scenarios, ໃຫ້ certificate loading contract ແລະ single-core lock-free cache:

- Decoupled storage adapter: hio_cert_trait::CertLoader ບໍ່ຕ້ອງການ Send constraint, ລະດັບໃຕ້ສາມາດ hold thread-local connection pool; load ຮັບ optional SNI (ບໍ່ມີ SNI ສາມາດ return CertScope::Default), ແລະ ຮັບ Exact ແລະ Wildcard scopes.
- Concurrent merge ແລະ eviction: hio_cert::CertStore share ດ້ວຍ single-core Rc, concurrent same-domain cold loads ຈະ merge ເປັນ single origin request ແລະ ຍືດ control ໂດຍ timeout; ຮັບ S3-FIFO ແລະ LRU eviction strategies, empty results ແລະ error negative caching ວ່າ background periodic cleanup.
- Expiry-safe deletion: ເມື່ອ detect certificate expiry, pass ExpiredCert ທີ່ມີ leaf certificate SHA-256 fingerprint ໄປ CertLoader::remove, ເພື່ອຫຼີກເວັ້ນ accidentally delete new certificates ໃນ concurrent renewal scenarios.
- Cross-protocol reuse: CertStore ພັນດຽວ ໃຊ້ resolve_tcp ແລະ resolve_quic ເພື່ອ generate ແລະ cache TCP ແລະ QUIC server configurations ຕາມ ALPN list ທີ່ config ໄວ້, ແລະ implement SniResolve interface ເພື່ອ connect TLS handshake ໂດຍກົງ.

## Graceful shutdown ແລະ zero-downtime restart

### Shutdown signals ແລະ connection draining

ທາງ server ນຳ hio_signal::ShutdownFlag (Server::with_shutdown_flag ຫຼື ແບບ facade Server::with_ctrl_c) ມາໃຊ້ສຳງວນສັນຍານຖອດຢຸດ ແລະ ສັນຍານຢຸດ:

- ເມື່ອຮັບສັນຍານແລ້ວ ຢຸດການຮັບເຊື່ອມຕໍ່ໃໝ່ທັນທີ, ເປີດຕື່ນເຊື່ອມຕໍ່ຍາວທີ່ນ່ວງ ແລະ ປິດ; ພ້ອມກັນນັ້ນ ສົ່ງ GOAWAY frame ໄປຫາເຊື່ອມຕໍ່ HTTP/2 ແລະ HTTP/3 ທີ່ກຳລັງເຮັດວຽກ ເພື່ອແຈ້ງ client ໃຫ້ຍ້າຍ.
- ລໍຖ້າໃຫ້ຂໍ້ສະໝັກທີ່ກຳລັງສືບຕໍ່ ແລະ ການສົ່ງທີ່ກຳລັງເຮັດວຽກ ສຳເລັດຢ່າງທຳມະຊາດ ໃນໄລຍະ drain_timeout, ຫຼັງຈາກເກີນເວລາແລ້ວ ຈະປິດເຊື່ອມຕໍ່ທີ່ຍັງເຫຼືອຢ່າງມີລຳດັບ ແລະ ສິ້ນສຸດ process.

### ການ hot restart ຂອງ Linux ປະສານກັບ systemd

ສຳລັບ architecture ຂອງ Linux ທີ່ແຕ່ລະ core ມີ event loop ແຍກກັນ, ເຮັດໂດຍ hio_restart ແລະ hio_quic_dcid ປະສານກັນ ເພື່ອປັບໃຫ້ເກີດ zero-packet-loss hot restart:

- ການແບ່ງສ່ວນຂອງ kernel ແລະ ການຍ້າຍ TCP: ແຕ່ລະ worker core ສຳງວນ port ຜ່ານ SO_REUSEPORT, ໃນ Linux ຈະມີ KernelRouter ສ້າງ shared mapping table ແລະ ໃສ່ BpfProg (BPF_PROG_TYPE_SK_REUSEPORT); ຫຼັງຈາກ instance ໃໝ່ພ້ອມແລ້ວ ຈະປ່ຽນ active_gen ເພື່ອໃຫ້ເຊື່ອມຕໍ່ໃໝ່ໄປຫາ process ໃໝ່, ພ້ອມກັບ net.ipv4.tcp_migrate_req ເພື່ອຍ້າຍ handshake connections ທີ່ຍັງບໍ່ໄດ້ຖືກ accept.
- QUIC routing ທີ່ພັດຖະນາຈາກ DCID: QUIC server ຈະໂຄດ magic version, ເລກ generation, ແລະ ເລກ worker core ເຂົ້າໃນ destination connection identifier DcidRoute; ໃນ upgrade window, eBPF program ຈະສົ່ງ long-header handshake packets ໄປຫາ generation ໃໝ່, ແລະ ສົ່ງ short-header data packets ທີ່ມີ generation ເກົ່າ ກັບຫຼັງໄປຫາ core ທີ່ເປັນທີ່ເກົ່າ, process ເກົ່າ ຈະປະສານການ issue HTTP/3 GOAWAY ເພື່ອນຳ client ໄປ.
- ລຳດັບການປະສານກັບ systemd: service unit ໃຊ້ Type=notify mode, SdNotify ຈະແຈ້ງ Ready, Reloading ແລະ Stopping status ໄປຫາ systemd, ແລະ ຜ່ານ Unix domain socket ຈະ handoff BPF mapping table file descriptor ກ່ອນແຈ້ງ instance ເກົ່າ ໃຫ້ drain.
- ການ fallback ສຳລັບ dev machine ແລະ ເວລາທີ່ຖືກຈຳກັດ: ໃນ macOS ຫຼື ເວລາທີ່ຂາດ CAP_BPF / CAP_NET_ADMIN permissions, ຈະ auto fallback ເພື່ອ handoff listener file descriptor ຜ່ານ Unix domain socket SCM_RIGHTS (handoff_listener), ແລະ ປະສານກັບ GOAWAY ເພື່ອ drain ເຊື່ອມຕໍ່.
