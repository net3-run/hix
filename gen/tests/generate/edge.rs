//! Edge cases of name resolution, defaults and output layout.

use std::{
  env::{split_paths, var_os},
  path::{Path, PathBuf},
};

use higen::generate;

use crate::common::{
  Capture, TempDir, config, read, route_pkg, run_proc, temp_dir, write, write_pkg,
};

#[test]
fn hyphenated_workspace_crate_resolves() {
  let tmp = temp_dir("hyphen");
  let root = &tmp.path;
  write(
    root,
    "Cargo.toml",
    "[workspace]\nresolver = \"3\"\nmembers = [\"ty\", \"api\"]\n",
  );
  write(
    root,
    "ty/Cargo.toml",
    "[package]\nname = \"ws-ty\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
  );
  write(root, "ty/src/lib.rs", "pub mod model;\n");
  write(
    root,
    "ty/src/model.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct Shared {\n  pub id: u32,\n}\n",
  );
  write(
    root,
    "api/Cargo.toml",
    "[package]\nname = \"ws-api\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
  );
  write(root, "api/src/lib.rs", "pub mod api;\n");
  write(root, "api/src/api/mod.rs", "pub mod route;\n");
  write(
    root,
    "api/src/api/route.rs",
    "use ws_ty::model::Shared;\n\npub async fn get(v: Shared) -> hix::Result<Shared> {\n  Ok(v)\n}\n",
  );
  generate(&config(&root.join("api"))).expect("hyphenated crate");
  assert!(!root.join("api/out/js/api.hix").exists());
  let js = read(root, "api/out/js/Route.hix/api.js");
  assert!(js.contains("SharedE = /*#__PURE__*/"), "{js}");
  assert!(js.contains("SharedD = /*#__PURE__*/"), "{js}");
  let rs = read(root, "api/out/rs/route.rs");
  assert!(rs.contains("use ws_ty::model::Shared;"), "{rs}");
}

#[test]
fn private_mod_and_fn_are_not_route() {
  let tmp = temp_dir("private");
  let root = &tmp.path;
  write_pkg(root, "private_demo");
  write(root, "src/api/mod.rs", "pub mod route;\nmod internal;\n");
  write(
    root,
    "src/api/internal.rs",
    "pub async fn hidden() -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  write(
    root,
    "src/api/route.rs",
    "pub async fn visible() -> hix::Result<()> {\n  Ok(())\n}\n\npub(crate) async fn also_hidden() -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  let report = generate(&config(root)).expect("generate");
  assert_eq!(report.fn_cnt, 1);
  let func = read(root, "out/rs/func.rs");
  assert!(!func.contains("Hidden"), "{func}");
  assert!(func.contains("RouteVisible"), "{func}");
  assert!(!root.join("out/js/Internal.hix").exists());
}

#[test]
fn child_module_path_resolves_from_root() {
  let tmp = temp_dir("modpath");
  let root = &tmp.path;
  write_pkg(root, "modpath_demo");
  write(
    root,
    "src/api/mod.rs",
    "pub mod model;\n\npub async fn root_get(u: model::User) -> hix::Result<()> {\n  let _ = u;\n  Ok(())\n}\n",
  );
  write(
    root,
    "src/api/model.rs",
    "use icode::{Decode, Encode};\n\n#[derive(Encode, Decode)]\npub struct User {\n  pub id: u32,\n}\n",
  );
  let report = generate(&config(root)).expect("generate");
  assert_eq!(report.fn_cnt, 1);
  let rs = read(root, "out/rs/root.rs");
  assert!(rs.contains("use crate::api::model::User;"), "{rs}");
}

#[test]
fn recursive_type_is_rejected() {
  let tmp = route_pkg(
    "cycle_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Node {
  pub v: u32,
  pub next: Option<Box<Node>>,
}

pub async fn get() -> hix::Result<Node> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  let err = generate(&config(root)).expect_err("cycle must fail");
  let text = err.to_string();
  assert!(text.contains("circular type reference"), "{text}");
  assert!(text.contains("route.rs:4:"), "{text}");
}

#[test]
fn route_named_ty_does_not_conflict_without_ty_barrel() {
  let tmp = temp_dir("conflict");
  let root = &tmp.path;
  write_pkg(root, "conflict_demo");
  write(root, "src/api/mod.rs", "pub mod ty;\n");
  write_route(root, "ty");
  generate(&config(root)).expect("route named ty must succeed without ty.d.ts barrel");
  assert!(root.join("out/js/Ty.hix/api.js").is_file());
  assert!(root.join("out/js/Ty.hix/api.d.ts").is_file());
}

/// Asserts that a rejected generation left neither output tree behind.
fn assert_no_output(root: &Path) {
  assert!(!root.join("out/rs").exists(), "no Rust output on failure");
  assert!(!root.join("out/js").exists(), "no JS output on failure");
}

/// Writes one route module holding a single `ping` function.
fn write_route(root: &Path, name: &str) {
  write(
    root,
    &format!("src/api/{name}.rs"),
    "pub async fn ping() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );
}

#[test]
fn route_case_conflict_is_rejected() {
  // The explicit path keeps Mod.rs from folding into mod.rs on case-insensitive hosts.
  for (name, module, route, file, reserved) in [
    (
      "casefold_demo",
      "pub mod Func;\n",
      "Func",
      "Func.rs",
      "func.rs",
    ),
    (
      "modfold_demo",
      "#[path = \"Mod/mod.rs\"]\npub mod Mod;\n",
      "Mod/mod",
      "Mod.rs",
      "mod.rs",
    ),
  ] {
    let tmp = temp_dir(name);
    let root = &tmp.path;
    write_pkg(root, name);
    write(root, "src/api/mod.rs", module);
    write_route(root, route);
    let text = generate(&config(root)).expect_err(name).to_string();
    assert!(text.contains("generated output path conflict"), "{text}");
    assert!(text.contains(file), "{text}");
    assert!(text.contains(reserved), "{text}");
    assert_no_output(root);
  }
}

#[test]
fn route_name_does_not_collide_with_shared_subdir_type() {
  let tmp = temp_dir("tyfold");
  let root = &tmp.path;
  write_pkg(root, "tyfold_demo");
  write(root, "src/api/mod.rs", "pub mod r;\npub mod route;\n");
  write(
    root,
    "src/api/r.rs",
    "use icode::{Decode, Encode};\n#[derive(Encode, Decode)]\npub struct Bar { pub v: u32 }\n",
  );
  write(
    root,
    "src/api/route.rs",
    "pub async fn get(_v: super::r::Bar) -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  generate(&config(root)).expect("single route inlines local type");
  let dts = read(root, "out/js/Route.hix/api.d.ts");
  assert!(dts.contains("export type Bar ="), "{dts}");
  assert!(!root.join("out/js/api.hix").exists());

  write(
    root,
    "src/api/mod.rs",
    "pub mod other;\npub mod r;\npub mod route;\n",
  );
  write(
    root,
    "src/api/other.rs",
    "pub async fn ping(_v: super::r::Bar) -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  generate(&config(root)).expect("shared type sinks under shared dir without collision");
  assert!(root.join("out/js/api.hix/r/Bar.d.ts").is_file());
  assert!(root.join("out/js/Route.hix/api.js").is_file());
  assert!(root.join("out/js/Other.hix/api.js").is_file());
}

#[test]
fn route_name_colliding_with_shared_dir_is_rejected() {
  let tmp = temp_dir("roottype");
  let root = &tmp.path;
  write_pkg(root, "roottype_demo");
  write(
    root,
    "src/api/mod.rs",
    "use icode::{Decode, Encode};\n\npub mod demo;\n\n#[derive(Encode, Decode)]\npub struct Demo {\n  pub v: u32,\n}\n",
  );
  write(
    root,
    "src/api/demo.rs",
    "use super::Demo;\n\npub async fn ping(v: Demo) -> hix::Result<u32> {\n  Ok(v.v)\n}\n",
  );
  generate(&config(root)).expect("single-route Demo inlines cleanly");
  assert!(root.join("out/js/Demo.hix/api.js").is_file());
  assert!(root.join("out/js/Demo.hix/api.d.ts").is_file());

  let tmp_clash = temp_dir("sharedclash");
  let clash_root = &tmp_clash.path;
  write_pkg(clash_root, "sharedclash_demo");
  write(clash_root, "src/api/mod.rs", "pub mod api;\n");
  write_route(clash_root, "api");
  let err = generate(&config(clash_root)).expect_err("route colliding with shared dir must fail");
  let text = err.to_string();
  assert!(
    text.contains("collides with shared directory `api.hix`"),
    "{text}"
  );
  assert_no_output(clash_root);
}

#[test]
fn non_ascii_output_path_is_rejected() {
  let tmp = temp_dir("nonascii");
  let root = &tmp.path;
  write_pkg(root, "nonascii_demo");
  // An inline module keeps the fixture itself writable on case-insensitive
  // hosts, where `Ä.rs` and `ä.rs` could not coexist.
  write(
    root,
    "src/api/mod.rs",
    "pub mod Ä {\n  pub async fn ping() -> hix::Result<u32> {\n    Ok(1)\n  }\n}\n",
  );
  let err = generate(&config(root)).expect_err("non-ASCII output path must fail");
  let text = err.to_string();
  assert!(text.contains("is not ASCII"), "{text}");
  assert!(text.contains("Ä.rs"), "{text}");
  assert_no_output(root);
}

#[test]
fn elided_cow_lifetime_borrows_from_the_request() {
  let tmp = route_pkg(
    "cow_elided_demo",
    r#"use std::borrow::Cow;

pub async fn get(name: Cow<str>) -> hix::Result<String> {
  Ok(name.into_owned())
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("name: Cow<'a, str>"), "{rs}");
  assert!(rs.contains("struct __RouteGetArgs<'a>"), "{rs}");
}

#[test]
fn explicit_cow_lifetime_is_rejected() {
  let tmp = route_pkg(
    "cow_lifetime_demo",
    r#"use std::borrow::Cow;

pub async fn get(name: Cow<'static, str>) -> hix::Result<()> {
  let _ = name;
  Ok(())
}
"#,
  );
  let root = &tmp.path;
  let err = generate(&config(root)).expect_err("explicit Cow lifetime must fail");
  let text = err.to_string();
  assert!(
    text.contains("`Cow` arguments are borrowed from the request"),
    "{text}"
  );
  assert!(text.contains("route.rs:3:"), "{text}");
  assert_no_output(root);
}

#[test]
fn fixed_array_default_uses_repeat() {
  let tmp = route_pkg(
    "repeat_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Batch {
  #[icode(default)]
  pub a: [u8; 4],
}

pub async fn get() -> hix::Result<Batch> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("Array(4).fill(0)"), "{js}");
  assert!(!js.contains("BatchE"), "{js}");
}

#[test]
fn function_named_tx_is_aliased() {
  let tmp = route_pkg(
    "shadow_demo",
    "pub async fn tx() -> hix::Result<()> {\n  Ok(())\n}\n",
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("use crate::api::route::tx as tx_2;"), "{rs}");
  assert!(rs.contains("tx_2().await"), "{rs}");
}

#[test]
fn enum_default_variant_is_used_in_js_default() {
  let tmp = route_pkg(
    "enumdef_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode, Default)]
pub enum Mode {
  Off,
  #[default]
  Auto,
}

#[derive(Encode, Decode)]
pub struct S {
  #[icode(default)]
  pub mode: Mode,
}

pub async fn get() -> hix::Result<S> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("def(ModeD, 1)"), "{js}");
  assert!(!js.contains("SE ="), "{js}");
}

#[test]
fn mixed_enum_default_uses_the_tagged_array_shape() {
  let tmp = route_pkg(
    "mixedenumdef_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode, Default)]
pub enum E {
  #[default]
  A,
  B(u32),
}

#[derive(Encode, Decode)]
pub struct S {
  #[icode(default)]
  pub e: E,
}

pub async fn get() -> hix::Result<S> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let dec = read(root, "out/js/Route.hix/api.js");
  assert!(dec.contains("() => [0])"), "{dec}");
  assert!(!dec.contains("() => 0)"), "{dec}");
  assert!(!dec.contains("SE ="), "{dec}");
}

#[test]
fn bigint_array_default_keeps_suffix() {
  let tmp = route_pkg(
    "bigdefault_demo",
    r#"use icode::{Decode, Encode};

pub type Big = u64;

#[derive(Encode, Decode)]
pub struct B {
  #[icode(default = [1, 2])]
  pub a: [Big; 2],
}

pub async fn get() -> hix::Result<B> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  let mut cfg = config(root);
  cfg.bigint_type_li = vec!["Big".to_owned()];
  generate(&cfg).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("[1n, 2n]"), "{js}");
}

#[test]
fn generic_default_argument_is_used() {
  let tmp = route_pkg(
    "genericdef_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct G<T = u32> {
  pub v: T,
}

pub async fn get(g: G) -> hix::Result<()> {
  let _ = g;
  Ok(())
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("G_u32E = /*#__PURE__*/"), "{js}");
  assert!(!js.contains("G_u32D"), "{js}");
}

#[test]
fn user_type_named_state_is_not_framework() {
  let tmp = route_pkg(
    "nameshadow_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct State {
  pub v: u32,
}

pub async fn get(s: State) -> hix::Result<()> {
  let _ = s;
  Ok(())
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let rs = read(root, "out/rs/route.rs");
  assert!(
    rs.contains("use crate::api::route::State as State_2;"),
    "{rs}"
  );
  assert!(rs.contains("icode::decode::<State_2>(&_arg)"), "{rs}");
  assert!(!rs.contains("extract::<State>"), "{rs}");
}

#[test]
fn framework_crate_path_wins_over_workspace_resolution() {
  let tmp = temp_dir("fwcrate");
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
    "pub struct Ctx;\npub struct Ext<T>(pub T);\npub struct State;\n",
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
    r#"use hix::{Ctx, Ext};

#[derive(icode::Encode, icode::Decode)]
pub struct Auth {
  pub id: u32,
}

pub async fn get(_ctx: &Ctx, Ext(_auth): Ext<Auth>) -> hix::Result<()> {
  Ok(())
}
"#,
  );
  generate(&config(&root.join("api"))).expect("framework crate");
  let rs = read(root, "api/out/rs/route.rs");
  assert!(rs.contains("extract::<Auth>()"), "{rs}");
  assert!(rs.contains("Ext(v1)"), "{rs}");
}

#[test]
fn raw_identifier_is_normalized() {
  let tmp = route_pkg(
    "rawident_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Raw {
  pub r#type: u32,
}

#[derive(Encode, Decode)]
pub enum RawKind {
  r#type,
  Other,
}

pub async fn get(_r: Raw) -> hix::Result<RawKind> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let dts = read(root, "out/js/Route.hix/api.d.ts");
  assert!(dts.contains("export declare const"), "{dts}");
  assert!(dts.contains("RAW_TYPE: 0"), "{dts}");
  assert!(dts.contains("type: number"), "{dts}");
  assert!(!dts.contains("r#"), "{dts}");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("RAW_TYPE = 0"), "{js}");
  assert!(js.contains("RAW_KIND_TYPE = 0"), "{js}");
  assert!(js.contains("RAW_KIND_OTHER = 1"), "{js}");
}

#[test]
fn repeat_and_char_default_is_emitted() {
  let tmp = route_pkg(
    "repeatchar_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Batch {
  #[icode(default = [0; 4])]
  pub a: [u8; 4],
  #[icode(default = 'x')]
  pub c: char,
}

pub async fn get() -> hix::Result<Batch> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("Array(4).fill(0)"), "{js}");
  assert!(js.contains("120"), "{js}");
}

#[test]
fn unit_tail_variant_comma_precedes_the_newline() {
  let tmp = route_pkg(
    "enutrail_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub enum E {
  A(u32),
  None,
}

pub async fn get() -> hix::Result<E> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("/* 1 None */ ,\n"), "{js}");
}

#[test]
fn manual_default_is_rejected() {
  let tmp = route_pkg(
    "manualdefault_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct Cfg {
  pub retry: u32,
}

impl Default for Cfg {
  fn default() -> Self {
    Self { retry: 3 }
  }
}

#[derive(Encode, Decode)]
pub struct Req {
  #[icode(default)]
  pub cfg: Cfg,
}

pub async fn get() -> hix::Result<Req> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  let err = generate(&config(root)).expect_err("manual Default must fail");
  let text = err.to_string();
  assert!(text.contains("does not derive `Default`"), "{text}");
  assert!(text.contains("route.rs:16:"), "{text}");
}

#[test]
fn enum_default_requires_exactly_one_variant() {
  let tmp = route_pkg(
    "enumnodefault_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode, Default)]
pub enum Mode {
  Off,
  Auto,
}

#[derive(Encode, Decode)]
pub struct S {
  #[icode(default)]
  pub mode: Mode,
}

pub async fn get() -> hix::Result<S> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  let err = generate(&config(root)).expect_err("missing #[default] must fail");
  let text = err.to_string();
  assert!(text.contains("exactly one variant `#[default]`"), "{text}");
  assert!(text.contains("route.rs:11:"), "{text}");
}

#[test]
fn result_default_is_rejected() {
  let tmp = route_pkg(
    "resultdefault_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct S {
  #[icode(default)]
  pub v: Result<u32, u32>,
}

pub async fn get() -> hix::Result<S> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  let err = generate(&config(root)).expect_err("Result default must fail");
  let text = err.to_string();
  assert!(text.contains("`Result` has no `Default`"), "{text}");
  assert!(text.contains("route.rs:5:"), "{text}");
}

#[test]
fn inner_literal_default_is_not_part_of_std_default() {
  let tmp = route_pkg(
    "innerliteral_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode, Default)]
pub struct Cfg {
  #[icode(default = 5)]
  pub x: u32,
}

#[derive(Encode, Decode)]
pub struct Req {
  #[icode(default)]
  pub cfg: Cfg,
}

pub async fn get() -> hix::Result<Req> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(
    js.contains("defFn(CfgD, /*#__NO_SIDE_EFFECTS__*/ () => [0])"),
    "{js}"
  );
}

#[test]
fn alias_default_still_recurses_to_primitive() {
  let tmp = route_pkg(
    "aliasdefault_demo",
    r#"use icode::{Decode, Encode};

pub type Id = u32;

#[derive(Encode, Decode)]
pub struct S {
  #[icode(default)]
  pub id: Id,
}

pub async fn get() -> hix::Result<S> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("def(IdD, 0)"), "{js}");
}

#[test]
fn static_borrow_alias_is_rejected() {
  for (name, ty, reason) in [
    (
      "aliascowstatic_demo",
      "std::borrow::Cow<'static, str>",
      "Cow",
    ),
    ("aliasstaticref_demo", "&'static str", "explicit lifetime"),
  ] {
    let source = format!(
      r#"pub type Name = {ty};

pub async fn show(name: Name) -> hix::Result<u32> {{
  Ok(name.len() as u32)
}}
"#
    );
    let tmp = route_pkg(name, &source);
    let root = &tmp.path;
    let text = generate(&config(root)).expect_err(name).to_string();
    assert!(text.contains("argument `name`"), "{text}");
    assert!(text.contains(reason), "{text}");
    assert!(!root.join("out").exists(), "no file may be written");
  }
}

#[test]
fn long_alias_chain_expands() {
  let tmp = route_pkg(
    "aliaschain_demo",
    r#"pub type A0 = u32;
pub type A1 = A0;
pub type A2 = A1;
pub type A3 = A2;
pub type A4 = A3;
pub type A5 = A4;
pub type A6 = A5;
pub type A7 = A6;
pub type A8 = A7;
pub type A9 = A8;
pub type A10 = A9;
pub type A11 = A10;
pub type A12 = A11;

pub async fn show(a: A12) -> hix::Result<u32> {
  Ok(a)
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("a: u32,"), "{rs}");
}

#[test]
fn cyclic_alias_is_rejected() {
  let tmp = route_pkg(
    "aliascycle_demo",
    r#"pub type A = B;
pub type B = A;

pub async fn show(a: A) -> hix::Result<u32> {
  Ok(a)
}
"#,
  );
  let root = &tmp.path;
  let err = generate(&config(root)).expect_err("cyclic alias must fail");
  let text = err.to_string();
  assert!(text.contains("circular type alias"), "{text}");
}

#[test]
fn alias_to_str_accepts_a_borrowed_argument() {
  let tmp = route_pkg(
    "aliasstr_demo",
    r#"pub type Text = str;

pub async fn show(s: &Text) -> hix::Result<u32> {
  Ok(s.len() as u32)
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("struct __RouteShowArgs<'a>"), "{rs}");
  assert!(rs.contains("s: &'a str,"), "{rs}");
}

#[test]
fn alias_to_byte_slice_accepts_a_borrowed_argument() {
  let tmp = route_pkg(
    "aliasbytes_demo",
    r#"pub type Bytes = [u8];

pub async fn take(b: &Bytes) -> hix::Result<u32> {
  Ok(b.len() as u32)
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let rs = read(root, "out/rs/route.rs");
  assert!(rs.contains("b: Vec<u8>,"), "{rs}");
  assert!(rs.contains("&a0.b"), "{rs}");
}

#[test]
fn invalid_container_attribute_is_rejected() {
  for (name, attr) in [
    ("badcontainerattr_demo", "defualt"),
    ("containerdefaultvalue_demo", "default = 1"),
  ] {
    let source = format!(
      r#"use icode::{{Decode, Encode}};

#[derive(Encode, Decode)]
#[icode({attr})]
pub struct S {{
  pub v: u32,
}}

pub async fn get() -> hix::Result<S> {{
  todo!()
}}
"#
    );
    let tmp = route_pkg(name, &source);
    let text = generate(&config(&tmp.path)).expect_err(attr).to_string();
    assert!(
      text.contains("expected `crate = ...` or `default`"),
      "{text}"
    );
    assert!(text.contains("route.rs:4:"), "{text}");
  }
}

#[test]
fn enum_container_default_is_rejected() {
  let tmp = route_pkg(
    "enumcontainerdefault_demo",
    r#"use icode::{Decode, Encode};

#[derive(Encode, Decode, Default)]
#[icode(default)]
pub enum Mode {
  #[default]
  Off,
}

pub async fn get() -> hix::Result<Mode> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  let err = generate(&config(root)).expect_err("enum container default must fail");
  let text = err.to_string();
  assert!(text.contains("only supported for structs"), "{text}");
  assert!(text.contains("route.rs:5:"), "{text}");
}

#[test]
fn synthetic_wrapper_never_targets_user_alias() {
  let tmp = route_pkg(
    "synalias_demo",
    r#"use icode::{Decode, Encode};

#[allow(non_camel_case_types)]
#[derive(Encode, Decode)]
pub struct zzz {
  pub a: u32,
  pub b: String,
}

pub async fn foo(a: u32, b: String) -> hix::Result<()> {
  let _ = (a, b);
  Ok(())
}

pub async fn bar(v: zzz) -> hix::Result<zzz> {
  Ok(v)
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let enc = read(root, "out/js/Route.hix/api.js");
  assert!(!enc.contains("__Route"), "{enc}");
  assert!(enc.contains("zzzE = /*#__PURE__*/ structE(["), "{enc}");
  assert!(enc.contains("/* 0 a */ u32E"), "{enc}");
}

fn declaration_pkg() -> TempDir {
  let tmp = route_pkg(
    "tsc_demo",
    r#"use icode::{Decode, Encode};
use hix::StreamTx;

#[derive(Encode, Decode)]
pub struct ReqOptLi {
  pub id: u32,
}

pub async fn custom(arg: ReqOptLi) -> hix::Result<ReqOptLi> {
  Ok(arg)
}

#[derive(Encode, Decode)]
pub enum Kind {
  Unit,
  Num(u32),
  Named {
    /// Text body.
    text: String,
    /// Flag.
    ok: bool,
  },
}

#[derive(Encode, Decode)]
pub enum Empty {}

#[derive(Encode, Decode)]
pub struct Raw {
  pub r#type: u32,
}

#[allow(non_camel_case_types)]
#[derive(Encode, Decode)]
pub struct echo {
  pub v: u32,
}

#[derive(Encode, Decode)]
pub struct MyErr {
  pub code: u32,
}

#[allow(non_snake_case)]
pub async fn echo(v: echo) -> hix::Result<echo> {
  Ok(v)
}

pub async fn kind() -> hix::Result<Kind> {
  todo!()
}

pub async fn empty() -> hix::Result<Empty> {
  todo!()
}

pub async fn raw(r: Raw) -> hix::Result<Raw> {
  Ok(r)
}

pub async fn ask(_tx: StreamTx<String>, prompt: String) -> hix::Result<(), MyErr> {
  let _ = prompt;
  Ok(())
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  tmp
}

fn find_in_path(name: &str) -> Option<PathBuf> {
  for dir in split_paths(&var_os("PATH")?) {
    let path = dir.join(name);
    if path.is_file() {
      return Some(path);
    }
  }
  None
}

#[test]
fn strict_keyword_escape_and_declaration_typecheck() {
  let tmp = route_pkg(
    "kwescape_demo",
    r#"use icode::{Decode, Encode};

#[allow(non_camel_case_types)]
#[derive(Encode, Decode)]
pub struct r#type {
  pub v: u32,
}

pub async fn interface(eval: r#type, arguments: u32) -> hix::Result<r#type> {
  let _ = arguments;
  Ok(eval)
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(
    js.contains("arg_interface = (arg_eval, arg_arguments"),
    "{js}"
  );
  let route_dts = read(root, "out/js/Route.hix/api.d.ts");
  assert!(route_dts.contains("export type type_type ="), "{route_dts}");
  assert!(
    route_dts.contains("export function arg_interface(arg_eval: type_type, arg_arguments: number"),
    "{route_dts}"
  );

  // Each declaration is a separate external module in an independent package.
  let other = declaration_pkg();
  let dts = read(&other.path, "out/js/Route.hix/api.d.ts");
  assert!(
    dts.contains("import type { ReqOptLi as ReqOptLi_ } from '../hix/_.js'"),
    "{dts}"
  );
  assert!(
    dts.contains("export function custom(arg: ReqOptLi, opt_li?: ReqOptLi_): Promise<ReqOptLi>"),
    "{dts}"
  );
  assert!(dts.contains("[tag: 2,"), "{dts}");
  assert!(dts.contains("text: string"), "{dts}");
  assert!(dts.contains("ok: boolean"), "{dts}");
  let kind_line = dts
    .lines()
    .find(|line| line.starts_with("export type Kind ="))
    .expect("Kind declaration");
  assert!(!kind_line.contains("[2, "), "{dts}");
  assert!(dts.contains("export type Empty = never"), "{dts}");
  assert!(dts.contains("export type route_echo ="), "{dts}");
  assert!(dts.contains("export function echo(v: route_echo,"), "{dts}");
  assert!(dts.contains("Promise<route_echo>"), "{dts}");
  let Some(tsc) = find_in_path("tsc") else {
    return;
  };
  for pkg in [root, &other.path] {
    write(
      pkg,
      "out/js/hix/_.d.ts",
      r#"export declare const REQ_EXTRA_LI: 3
export type ReqOptLi = readonly (readonly [typeof REQ_EXTRA_LI, readonly (readonly [number, Uint8Array])[]])[]
"#,
    );
  }
  write(
    root,
    "out/js/check.ts",
    r#"import { REQ_EXTRA_LI } from './hix/_.js'
import { arg_interface } from './Route.hix/api.js'

arg_interface([1], 2, [[REQ_EXTRA_LI, [[42, Uint8Array.of(7)]]]])
// @ts-expect-error Data must match the runtime's binary payload type.
arg_interface([1], 2, [[REQ_EXTRA_LI, [[42, 'wrong']]]])
"#,
  );
  let js_dir = root.join("out/js");
  let other_dts = other.path.join("out/js/Route.hix/api.d.ts");
  let arg_li = [
    "--noEmit",
    "--strict",
    "--target",
    "es2022",
    "--module",
    "esnext",
    "--moduleResolution",
    "bundler",
    "--lib",
    "es2022,dom",
    "check.ts",
    &other_dts.to_string_lossy(),
  ];
  run_proc(&tsc, &arg_li, Some(&js_dir), Capture::Stdout).ok("tsc declarations");
}

#[test]
fn map_default_pairs_apply_key_and_val_schemas() {
  let tmp = route_pkg(
    "mapdef_demo",
    r#"use std::collections::BTreeMap;
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct cfg {
  #[icode(default = [(1, 2)])]
  pub table: BTreeMap<u128, u32>,
}

pub async fn get() -> hix::Result<cfg> {
  todo!()
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("generate");
  let js = read(root, "out/js/Route.hix/api.js");
  assert!(js.contains("[[1n, 2]]"), "{js}");
}
