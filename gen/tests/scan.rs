//! Scanner, schema and stable enum tests.

mod common;

use std::{fs, path::Path};

use common::{temp_dir, write, write_pkg};
use higen::{Config, generate};

fn read(root: &Path, rel: &str) -> String {
  fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn config(root: &Path) -> Config {
  Config::new(
    root.join("src/api"),
    root.join("out/rs"),
    root.join("out/js"),
  )
}

fn write_route_pkg(root: &Path) {
  write_pkg(root, "scan_demo", &[]);
  write(
    root,
    "src/api/mod.rs",
    "//! Demo API.\n\npub mod ty;\npub mod route;\n",
  );
  write(
    root,
    "src/api/ty.rs",
    r#"use icode::{Decode, Encode};

/// A signed-in user.
#[derive(Encode, Decode, Default)]
pub struct User {
  /// Numeric id.
  pub id: u64,
  /// Display name.
  pub name: String,
  /// Optional note.
  #[icode(default)]
  pub note: Option<String>,
}

/// Login errors.
#[derive(Encode, Decode)]
pub enum SigninErr {
  /// Wrong password.
  BadPassword,
  /// Account locked.
  Locked,
}

/// Big identifier.
pub type BigId = u64;

/// Same wire shape as `User`.
#[derive(Encode, Decode, Default)]
pub struct UserAlias {
  pub id: u64,
  pub name: String,
  #[icode(default)]
  pub note: Option<String>,
}
"#,
  );
  write(
    root,
    "src/api/route.rs",
    r#"//! Route docs.

use hix::{Result, SetCookie, SetHeader, StreamTx};

use std::collections::VecDeque;

use crate::api::ty::{BigId, SigninErr, User, UserAlias};

/// Reads one user.
pub async fn info(id: u64) -> Result<User> {
  let _ = id;
  todo!()
}

/// Puts one user.
pub async fn put(user: User) -> Result<User> {
  Ok(user)
}

/// Counts users.
pub async fn count(n: u32) -> Result<u32> {
  Ok(n)
}

/// Echoes bytes.
pub async fn echo(_h: SetHeader, body: &[u8], tag: &str, tail: Option<u32>) -> Result<()> {
  let _ = (body, tag, tail);
  Ok(())
}

/// Pings the server.
pub async fn ping() -> Result<u32> {
  Ok(1)
}

/// Streams an answer.
pub async fn ask(tx: StreamTx<String>, prompt: String) -> Result<()> {
  let _ = (tx, prompt);
  Ok(())
}

/// Signs in.
pub async fn signin(_cookie: SetCookie, mail: String) -> Result<User, SigninErr> {
  let _ = mail;
  todo!()
}

/// Reads a big id.
pub async fn big(id: BigId) -> Result<BigId> {
  Ok(id)
}

/// Reads an alias.
pub async fn alias(v: UserAlias) -> Result<UserAlias> {
  Ok(v)
}

/// Consumes containers.
pub async fn seq(q: VecDeque<u32>) -> Result<()> {
  let _ = q;
  Ok(())
}
"#,
  );
}

#[test]
fn generates_argument_shape_and_frontend_module() {
  let tmp = temp_dir("scan");
  let root = &tmp.path;
  write_route_pkg(root);
  let mut cfg = config(root);
  cfg.bigint_type_li = vec!["BigId".to_owned()];
  let report = generate(&cfg).expect("generate");
  assert_eq!(report.route_cnt, 1);
  assert_eq!(report.fn_cnt, 10);

  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("struct __RouteCountArgs {\n  n: u32,"), "{rs}");
  assert!(rs.contains("struct __RouteEchoArgs<'a>"));
  assert!(rs.contains("body: Vec<u8>"), "{rs}");
  assert!(rs.contains("tag: &'a str"), "{rs}");
  assert!(
    rs.contains("#[icode(default)]\n  tail: Option<u32>,"),
    "{rs}"
  );
  assert!(rs.contains("use crate::api::ty::User;"), "{rs}");
  assert!(
    rs.contains("let a0 = match icode::decode::<User>(&_arg)"),
    "{rs}"
  );
  assert!(rs.contains("use crate::api::route::ping;"), "{rs}");
  assert!(rs.contains("ping().await"), "{rs}");
  assert!(!rs.contains("__RoutePing"), "{rs}");
  assert!(rs.contains("let v0 = tx.stream_tx_fmt::<String>("), "{rs}");
  assert!(rs.contains("tx.reply_stream(result)"), "{rs}");
  assert!(rs.contains("SetHeader::new(Rc::clone(&_ctx))"), "{rs}");
  assert!(rs.contains("SetCookie::new(Rc::clone(&_ctx))"), "{rs}");
  let func = read(root, "out/rs/func.rs");
  assert!(func.starts_with("// DON'T EDIT , GEN BY higen"));
  assert!(func.contains("RouteEcho ="), "{func}");

  let route_js = read(root, "out/js/Route/api.js");
  assert!(
    route_js.contains(&format!("import req from '{}/hix/req.js'", cfg.icode_pkg)),
    "{route_js}"
  );
  assert!(
    route_js.contains(&format!(
      "import stream from '{}/hix/stream.js'",
      cfg.icode_pkg
    )),
    "{route_js}"
  );
  assert!(route_js.contains("USER_ID = 0"), "{route_js}");
  assert!(route_js.contains("USER_NAME = 1"), "{route_js}");
  assert!(route_js.contains("USER_NOTE = 2"), "{route_js}");
  assert!(
    route_js.contains("SIGNIN_ERR_BAD_PASSWORD = 0"),
    "{route_js}"
  );
  assert!(route_js.contains("SIGNIN_ERR_LOCKED = 1"), "{route_js}");
  assert!(
    route_js.contains("UserD = /*#__PURE__*/ struct(["),
    "{route_js}"
  );
  assert!(route_js.contains("/* 0 id */ u64"), "{route_js}");
  assert!(route_js.contains("/* 1 name */ str"), "{route_js}");
  assert!(!route_js.contains("UserAliasE"), "{route_js}");
  assert!(!route_js.contains("SigninErrE"), "{route_js}");
  assert!(!root.join("out/js/api").exists());
  assert!(rs.contains("use std::collections::VecDeque;"), "{rs}");
  assert!(rs.contains("q: VecDeque<u32>"), "{rs}");

  assert!(route_js.contains("u64n"), "{route_js}");
  assert!(route_js.contains("bytes"), "{route_js}");
  assert!(
    route_js.contains("defE(optE(u32E), undefined)"),
    "{route_js}"
  );
  assert!(route_js.contains("/** Route docs. */"), "{route_js}");
  assert!(route_js.contains("/** Reads one user. */"), "{route_js}");
  assert!(route_js.contains("req(R,"), "{route_js}");
  assert!(route_js.contains("stream(R,"), "{route_js}");
  let route_dts = read(root, "out/js/Route/api.d.ts");
  assert!(
    route_dts.contains("export function info(id: number"),
    "{route_dts}"
  );
  assert!(route_dts.contains("tail?: number"), "{route_dts}");
  assert!(route_dts.contains("opt_li?: ReqOptLi"), "{route_dts}");
  assert!(
    route_dts.contains("export function ask(prompt: string, opt_li?: ReqOptLi): AsyncGenerator<string, void, unknown>"),
    "{route_dts}"
  );
  assert!(
    !route_dts.contains("AbortSignal") || route_dts.contains("type ReqOptLi"),
    "{route_dts}"
  );
  assert!(
    route_dts.contains("export type User = [/** Numeric id. */ id: number"),
    "{route_dts}"
  );
  assert!(
    route_dts.contains("export declare const USER_ID: 0"),
    "{route_dts}"
  );
  assert!(
    route_dts.contains("export type SigninErr = 0 | 1"),
    "{route_dts}"
  );
  assert!(!root.join("out/js/ty.d.ts").exists());
  assert!(!root.join("out/js/ty.js").exists());
}

#[test]
fn keeps_function_id_stable() {
  let tmp = temp_dir("incr");
  let root = &tmp.path;
  write_pkg(root, "incr_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use hix::Result;

pub async fn alpha() -> Result<u32> {
  Ok(1)
}

pub async fn beta() -> Result<u32> {
  Ok(2)
}
"#,
  );
  let cfg = config(root);
  generate(&cfg).expect("first");
  let first = read(root, "out/rs/func.rs");
  assert!(first.contains("RouteAlpha = 1"), "{first}");
  assert!(first.contains("RouteBeta = 2"), "{first}");

  // Remove `alpha`, add `gamma`.
  write(
    root,
    "src/api/route.rs",
    r#"use hix::Result;

pub async fn beta() -> Result<u32> {
  Ok(2)
}

pub async fn gamma() -> Result<u32> {
  Ok(3)
}
"#,
  );
  generate(&cfg).expect("second");
  let second = read(root, "out/rs/func.rs");
  assert!(second.contains("// RouteAlpha = 1,"), "{second}");
  assert!(second.contains("RouteBeta = 2,"), "{second}");
  assert!(second.contains("RouteGamma = 3,"), "{second}");

  // Re-adding `alpha` must reuse its retired id.
  write(
    root,
    "src/api/route.rs",
    r#"use hix::Result;

pub async fn alpha() -> Result<u32> {
  Ok(1)
}

pub async fn beta() -> Result<u32> {
  Ok(2)
}

pub async fn gamma() -> Result<u32> {
  Ok(3)
}
"#,
  );
  generate(&cfg).expect("third");
  let third = read(root, "out/rs/func.rs");
  assert!(third.contains("RouteAlpha = 1,"), "{third}");
  assert!(!third.contains("// RouteAlpha"), "{third}");
}

#[test]
fn resolves_workspace_type_and_monomorphizes_generic() {
  let tmp = temp_dir("ws");
  let root = &tmp.path;
  write(
    root,
    "Cargo.toml",
    "[workspace]\nresolver = \"3\"\nmembers = [\"ty\", \"api\"]\n",
  );
  write(
    root,
    "ty/Cargo.toml",
    "[package]\nname = \"ws_ty\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nicode = \"0.1.1\"\n",
  );
  write(root, "ty/src/lib.rs", "pub mod model;\n");
  write(
    root,
    "ty/src/model.rs",
    r#"use icode::{Decode, Encode};

/// Shared endpoint.
#[derive(Encode, Decode, Default)]
pub struct Shared {
  /// Endpoint id.
  pub id: u32,
  /// Endpoint port.
  #[icode(default = 8080)]
  pub port: u16,
  /// Local-only cache.
  #[icode(skip)]
  pub cache: u64,
}

/// Payload variants.
#[derive(Encode, Decode)]
pub enum Payload {
  /// Nothing.
  Unit,
  /// One number.
  Num(u32),
  /// Named data.
  Named {
    /// Text body.
    text: String,
    /// Flag.
    ok: bool,
  },
}

/// Page of items.
#[derive(Encode, Decode)]
pub struct Generic<T> {
  pub item_li: Vec<T>,
  pub total: u32,
}
"#,
  );
  write(
    root,
    "api/Cargo.toml",
    "[package]\nname = \"ws_api\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nws_ty = { path = \"../ty\" }\n",
  );
  write(root, "api/src/lib.rs", "pub mod api;\n");
  write(root, "api/src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "api/src/api/route.rs",
    r#"use ws_ty::model::{Generic, Payload, Shared};

pub async fn shared(v: Shared) -> hix::Result<Shared> {
  Ok(v)
}

pub async fn payload(p: Payload, g: Generic<Payload>, n: Generic<u32>) -> hix::Result<()> {
  let _ = (p, g, n);
  Ok(())
}
"#,
  );
  let cfg = Config::new(
    root.join("api/src/api"),
    root.join("api/out/rs"),
    root.join("api/out/js"),
  );
  generate(&cfg).expect("workspace generate");

  let route_js = read(root, "api/out/js/Route/api.js");
  assert!(
    route_js.contains("SharedE = /*#__PURE__*/ structE(["),
    "{route_js}"
  );
  assert!(route_js.contains("defE(u16E, 8080)"), "{route_js}");
  assert!(!route_js.contains("cache"), "{route_js}");
  assert!(
    route_js.contains("Generic_PayloadE = /*#__PURE__*/"),
    "{route_js}"
  );
  assert!(
    route_js.contains("Generic_u32E = /*#__PURE__*/"),
    "{route_js}"
  );
  assert!(
    route_js.contains("PayloadE = /*#__PURE__*/ enuVal(["),
    "{route_js}"
  );
  assert!(route_js.contains("[str, bool]"), "{route_js}");
  let rs = read(root, "api/out/rs/route.rs");
  assert!(rs.contains("use ws_ty::model::Generic;"), "{rs}");
  assert!(rs.contains("use ws_ty::model::Payload;"), "{rs}");
  assert!(rs.contains("g: Generic<Payload>"), "{rs}");
  let route_dts = read(root, "api/out/js/Route/api.d.ts");
  assert!(
    route_dts.contains("export type Shared = [/** Endpoint id. */ id: number"),
    "{route_dts}"
  );
  assert!(!route_dts.contains("cache"), "{route_dts}");
}

#[test]
fn rejects_hash_map_type() {
  let tmp = temp_dir("hashmap");
  let root = &tmp.path;
  write_pkg(root, "hashmap_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    "pub async fn get(m: std::collections::HashMap<String, u32>) -> hix::Result<()> {\n  let _ = m;\n  Ok(())\n}\n",
  );
  let cfg = config(root);
  let err = generate(&cfg).expect_err("HashMap must be rejected");
  let text = err.to_string();
  assert!(text.contains("not supported by icode"), "{text}");
}

#[test]
fn reports_missing_derive_with_location() {
  let tmp = temp_dir("derive");
  let root = &tmp.path;
  write_pkg(root, "derive_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use icode::Encode;

#[derive(Encode)]
pub struct Bad {
  pub id: u32,
}

pub async fn get() -> hix::Result<Bad> {
  todo!()
}
"#,
  );
  let cfg = config(root);
  let err = generate(&cfg).expect_err("missing Decode must fail");
  let text = err.to_string();
  assert!(text.contains("route.rs:4:"), "{text}");
  assert!(text.contains("missing `#[derive(Decode)]`"), "{text}");
}

#[test]
fn rejects_complex_default_with_location() {
  let tmp = temp_dir("default");
  let root = &tmp.path;
  write_pkg(root, "default_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Bad {
  #[icode(default = some_call())]
  pub n: u32,
}

pub async fn get() -> hix::Result<Bad> {
  todo!()
}
"#,
  );
  let cfg = config(root);
  let err = generate(&cfg).expect_err("complex default must fail");
  let text = err.to_string();
  assert!(text.contains("route.rs:5:"), "{text}");
  assert!(text.contains("cannot be evaluated statically"), "{text}");
}

fn workspace_config(root: &Path) -> Config {
  Config::new(
    root.join("api/src/api"),
    root.join("api/out/rs"),
    root.join("api/out/js"),
  )
}

#[test]
fn framework_result_with_two_args_keeps_business_error() {
  let tmp = temp_dir("fwresult");
  let root = &tmp.path;
  write(
    root,
    "Cargo.toml",
    "[workspace]\nresolver = \"3\"\nmembers = [\"core\", \"api\"]\n",
  );
  write(
    root,
    "core/Cargo.toml",
    "[package]\nname = \"hix\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
  );
  write(
    root,
    "core/src/lib.rs",
    "pub enum ApiErr<E> {\n  Biz(E),\n  Status,\n}\n\npub type Result<T, E = ()> = core::result::Result<T, ApiErr<E>>;\n",
  );
  write(
    root,
    "api/Cargo.toml",
    "[package]\nname = \"api_user\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
  );
  write(root, "api/src/lib.rs", "pub mod api;\n");
  write(root, "api/src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "api/src/api/route.rs",
    r#"use hix::*;
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u32,
}

#[derive(Encode, Decode)]
pub struct MyErr {
  pub code: u32,
}

pub type ApiRet<T, E> = hix::Result<T, E>;

pub async fn glob_get(u: User) -> Result<User, MyErr> {
  Ok(u)
}

pub async fn get(u: User) -> hix::Result<User, MyErr> {
  Ok(u)
}

pub async fn put(u: User) -> ApiRet<User, MyErr> {
  Ok(u)
}
"#,
  );
  generate(&workspace_config(root)).expect("framework Result");
  let route_js = read(root, "api/out/js/Route/api.js");
  assert!(route_js.contains("MyErrD"), "{route_js}");
  assert!(!route_js.contains("ApiErrD"), "{route_js}");
  let route_dts = read(root, "api/out/js/Route/api.d.ts");
  assert!(route_dts.contains("export type MyErr"), "{route_dts}");
  assert!(!route_dts.contains("export type ApiErr"), "{route_dts}");
}

#[test]
fn crate_path_outside_api_dir_resolves() {
  let tmp = temp_dir("crateout");
  let root = &tmp.path;
  write_pkg(root, "crateout_demo", &[]);
  write(
    root,
    "src/lib.rs",
    "pub mod api;\npub mod model;\npub mod ty;\n",
  );
  write(
    root,
    "src/ty.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct Inner {\n  pub decoy: String,\n}\n",
  );
  write(
    root,
    "src/model.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct User {\n  pub id: u32,\n  pub inner: crate::api::ty::Inner,\n}\n",
  );
  write(root, "src/api/mod.rs", "pub mod ty;\npub mod route;\n");
  write(
    root,
    "src/api/ty.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct Inner {\n  pub api: bool,\n}\n",
  );
  write(
    root,
    "src/api/route.rs",
    "use crate::model::User;\n\npub async fn get(u: User) -> hix::Result<User> {\n  Ok(u)\n}\n",
  );
  generate(&config(root)).expect("crate path outside api");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("use crate::model::User;"), "{rs}");
  let route_js = read(root, "out/js/Route/api.js");
  assert!(route_js.contains("UserE = /*#__PURE__*/"), "{route_js}");
  assert!(
    route_js.contains("InnerE = /*#__PURE__*/ structE([\n    /* 0 api */ boolE"),
    "{route_js}"
  );
  assert!(!route_js.contains("decoy"), "{route_js}");
}

#[test]
fn alias_default_and_definition_scope() {
  let tmp = temp_dir("aliasscope");
  let root = &tmp.path;
  write_pkg(root, "aliasscope_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod ty;\npub mod route;\n");
  write(
    root,
    "src/api/ty.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u32,
}

#[derive(Encode, Decode)]
pub struct Err1 {
  pub code: u32,
}

pub type ApiRet<T, E = Err1> = hix::Result<T, E>;
pub type FixedRet<T> = hix::Result<T, Err1>;
"#,
  );
  write(
    root,
    "src/api/route.rs",
    r#"use crate::api::ty::{ApiRet, FixedRet, User};

pub async fn a(u: User) -> ApiRet<User> {
  let _ = u;
  todo!()
}

pub async fn b(u: User) -> FixedRet<User> {
  let _ = u;
  todo!()
}
"#,
  );
  generate(&config(root)).expect("alias default and definition scope");
  let route_js = read(root, "out/js/Route/api.js");
  assert!(route_js.contains("Err1D"), "{route_js}");
  assert!(!route_js.contains("unitD"), "{route_js}");
  let route_dts = read(root, "out/js/Route/api.d.ts");
  assert!(route_dts.contains("export type Err1"), "{route_dts}");
}

#[test]
fn cyclic_use_is_rejected() {
  let tmp = temp_dir("usecycle");
  let root = &tmp.path;
  write_pkg(root, "usecycle_demo", &[]);
  write(
    root,
    "src/api/mod.rs",
    "pub mod a;\npub mod b;\npub mod route;\n",
  );
  write(root, "src/api/a.rs", "pub use crate::api::b::X;\n");
  write(root, "src/api/b.rs", "pub use crate::api::a::X;\n");
  write(
    root,
    "src/api/route.rs",
    "pub async fn get(_x: crate::api::a::X) -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  let err = generate(&config(root)).expect_err("cyclic use must fail");
  assert!(err.to_string().contains("circular `use`"), "{err}");
}

#[test]
fn qualified_member_lookup_does_not_climb_parent() {
  let tmp = temp_dir("noparent");
  let root = &tmp.path;
  write_pkg(root, "noparent_demo", &[]);
  write(
    root,
    "src/api/mod.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct User {\n  pub id: u32,\n}\n\nmod empty {}\npub mod route;\n",
  );
  write(
    root,
    "src/api/route.rs",
    "pub async fn get(_u: crate::api::empty::User) -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  let err = generate(&config(root)).expect_err("member lookup must not climb");
  assert!(err.to_string().contains("cannot resolve type"), "{err}");
}

#[test]
fn use_group_self_binds_the_parent_module() {
  let tmp = temp_dir("usegroup");
  let root = &tmp.path;
  write_pkg(root, "usegroup_demo", &[]);
  write(root, "src/lib.rs", "pub mod api;\npub mod model;\n");
  write(
    root,
    "src/model.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct User {\n  pub id: u32,\n}\n\n#[derive(Encode, Decode)]\npub struct Other {\n  pub id: u32,\n}\n",
  );
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use crate::model::{self, Other, User};

pub async fn get(_u: User, _o: Other, _m: model::Other) -> hix::Result<()> {
  Ok(())
}
"#,
  );
  generate(&config(root)).expect("use group self");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("use crate::model::Other;"), "{rs}");
  assert!(rs.contains("use crate::model::User;"), "{rs}");
}

#[test]
fn renamed_framework_crate_alias_is_recognized() {
  let tmp = temp_dir("fwrename");
  let root = &tmp.path;
  write_pkg(root, "fwrename_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use hix as core;
use hix::Result as FwResult;

pub async fn get(_cookie: core::SetCookie) -> core::Result<u32> {
  Ok(1)
}

pub async fn value() -> FwResult<u32> {
  Ok(2)
}
"#,
  );
  generate(&config(root)).expect("renamed framework crate");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("SetCookie::new(Rc::clone(&_ctx))"), "{rs}");
  assert!(rs.contains("route::value"), "{rs}");
}

#[test]
fn generic_default_argument_shares_instance() {
  let tmp = temp_dir("pairdedup");
  let root = &tmp.path;
  write_pkg(root, "pairdedup_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Pair<A, B = String> {
  pub a: A,
  pub b: B,
}

pub async fn a(v: Pair<u32>) -> hix::Result<Pair<u32>> {
  Ok(v)
}

pub async fn b(v: Pair<u32, String>) -> hix::Result<Pair<u32, String>> {
  Ok(v)
}
"#,
  );
  generate(&config(root)).expect("default argument dedup");
  assert!(!root.join("out/js/api").exists());
  let route_js = read(root, "out/js/Route/api.js");
  let route_dts = read(root, "out/js/Route/api.d.ts");
  assert!(
    route_js.contains("Pair_u32_strE = /*#__PURE__*/"),
    "{route_js}"
  );
  assert!(!route_js.contains("Pair_u32E"), "{route_js}");
  assert!(route_dts.contains("Pair_u32_str"), "{route_dts}");
}

#[test]
fn enum_variant_default_is_rejected() {
  let tmp = temp_dir("enumdefault");
  let root = &tmp.path;
  write_pkg(root, "enumdefault_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub enum Kind {
  Unit,
  Num(#[icode(default)] u32),
}

pub async fn get(_k: Kind) -> hix::Result<()> {
  Ok(())
}
"#,
  );
  let err = generate(&config(root)).expect_err("enum variant default must fail");
  assert!(
    err.to_string().contains("cannot use `#[icode(default)]`"),
    "{err}"
  );
}

#[test]
fn workspace_parse_error_is_propagated() {
  let tmp = temp_dir("badcrate");
  let root = &tmp.path;
  write(
    root,
    "Cargo.toml",
    "[workspace]\nresolver = \"3\"\nmembers = [\"bad_ty\", \"api\"]\n",
  );
  write(
    root,
    "bad_ty/Cargo.toml",
    "[package]\nname = \"bad_ty\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
  );
  write(root, "bad_ty/src/lib.rs", "pub struct Broken {\n");
  write(
    root,
    "api/Cargo.toml",
    "[package]\nname = \"api_user\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
  );
  write(root, "api/src/lib.rs", "pub mod api;\n");
  write(root, "api/src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "api/src/api/route.rs",
    "pub async fn get(_v: bad_ty::Broken) -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  let err = generate(&workspace_config(root)).expect_err("parse error must fail");
  let text = err.to_string();
  assert!(text.contains("bad_ty"), "{text}");
  assert!(text.contains("lib.rs"), "{text}");
}

#[test]
fn streaming_function_accepts_strong_error() {
  let tmp = temp_dir("streamerr");
  let root = &tmp.path;
  write_pkg(root, "streamerr_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use icode::{Decode, Encode};
use hix::StreamTx;

#[derive(Encode, Decode)]
pub struct MyErr {
  pub code: u32,
}

pub async fn ask(_tx: StreamTx<String>) -> hix::Result<(), MyErr> {
  Ok(())
}
"#,
  );
  generate(&config(root)).expect("streaming strong error");
  let route_js = read(root, "out/js/Route/api.js");
  assert!(route_js.contains("stream.bind(0, R,"), "{route_js}");
  assert!(route_js.contains("MyErrD"), "{route_js}");
}

#[test]
fn alias_argument_keeps_the_caller_scope() {
  let tmp = temp_dir("aliascaller");
  let root = &tmp.path;
  write_pkg(root, "aliascaller_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod ty;\npub mod route;\n");
  write(
    root,
    "src/api/ty.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Local {
  pub decoy: String,
}

#[derive(Encode, Decode)]
pub struct Err1 {
  pub code: u32,
}

pub type ApiRet<T> = hix::Result<T, Err1>;
"#,
  );
  write(
    root,
    "src/api/route.rs",
    r#"use icode::{Decode, Encode};

use crate::api::ty::ApiRet;

#[derive(Encode, Decode)]
pub struct Local {
  pub id: u32,
}

pub async fn get(u: Local) -> ApiRet<Local> {
  Ok(u)
}
"#,
  );
  generate(&config(root)).expect("alias caller scope");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("use crate::api::route::Local;"), "{rs}");
  let route_js = read(root, "out/js/Route/api.js");
  assert!(route_js.contains("/* 0 id */ u32E"), "{route_js}");
  assert!(!route_js.contains("decoy"), "{route_js}");
}

#[test]
fn inline_module_child_file_uses_the_module_directory() {
  let tmp = temp_dir("inline");
  let root = &tmp.path;
  write_pkg(root, "inline_demo", &[]);
  write(
    root,
    "src/api/mod.rs",
    "pub mod outer {\n  pub mod route;\n}\n",
  );
  write(
    root,
    "src/api/outer/route.rs",
    "pub async fn get() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );
  let report = generate(&config(root)).expect("inline module");
  assert_eq!(report.fn_cnt, 1);
  assert!(Path::new(&root.join("out/rs/outer.rs")).is_file());
  assert!(Path::new(&root.join("out/js/Outer/api.js")).is_file());
}

#[test]
fn super_walks_out_of_the_api_directory() {
  let tmp = temp_dir("super");
  let root = &tmp.path;
  write_pkg(root, "super_demo", &[]);
  write(root, "src/lib.rs", "pub mod api;\npub mod model;\n");
  write(
    root,
    "src/model.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct Outside {\n  pub id: u32,\n}\n",
  );
  write(root, "src/api/mod.rs", "pub mod ty;\npub mod route;\n");
  write(
    root,
    "src/api/ty.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct Inside {\n  pub id: u32,\n}\n",
  );
  write(
    root,
    "src/api/route.rs",
    r#"pub async fn get(
  _a: super::ty::Inside,
  _b: super::super::model::Outside,
) -> hix::Result<()> {
  Ok(())
}
"#,
  );
  generate(&config(root)).expect("super resolution");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("use crate::api::ty::Inside;"), "{rs}");
  assert!(rs.contains("use crate::model::Outside;"), "{rs}");
}

#[test]
fn rejects_framework_result_argument() {
  let tmp = temp_dir("resultarg");
  let root = &tmp.path;
  write_pkg(root, "resultarg_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct MyErr {
  pub code: u32,
}

pub async fn get(
  _a: hix::Result<u32, MyErr>,
) -> hix::Result<()> {
  Ok(())
}
"#,
  );
  let err = generate(&config(root)).expect_err("framework Result argument must fail");
  let text = err.to_string();
  assert!(text.contains("argument `_a`"), "{text}");
  assert!(text.contains("not a wire type"), "{text}");
  assert!(text.contains("route.rs:8:"), "{text}");
  assert!(!root.join("out").exists(), "no file may be written");
}

#[test]
fn rejects_wire_result_return() {
  let tmp = temp_dir("wireret");
  let root = &tmp.path;
  write_pkg(root, "wireret_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct MyErr {
  pub code: u32,
}

pub async fn get() -> core::result::Result<u32, MyErr> {
  Ok(1)
}
"#,
  );
  let err = generate(&config(root)).expect_err("wire Result return must fail");
  let text = err.to_string();
  assert!(text.contains("hix::Result"), "{text}");
  assert!(
    text.contains("`core::result::Result` is a wire type"),
    "{text}"
  );
  assert!(text.contains("route.rs:8:"), "{text}");
  assert!(!root.join("out").exists(), "no file may be written");
}

#[test]
fn framework_result_alias_return_is_accepted() {
  let tmp = temp_dir("resultalias");
  let root = &tmp.path;
  write_pkg(root, "resultalias_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"pub type R<T> = hix::Result<T>;

pub async fn get() -> R<u32> {
  Ok(1)
}
"#,
  );
  generate(&config(root)).expect("framework Result alias return");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("route::get"), "{rs}");
}

#[test]
fn explicit_reference_lifetime_is_rejected() {
  let tmp = temp_dir("lifetime");
  let root = &tmp.path;
  write_pkg(root, "lifetime_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    "pub async fn get(_s: &'static str) -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  let err = generate(&config(root)).expect_err("explicit lifetime must fail");
  assert!(err.to_string().contains("lifetime"), "{err}");
}

#[test]
fn alias_default_can_reference_an_earlier_parameter() {
  let tmp = temp_dir("aliasdefaultref");
  let root = &tmp.path;
  write_pkg(root, "aliasdefaultref_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod ty;\npub mod route;\n");
  write(
    root,
    "src/api/ty.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u32,
}

#[derive(Encode, Decode)]
pub struct MyErr<T> {
  pub value: T,
}

pub type Ret<T, E = MyErr<T>> = hix::Result<T, E>;
"#,
  );
  write(
    root,
    "src/api/route.rs",
    r#"use crate::api::ty::{Ret, User};

pub async fn get(u: User) -> Ret<User> {
  Ok(u)
}
"#,
  );
  generate(&config(root)).expect("alias default references T");
  let route_js = read(root, "out/js/Route/api.js");
  assert!(route_js.contains("MyErr_UserD"), "{route_js}");
}

#[test]
fn raw_route_and_type_names_are_sanitized_for_files() {
  let tmp = temp_dir("rawroute");
  let root = &tmp.path;
  write_pkg(root, "rawroute_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod r#type;\n");
  write(
    root,
    "src/api/type.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct r#type {
  pub v: u32,
}

pub async fn r#await(_v: r#type) -> hix::Result<()> {
  Ok(())
}
"#,
  );
  generate(&config(root)).expect("raw names");
  assert!(Path::new(&root.join("out/rs/type.rs")).is_file());
  assert!(Path::new(&root.join("out/js/Type/api.js")).is_file());
  let mod_rs = read(root, "out/rs/mod.rs");
  assert!(mod_rs.contains("pub mod r#type;"), "{mod_rs}");
  let route_js = read(root, "out/js/Type/api.js");
  assert!(route_js.contains("typeE = /*#__PURE__*/"), "{route_js}");
  assert!(!route_js.contains("typeD"), "{route_js}");
  assert!(!route_js.contains("r#"), "{route_js}");
  let func = read(root, "out/rs/func.rs");
  assert!(func.contains("TypeAwait ="), "{func}");
}

/// Writes a package whose `x` feature is enabled or disabled.
fn write_feature_pkg(root: &Path, name: &str, enabled: bool) {
  write(
    root,
    "Cargo.toml",
    &format!(
      "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[features]\ndefault = [{}]\nx = []\n\n[dependencies]\n",
      if enabled { "\"x\"" } else { "" }
    ),
  );
  write(root, "src/lib.rs", "pub mod api;\n");
}

#[test]
fn rejects_cfg_gated_function_in_both_feature_states() {
  for enabled in [false, true] {
    let tmp = temp_dir(if enabled { "cfgfn_on" } else { "cfgfn_off" });
    let root = &tmp.path;
    write_feature_pkg(root, "cfgfn_demo", enabled);
    write(root, "src/api/mod.rs", "pub mod route;\n");
    write(
      root,
      "src/api/route.rs",
      "use hix::Result;\n\n#[cfg(feature = \"x\")]\npub async fn gated() -> Result<()> {\n  Ok(())\n}\n",
    );
    let err = generate(&config(root)).expect_err("cfg-gated fn must fail");
    let text = err.to_string();
    assert!(text.contains("route.rs:4:"), "{text}");
    assert!(text.contains("API items cannot be cfg-gated"), "{text}");
  }
}

#[test]
fn rejects_cfg_gated_module_in_both_feature_states() {
  for enabled in [false, true] {
    let tmp = temp_dir(if enabled { "cfgmod_on" } else { "cfgmod_off" });
    let root = &tmp.path;
    write_feature_pkg(root, "cfgmod_demo", enabled);
    write(
      root,
      "src/api/mod.rs",
      "pub mod route;\n#[cfg(feature = \"x\")]\npub mod extra;\n",
    );
    write(
      root,
      "src/api/extra.rs",
      "pub async fn extra() -> hix::Result<()> {\n  Ok(())\n}\n",
    );
    write(
      root,
      "src/api/route.rs",
      "pub async fn ping() -> hix::Result<()> {\n  Ok(())\n}\n",
    );
    let err = generate(&config(root)).expect_err("cfg-gated module must fail");
    let text = err.to_string();
    assert!(text.contains("mod.rs:3:"), "{text}");
    assert!(text.contains("API items cannot be cfg-gated"), "{text}");
  }
}

#[test]
fn rejects_cfg_gated_public_types_in_both_feature_states() {
  for enabled in [false, true] {
    for (tag, item) in [
      (
        "struct",
        "#[cfg(feature = \"x\")]\npub struct Gated {\n  pub id: u32,\n}\n",
      ),
      (
        "enum",
        "#[cfg(feature = \"x\")]\npub enum Gated {\n  Off,\n}\n",
      ),
      ("type", "#[cfg(feature = \"x\")]\npub type Gated = u32;\n"),
    ] {
      let tmp = temp_dir(if enabled { "cfgtype_on" } else { "cfgtype_off" });
      let root = &tmp.path;
      write_feature_pkg(root, "cfgtype_demo", enabled);
      write(root, "src/api/mod.rs", "pub mod route;\n");
      write(
        root,
        "src/api/route.rs",
        &format!("{item}\npub async fn ping() -> hix::Result<()> {{\n  Ok(())\n}}\n"),
      );
      let err = generate(&config(root)).expect_err(&format!("cfg-gated pub {tag} must fail"));
      let text = err.to_string();
      assert!(text.contains("route.rs:2:"), "{text}");
      assert!(text.contains("API items cannot be cfg-gated"), "{text}");
    }
  }
}

#[test]
fn rejects_cfg_gated_struct_field_in_both_feature_states() {
  for enabled in [false, true] {
    let tmp = temp_dir(if enabled {
      "cfgfield_on"
    } else {
      "cfgfield_off"
    });
    let root = &tmp.path;
    write_feature_pkg(root, "cfgfield_demo", enabled);
    write(root, "src/api/mod.rs", "pub mod route;\n");
    write(
      root,
      "src/api/route.rs",
      "pub struct Gated {\n  #[cfg(feature = \"x\")]\n  pub id: u32,\n}\n\npub async fn ping() -> hix::Result<()> {\n  Ok(())\n}\n",
    );
    let err = generate(&config(root)).expect_err("cfg-gated struct field must fail");
    let text = err.to_string();
    assert!(text.contains("route.rs:2:"), "{text}");
    assert!(text.contains("API items cannot be cfg-gated"), "{text}");
  }
}

#[test]
fn rejects_cfg_gated_enum_variant_in_both_feature_states() {
  for enabled in [false, true] {
    let tmp = temp_dir(if enabled {
      "cfgvariant_on"
    } else {
      "cfgvariant_off"
    });
    let root = &tmp.path;
    write_feature_pkg(root, "cfgvariant_demo", enabled);
    write(root, "src/api/mod.rs", "pub mod route;\n");
    write(
      root,
      "src/api/route.rs",
      "pub enum Gated {\n  Off,\n  #[cfg(feature = \"x\")]\n  On,\n}\n\npub async fn ping() -> hix::Result<()> {\n  Ok(())\n}\n",
    );
    let err = generate(&config(root)).expect_err("cfg-gated enum variant must fail");
    let text = err.to_string();
    assert!(text.contains("route.rs:4:"), "{text}");
    assert!(text.contains("API items cannot be cfg-gated"), "{text}");
  }
}

#[test]
fn rejects_cfg_gated_variant_field_in_both_feature_states() {
  for enabled in [false, true] {
    let tmp = temp_dir(if enabled {
      "cfgvfield_on"
    } else {
      "cfgvfield_off"
    });
    let root = &tmp.path;
    write_feature_pkg(root, "cfgvfield_demo", enabled);
    write(root, "src/api/mod.rs", "pub mod route;\n");
    write(
      root,
      "src/api/route.rs",
      "pub enum Gated {\n  Named {\n    #[cfg(feature = \"x\")]\n    id: u32,\n  },\n}\n\npub async fn ping() -> hix::Result<()> {\n  Ok(())\n}\n",
    );
    let err = generate(&config(root)).expect_err("cfg-gated variant field must fail");
    let text = err.to_string();
    assert!(text.contains("route.rs:3:"), "{text}");
    assert!(text.contains("API items cannot be cfg-gated"), "{text}");
  }
}

#[test]
fn rejects_cfg_gated_private_type_referenced_by_api() {
  for enabled in [false, true] {
    let tmp = temp_dir(if enabled { "cfgpriv_on" } else { "cfgpriv_off" });
    let root = &tmp.path;
    write_feature_pkg(root, "cfgpriv_demo", enabled);
    write(root, "src/api/mod.rs", "pub mod route;\n");
    write(
      root,
      "src/api/route.rs",
      "#[cfg(feature = \"x\")]\nstruct Local {\n  id: u32,\n}\n\npub async fn ping(_p: Local) -> hix::Result<()> {\n  Ok(())\n}\n",
    );
    let err = generate(&config(root)).expect_err("cfg-gated private type must fail");
    let text = err.to_string();
    assert!(text.contains("route.rs:2:"), "{text}");
    assert!(text.contains("API items cannot be cfg-gated"), "{text}");
  }
}

#[test]
fn external_crate_cfg_fields_are_collected() {
  let tmp = temp_dir("cfgws");
  let root = &tmp.path;
  write(
    root,
    "Cargo.toml",
    "[workspace]\nresolver = \"3\"\nmembers = [\"ty\", \"api\"]\n",
  );
  write(
    root,
    "ty/Cargo.toml",
    "[package]\nname = \"ws_cfg_ty\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[features]\nx = []\n\n[dependencies]\nicode = \"0.1.1\"\n",
  );
  write(root, "ty/src/lib.rs", "pub mod model;\n");
  write(
    root,
    "ty/src/model.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct Shared {\n  pub id: u32,\n  #[cfg(feature = \"x\")]\n  pub gate: u32,\n}\n",
  );
  write(
    root,
    "api/Cargo.toml",
    "[package]\nname = \"ws_cfg_api\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nws_cfg_ty = { path = \"../ty\" }\n",
  );
  write(root, "api/src/lib.rs", "pub mod api;\n");
  write(root, "api/src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "api/src/api/route.rs",
    "use ws_cfg_ty::model::Shared;\n\npub async fn shared(v: Shared) -> hix::Result<Shared> {\n  Ok(v)\n}\n",
  );
  let cfg = Config::new(
    root.join("api/src/api"),
    root.join("api/out/rs"),
    root.join("api/out/js"),
  );
  generate(&cfg).expect("external crate cfg field must be collected");
}

#[test]
fn module_file_cycle_is_rejected() {
  let tmp = temp_dir("modcycle");
  let root = &tmp.path;
  write_pkg(root, "modcycle_demo", &[]);
  write(
    root,
    "src/api/mod.rs",
    "#[path = \"mod.rs\"]\npub mod again;\n",
  );
  let err = generate(&config(root)).expect_err("module file cycle must fail");
  let text = err.to_string();
  assert!(text.contains("`again`"), "{text}");
  assert!(text.contains("circular"), "{text}");
  // The error points at the `mod` declaration that closes the cycle.
  assert!(text.contains("api/mod.rs:2:"), "{text}");
}

#[test]
fn child_syntax_error_is_located_once() {
  let tmp = temp_dir("childsyntax");
  let root = &tmp.path;
  write_pkg(root, "childsyntax_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod broken;\n");
  write(root, "src/api/broken.rs", "pub fn broken( {\n");
  let err = generate(&config(root)).expect_err("child syntax error must fail");
  let text = err.to_string();
  // The child file location appears exactly once and the parent is not
  // prepended by `locate`.
  assert!(text.contains("broken.rs:1:"), "{text}");
  assert!(!text.contains("mod.rs:"), "{text}");
  // Paths stay host-independent.
  assert!(!text.contains('\\'), "{text}");
}

#[test]
fn sibling_modules_may_share_one_file() {
  let tmp = temp_dir("modshared");
  let root = &tmp.path;
  write_pkg(root, "modshared_demo", &[]);
  write(
    root,
    "src/api/mod.rs",
    "#[path = \"shared.rs\"]\npub mod a;\n#[path = \"shared.rs\"]\npub mod b;\n",
  );
  write(
    root,
    "src/api/shared.rs",
    "pub async fn ping() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );
  let report = generate(&config(root)).expect("sibling modules may share one file");
  assert_eq!(report.fn_cnt, 2);
}

#[test]
fn captcha_extractors_emit_proactive_req_cap_and_stream_cap() {
  let tmp = temp_dir("capgen");
  let root = &tmp.path;
  write_pkg(root, "capgen_demo", &[]);
  write(
    root,
    "src/api/mod.rs",
    "pub mod mixed;\npub mod cap_only;\n",
  );
  write(
    root,
    "src/api/mixed.rs",
    r#"use hix::{Ctx, Ext, Result, StreamTx};
use hix_captcha as challenge;
use challenge::Captcha as Cap;

pub async fn normal(ctx: &Ctx, name: String) -> Result<String> {
  let _ = ctx;
  Ok(name)
}

pub async fn guarded(_cap: Ext<hix_captcha::Captcha>, count: u32) -> Result<u32> {
  Ok(count)
}

pub async fn aliased(_cap: Ext<Cap>) -> Result<()> {
  Ok(())
}

pub async fn live(_tok: Ext<challenge::CaptchaToken>, tx: StreamTx<u32>) -> Result<()> {
  let _ = tx;
  Ok(())
}

mod auth {
  pub struct Captcha;
}

pub async fn custom_named(_c: Ext<auth::Captcha>) -> Result<()> {
  Ok(())
}
"#,
  );
  write(
    root,
    "src/api/cap_only.rs",
    r#"use hix::{Ext, Result, StreamTx};
use hix_captcha::{Captcha, CaptchaToken};

pub async fn clear(_cap: Ext<Captcha>) -> Result<()> {
  Ok(())
}

pub async fn watch(_tok: Ext<CaptchaToken>, tx: StreamTx<u32>) -> Result<()> {
  let _ = tx;
  Ok(())
}
"#,
  );
  generate(&config(root)).expect("captcha codegen");

  let mixed = read(root, "out/js/Mixed/api.js");
  assert!(
    mixed.contains("import req, { reqCap } from '@i18n.site/icode/hix/req.js'"),
    "{mixed}"
  );
  assert!(
    mixed.contains("import { streamCap } from '@i18n.site/icode/hix/stream.js'"),
    "{mixed}"
  );
  assert!(mixed.contains("normal = (name, opt_li) => req("), "{mixed}");
  assert!(
    mixed.contains("guarded = (count, opt_li) => reqCap("),
    "{mixed}"
  );
  assert!(
    mixed.contains("aliased = /*#__PURE__*/ reqCap.bind("),
    "{mixed}"
  );
  assert!(
    mixed.contains("live = /*#__PURE__*/ streamCap.bind("),
    "{mixed}"
  );
  assert!(
    mixed.contains("customNamed = /*#__PURE__*/ req.bind("),
    "{mixed}"
  );

  let cap_only = read(root, "out/js/CapOnly/api.js");
  assert!(
    cap_only.contains("import { reqCap } from '@i18n.site/icode/hix/req.js'"),
    "{cap_only}"
  );
  assert!(!cap_only.contains("import req,"), "{cap_only}");
  assert!(
    cap_only.contains("import { streamCap } from '@i18n.site/icode/hix/stream.js'"),
    "{cap_only}"
  );
  assert!(
    cap_only.contains("clear = /*#__PURE__*/ reqCap.bind("),
    "{cap_only}"
  );
  assert!(
    cap_only.contains("watch = /*#__PURE__*/ streamCap.bind("),
    "{cap_only}"
  );
}

#[test]
fn folder_module_submodules_merge_into_one_route_and_reject_duplicate_camel_names() {
  let tmp = temp_dir("folder_mod");
  let root = &tmp.path;
  write_pkg(root, "folder_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod user_profile;\n");
  write(
    root,
    "src/api/user_profile/mod.rs",
    "pub mod item;\n\npub async fn fetch_one() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );
  write(
    root,
    "src/api/user_profile/item.rs",
    "pub async fn save_badge() -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  let report = generate(&config(root)).expect("folder module");
  assert_eq!(report.route_cnt, 1);
  assert_eq!(report.fn_cnt, 2);

  let api_js = read(root, "out/js/UserProfile/api.js");
  assert!(api_js.contains("R = 'user_profile'"), "{api_js}");
  assert!(
    api_js.contains("fetchOne = /*#__PURE__*/ req.bind("),
    "{api_js}"
  );
  assert!(
    api_js.contains("saveBadge = /*#__PURE__*/ req.bind("),
    "{api_js}"
  );

  let mod_rs = read(root, "out/rs/mod.rs");
  assert!(
    mod_rs.contains(".put(\"/user_profile\", user_profile::service().with_cfg(cfg))"),
    "{mod_rs}"
  );
  let route_rs = read(root, "out/rs/user_profile.rs");
  assert!(
    route_rs.contains("use crate::api::user_profile::item::save_badge;"),
    "{route_rs}"
  );

  // Conflicting camelCase names across folder submodules must fail.
  write(
    root,
    "src/api/user_profile/item.rs",
    "pub async fn save_badge() -> hix::Result<()> {\n  Ok(())\n}\npub async fn fetchOne() -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  let err = generate(&config(root)).expect_err("duplicate camelCase name must fail");
  assert!(err.to_string().contains("fetchOne"), "{err}");
}

#[test]
fn reuse_across_two_routes_sinks_to_shared_dir_without_barrels() {
  let tmp = temp_dir("reuse_sink");
  let root = &tmp.path;
  write_pkg(root, "reuse_demo", &[]);
  write(root, "src/lib.rs", "pub mod api;\npub mod model;\n");
  write(
    root,
    "src/model.rs",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct SharedUser {
  pub id: u32,
}

pub type SharedUserAlias = SharedUser;

#[derive(Encode, Decode)]
pub struct PrivateOnly {
  pub tag: String,
}
"#,
  );
  write(root, "src/api/mod.rs", "pub mod comp_a;\npub mod comp_b;\n");
  write(
    root,
    "src/api/comp_a.rs",
    r#"use crate::model::{PrivateOnly, SharedUser};

pub async fn get_a(u: SharedUser, p: PrivateOnly) -> hix::Result<SharedUser> {
  let _ = (u, p);
  todo!()
}

pub async fn opt_ping(v: Option<Vec<u32>>) -> hix::Result<u32> {
  Ok(v.map_or(0, |x| x.len() as u32))
}
"#,
  );
  write(
    root,
    "src/api/comp_b.rs",
    r#"use crate::model::SharedUserAlias;

pub async fn get_b(u: SharedUserAlias) -> hix::Result<SharedUserAlias> {
  Ok(u)
}

pub async fn opt_pong(v: Option<Vec<u32>>) -> hix::Result<()> {
  let _ = v;
  Ok(())
}
"#,
  );

  generate(&config(root)).expect("reuse sink");

  assert!(root.join("out/js/api/model/SharedUserE.js").is_file());
  assert!(root.join("out/js/api/model/SharedUserD.js").is_file());
  assert!(root.join("out/js/api/model/SharedUser.js").is_file());
  assert!(root.join("out/js/api/model/SharedUser.d.ts").is_file());
  assert!(!root.join("out/js/api/model/SharedUserAliasE.js").exists());
  assert!(!root.join("out/js/api/model/SharedUserAliasD.js").exists());
  assert!(!root.join("out/js/api/model/PrivateOnlyE.js").exists());
  assert!(!root.join("out/js/api/model/PrivateOnly.d.ts").exists());
  assert!(root.join("out/js/api/_e.js").is_file());

  let comp_a = read(root, "out/js/CompA/api.js");
  assert!(
    comp_a.contains("import SharedUserD from '../api/model/SharedUserD.js'"),
    "{comp_a}"
  );
  assert!(
    comp_a.contains("import SharedUserE from '../api/model/SharedUserE.js'"),
    "{comp_a}"
  );
  assert!(comp_a.contains("from '../api/_e.js'"), "{comp_a}");
  assert!(comp_a.contains("PrivateOnlyE = /*#__PURE__*/"), "{comp_a}");
  assert!(comp_a.contains("PRIVATE_ONLY_TAG = 0"), "{comp_a}");

  let comp_b = read(root, "out/js/CompB/api.js");
  assert!(
    comp_b.contains("import SharedUserD from '../api/model/SharedUserD.js'"),
    "{comp_b}"
  );
  assert!(
    comp_b.contains("import SharedUserE from '../api/model/SharedUserE.js'"),
    "{comp_b}"
  );
  assert!(!comp_b.contains("SharedUserAliasE"), "{comp_b}");
}

#[test]
fn uid_import_in_generated_dispatcher() {
  let tmp = temp_dir("uid");
  let root = &tmp.path;
  write_pkg(root, "uid_demo", &[]);
  write(root, "src/api/mod.rs", "pub mod account;\n");
  write(
    root,
    "src/api/account.rs",
    r#"use hix::Result;
use hix_cookie::Uid;
use hix_cookie as session;
use session::Uid as Current;

pub async fn me(Uid(uid): Uid) -> Result<u64> {
  Ok(uid)
}

pub async fn chained(Current(uid_or_0): Current) -> Result<u64> {
  Ok(uid_or_0)
}

pub async fn guest(uid_or_0: Uid) -> Result<u64> {
  Ok(uid_or_0.into())
}

pub async fn strict(_uid_or_0: Uid) -> Result<u64> {
  Ok(_uid_or_0.into())
}

pub async fn current(session::Uid(uid): session::Uid, value: u64) -> Result<u64> {
  Ok(uid + value)
}
"#,
  );
  generate(&config(root)).expect("uid codegen");
  let rs = read(root, "out/rs/account.rs");
  assert!(rs.contains("use hix_cookie::Uid;"), "{rs}");
  assert_eq!(rs.matches("Uid::require(&_ctx)").count(), 3, "{rs}");
  assert_eq!(rs.matches("Uid::or_0(&_ctx)").count(), 2, "{rs}");
  assert!(rs.contains("me(v0)"), "{rs}");
  assert!(rs.contains("current(v0, a0.value)"), "{rs}");
  assert!(!rs.contains("hix::Ext"), "{rs}");
  let js = read(root, "out/js/Account/api.js");
  assert!(js.contains("me = /*#__PURE__*/ req.bind("), "{js}");

  // A binding rename must update access control even though the Rust type is unchanged.
  let source = read(root, "src/api/account.rs").replace("uid_or_0", "uid");
  write(root, "src/api/account.rs", &source);
  generate(&config(root)).expect("regenerate after requiring sign-in");
  let rs = read(root, "out/rs/account.rs");
  assert_eq!(rs.matches("Uid::require(&_ctx)").count(), 5, "{rs}");
  assert!(!rs.contains("Uid::or_0"), "{rs}");
  assert_eq!(read(root, "out/js/Account/api.js"), js);
}

#[test]
fn uid_cannot_use_ext() {
  let tmp = temp_dir("uid_ext");
  let root = &tmp.path;
  write_pkg(root, "uid_demo", &[]);
  for ty in ["Uid", "Current", "(Current)", "hix_cookie::Uid"] {
    write(
      root,
      "src/api/mod.rs",
      &format!(
        r#"use hix::{{Ext, Result}};
use hix_cookie::Uid;
use hix_cookie::Uid as Current;
pub async fn me(_uid: Ext<{ty}>) -> Result<()> {{ Ok(()) }}
"#,
      ),
    );
    let err = generate(&config(root)).expect_err("Uid must be passed by value");
    assert!(err.to_string().contains("Uid(uid): Uid"), "{err}");
  }
}

#[test]
fn local_uid_is_a_business_argument() {
  let tmp = temp_dir("local_uid");
  let root = &tmp.path;
  write_pkg(root, "uid_demo", &[]);
  write(
    root,
    "src/api/mod.rs",
    r#"use hix::Result;
pub type Uid = u64;
pub mod ext {
  pub mod hix_cookie {
    pub type Uid = u64;
  }
}
pub async fn read(uid_or_0: Uid, other: ext::hix_cookie::Uid) -> Result<u64> { Ok(uid_or_0 + other) }
"#,
  );
  generate(&config(root)).expect("local Uid");
  let rs = read(root, "out/rs/root.rs");
  assert!(rs.contains("read(a0.uid_or_0, a0.other)"), "{rs}");
  assert!(!rs.contains("extract::<"), "{rs}");
}
