//! Compiles and runs the generated Rust dispatcher inside a real crate.

mod common;

use std::{fs, path::Path};

use common::{run_proc, temp_dir, write, write_pkg};
use higen::{Config, generate};

/// Reads one stable function id from the generated enum.
fn func_id(func_rs: &str, variant: &str) -> u32 {
  for line in func_rs.lines() {
    let line = line.trim();
    let Some(rest) = line.strip_prefix(variant) else {
      continue;
    };
    let Some(rest) = rest.strip_prefix(" = ") else {
      continue;
    };
    let Some(num) = rest.strip_suffix(',') else {
      continue;
    };
    return num.parse().unwrap_or(0);
  }
  0
}

/// Renders one filesystem path for a TOML string.
///
/// `canonicalize` returns verbatim `\\?\` paths on Windows, whose backslashes
/// are invalid inside a TOML basic string; forward slashes are accepted by
/// Cargo on every platform.
fn toml_path(path: &Path) -> String {
  let raw = path.display().to_string();
  let body = raw
    .strip_prefix(r"\\?\UNC\")
    .map(|rest| format!(r"\\{rest}"))
    .or_else(|| raw.strip_prefix(r"\\?\").map(str::to_owned))
    .unwrap_or_else(|| raw.clone());
  body.replace('\\', "/")
}

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn generated_dispatcher_compiles_and_runs() {
  let tmp = temp_dir("fixture");
  let root = &tmp.path;
  write_pkg(root, "fixture_api", &[]);
  let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("..")
    .canonicalize()
    .expect("repo root");
  let hio_srv_path = repo.join("..").join("hio/http/srv");
  assert!(hio_srv_path.is_dir(), "missing {}", hio_srv_path.display());
  write(
    root,
    "Cargo.toml",
    &format!(
      "[package]\nname = \"fixture_api\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nhix = {{ path = \"{}\" }}\nhio_srv = {{ path = \"{}\" }}\nicode = \"0.1.1\"\n",
      toml_path(&repo.join("core")),
      toml_path(&hio_srv_path)
    ),
  );
  write(root, "src/lib.rs", "pub mod api;\npub mod model;\n");
  write(
    root,
    "src/model.rs",
    r#"#[derive(icode::Encode, icode::Decode)]
pub struct User {
  pub id: u32,
}
"#,
  );
  write(root, "src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "src/api/route.rs",
    r#"use std::borrow::Cow;

use crate::model::User;

#[derive(icode::Encode, icode::Decode)]
pub struct MyErr {
  pub code: u32,
}

pub async fn get(u: User) -> hix::Result<User, MyErr> {
  Ok(u)
}

pub async fn set(_cookie: hix::SetCookie, u: User) -> hix::Result<User> {
  Ok(u)
}

pub async fn cow(name: Cow<'_, str>) -> hix::Result<String> {
  Ok(name.into_owned())
}

pub async fn stream(
  _tx: hix::StreamTx<String>,
  prompt: String,
) -> hix::Result<(), MyErr> {
  let _ = prompt;
  Ok(())
}

pub async fn wire(ok: core::result::Result<u32, MyErr>) -> hix::Result<u32> {
  Ok(ok.unwrap_or(0))
}

pub async fn wire_stream(
  _tx: hix::StreamTx<core::result::Result<u32, MyErr>>,
) -> hix::Result<()> {
  Ok(())
}
"#,
  );
  let cfg = Config::new(root.join("src/api"), root.join("src/gen"), root.join("js"));
  generate(&cfg).expect("generate");
  let route_rs = fs::read_to_string(root.join("src/gen/route.rs")).expect("route.rs");
  assert!(
    route_rs.contains("struct __RouteCowArgs<'a>"),
    "Cow wrapper must borrow the request: {route_rs}"
  );
  assert!(route_rs.contains("name: Cow<'a, str>"), "{route_rs}");
  assert!(
    route_rs.contains("use core::result::Result;"),
    "wire Result must import the core type: {route_rs}"
  );
  assert!(
    route_rs.contains("ok: Result<u32, MyErr>"),
    "wire Result argument must keep its core type: {route_rs}"
  );
  assert!(
    route_rs.contains("tx.stream_tx_fmt::<Result<u32, MyErr>>("),
    "wire Result stream element must keep its core type: {route_rs}"
  );
  assert!(
    !route_rs.contains("hix::Result<u32, MyErr>"),
    "wire Result must not use the framework alias: {route_rs}"
  );
  let func_rs = fs::read_to_string(root.join("src/gen/func.rs")).expect("func.rs");
  let set_id = func_id(&func_rs, "RouteSet");
  assert!(set_id > 0, "missing RouteSet id");
  let stream_id = func_id(&func_rs, "RouteStream");

  write(
    root,
    "src/lib.rs",
    &format!(
      r#"pub mod api;
pub mod model;

#[path = "gen/mod.rs"]
pub mod r#gen;

#[cfg(test)]
mod fixture_test {{
  use hix::{{RpcHandler, RpcService}};

  #[test]
  fn dispatch_surface() {{
    let handler = crate::r#gen::route::Service;
    let _service = RpcService::new(crate::r#gen::route::Service);
    let _mounted = crate::r#gen::mount(hio_srv::Router::new());
    let _mounted_cfg = crate::r#gen::mount_with(hio_srv::Router::new(), hix::RpcCfg::default());
    assert!(!handler.writes_head(9999));
    assert!(handler.writes_head({set_id}));
    let meta = handler.func_meta({stream_id}).expect("func_meta");
    assert_eq!(meta.name, "route::stream");
    assert_eq!(meta.target, "hix::route");
    assert!(meta.is_stream);
  }}
}}
"#
    ),
  );

  let arg_li = vec![
    "test".to_owned(),
    "--no-run".to_owned(),
    "--message-format=json".to_owned(),
    "--offline".to_owned(),
    "--manifest-path".to_owned(),
    root.join("Cargo.toml").display().to_string(),
    "--target-dir".to_owned(),
    root.join("target").display().to_string(),
  ];
  let out = run_proc(Path::new("cargo"), &arg_li, Some(root)).ok("cargo build fixture");
  let bin = out
    .lines()
    .filter_map(|line| {
      let idx = line.find("\"executable\":\"")?;
      let rest = &line[idx + "\"executable\":\"".len()..];
      let end = rest.find('"')?;
      let path = &rest[..end];
      (!path.is_empty()).then(|| path.to_owned())
    })
    .next_back()
    .expect("cargo emitted no test executable");
  assert!(
    Path::new(&bin).is_file(),
    "missing fixture test binary: {bin}"
  );
  run_proc(Path::new(&bin), &[], Some(root)).ok("generated dispatcher");
}

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn generated_log_formatters_compile_and_redact() {
  let tmp = temp_dir("fixture_fmt");
  let root = &tmp.path;
  write_pkg(root, "fixture_fmt_api", &[]);
  let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("..")
    .canonicalize()
    .expect("repo root");
  let hio_srv_path = repo.join("..").join("hio/http/srv");
  write(
    root,
    "Cargo.toml",
    &format!(
      "[package]\nname = \"fixture_fmt_api\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nhix = {{ path = \"{}\" }}\nhio_srv = {{ path = \"{}\" }}\nicode = \"0.1.1\"\n",
      toml_path(&repo.join("core")),
      toml_path(&hio_srv_path)
    ),
  );
  write(
    root,
    "src/lib.rs",
    "#![deny(warnings)]\npub mod api;\npub mod generic;\npub mod model;\n",
  );
  write(
    root,
    "src/generic.rs",
    r#"#[derive(icode::Encode, icode::Decode)]
pub struct Inner<T> {
  pub val: T,
}

#[derive(icode::Encode, icode::Decode)]
pub struct Outer<T> {
  pub inner: Inner<T>,
}
"#,
  );
  write(
    root,
    "src/model.rs",
    r#"#[derive(Debug, icode::Encode, icode::Decode)]
pub struct SecretBox {
  hidden: u32,
}

#[derive(Debug, icode::Encode, icode::Decode)]
pub struct PrivTokenBox {
  token: String,
  visible: u32,
}

#[derive(icode::Encode, icode::Decode)]
pub struct OpaqueBox {
  hidden: u32,
}

#[derive(icode::Encode, icode::Decode)]
pub struct Page<T> {
  pub item_li: Vec<T>,
  pub total: u64,
}

#[derive(icode::Encode, icode::Decode)]
pub enum AuthKind {
  Anon,
  Pair(String, #[icode(skip)] u32),
  Session {
    user: String,
    token: String,
    #[icode(skip)]
    cached: bool,
  },
}
"#,
  );
  write(root, "src/api/mod.rs", "pub mod auth;\n");
  write(
    root,
    "src/api/auth.rs",
    r#"use crate::generic::Outer;
use crate::model::{AuthKind, OpaqueBox, Page, PrivTokenBox, SecretBox};

#[derive(icode::Encode, icode::Decode)]
pub enum AuthErr {
  Denied { reason: String, secret: String },
}

#[derive(icode::Encode, icode::Decode)]
pub struct LocalItem {
  pub tag: String,
}

pub async fn login(
  kind: AuthKind,
  page: Page<SecretBox>,
  priv_tok: PrivTokenBox,
  opaque: OpaqueBox,
  nested: Outer<LocalItem>,
  unit_res: Result<(), ()>,
  opt_opaque: Option<OpaqueBox>,
  pwd: String,
) -> hix::Result<(), AuthErr> {
  let _ = (kind, page, priv_tok, opaque, nested, unit_res, opt_opaque, pwd);
  Ok(())
}

pub async fn secret_only(pwd: String, token: String) -> hix::Result<()> {
  let _ = (pwd, token);
  Ok(())
}

pub async fn events(tx: hix::StreamTx<AuthKind>) -> hix::Result<()> {
  let _ = tx;
  Ok(())
}
"#,
  );
  let cfg = Config::new(root.join("src/api"), root.join("src/gen"), root.join("js"));
  generate(&cfg).expect("generate");
  let auth_rs = fs::read_to_string(root.join("src/gen/auth.rs")).expect("auth.rs");
  assert!(auth_rs.contains("buf.debug_val(__val)"), "{auth_rs}");
  assert!(auth_rs.contains("buf.raw(\"PrivTokenBox\")"), "{auth_rs}");
  assert!(auth_rs.contains("buf.raw(\"OpaqueBox\")"), "{auth_rs}");
  assert!(auth_rs.contains("buf.struct_val(\"Outer\""), "{auth_rs}");
  assert!(auth_rs.contains("buf.struct_val(\"Inner\""), "{auth_rs}");
  assert!(
    auth_rs.contains("buf.struct_val(\"LocalItem\""),
    "{auth_rs}"
  );
  assert!(auth_rs.contains("__f.redacted(\"token\")"), "{auth_rs}");
  assert!(auth_rs.contains("__s.redacted(\"pwd\")"), "{auth_rs}");
  assert!(auth_rs.contains("__f.redacted(\"secret\")"), "{auth_rs}");
  assert!(auth_rs.contains("buf.struct_val(\"Page\""), "{auth_rs}");

  let func_rs = fs::read_to_string(root.join("src/gen/func.rs")).expect("func.rs");
  let login_id = func_id(&func_rs, "AuthLogin");
  let events_id = func_id(&func_rs, "AuthEvents");

  write(
    root,
    "src/lib.rs",
    &format!(
      r#"#![deny(warnings)]
pub mod api;
pub mod generic;
pub mod model;

#[path = "gen/mod.rs"]
pub mod r#gen;

#[cfg(test)]
mod fmt_test {{
  use hix::RpcHandler;

  #[test]
  fn metadata_and_service_compile() {{
    let svc = crate::r#gen::auth::Service;
    let meta = svc.func_meta({login_id}).expect("func login");
    assert_eq!(meta.target, "hix::auth");
    assert!(meta.file.as_deref() == Some("src/api/auth.rs"));
    let stream_meta = svc.func_meta({events_id}).expect("func events");
    assert!(stream_meta.is_stream);
  }}
}}
"#
    ),
  );

  let arg_li = vec![
    "test".to_owned(),
    "--no-run".to_owned(),
    "--message-format=json".to_owned(),
    "--offline".to_owned(),
    "--manifest-path".to_owned(),
    root.join("Cargo.toml").display().to_string(),
    "--target-dir".to_owned(),
    root.join("target").display().to_string(),
  ];
  let out = run_proc(Path::new("cargo"), &arg_li, Some(root)).ok("cargo build fixture_fmt");
  let bin = out
    .lines()
    .filter_map(|line| {
      let idx = line.find("\"executable\":\"")?;
      let rest = &line[idx + "\"executable\":\"".len()..];
      let end = rest.find('"')?;
      let path = &rest[..end];
      (!path.is_empty()).then(|| path.to_owned())
    })
    .next_back()
    .expect("cargo emitted no test executable");
  run_proc(Path::new(&bin), &[], Some(root)).ok("generated formatters");
}
