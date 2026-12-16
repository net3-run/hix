//! Regeneration, stable function ids and invalid `func.rs` recovery.

use std::{fs, path::Path};

use higen::generate;

use crate::common::{TempDir, config, func_id, read, route_pkg, temp_dir, write, write_pkg};

/// Start each regeneration test from an independent, known mapping.
fn generated_app(name: &str) -> TempDir {
  let tmp = route_pkg(
    name,
    r#"use hix::Result;

pub async fn alpha() -> Result<u32> {
  Ok(1)
}

pub async fn beta() -> Result<u32> {
  Ok(2)
}
"#,
  );
  let root = &tmp.path;
  generate(&config(root)).expect("first");
  let func = read(root, "out/rs/func.rs");
  assert_eq!(func_id(&func, "RouteAlpha"), 1);
  assert_eq!(func_id(&func, "RouteBeta"), 2);
  tmp
}

/// Byte content of every entry of one directory, sorted by name.
fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
  let mut out = fs::read_dir(dir)
    .expect("read snapshot dir")
    .map(|entry| {
      let path = entry.expect("dir entry").path();
      let name = path
        .file_name()
        .expect("file name")
        .to_string_lossy()
        .into_owned();
      (name, fs::read(&path).expect("read snapshot file"))
    })
    .collect::<Vec<_>>();
  out.sort_by(|a, b| a.0.cmp(&b.0));
  out
}

#[test]
fn stale_generated_files_are_pruned_safely_without_touching_handwritten_files() {
  let tmp = temp_dir("prune_safe");
  let root = &tmp.path;
  write_pkg(root, "prune_demo");
  write(root, "src/api/mod.rs", "pub mod alpha;\npub mod beta;\n");
  write(
    root,
    "src/api/alpha.rs",
    r#"#[derive(icode::Encode, icode::Decode)]
pub struct SharedRow {
  pub id: u32,
}

pub async fn get(v: SharedRow) -> hix::Result<SharedRow> {
  Ok(v)
}
"#,
  );
  write(
    root,
    "src/api/beta.rs",
    r#"use crate::api::alpha::SharedRow;

pub async fn list(v: SharedRow) -> hix::Result<SharedRow> {
  Ok(v)
}
"#,
  );
  let handwritten = [
    (
      "out/js/Alpha/_.js",
      "// hand written\nexport default () => {}\n",
    ),
    ("out/js/Alpha/_.styl", ".Alpha\n  color red\n"),
    ("out/js/Beta/_.js", "// keep beta component\n"),
    ("out/js/Alpha.hix/_.js", "export * from './api.js'\n"),
    ("out/js/Beta.hix/_.js", "// keep removed route adapter\n"),
    ("out/js/Beta.hix/_.d.ts", "// keep adapter declarations\n"),
    ("out/js/api.hix/_.js", "// keep shared adapter\n"),
    (
      "out/js/Beta/api.js",
      "// DON'T EDIT , GEN BY higen\n// outside the output layout\n",
    ),
    (
      "out/js/api.js",
      "// DON'T EDIT , GEN BY higen\n// unrelated root file\n",
    ),
    (
      "out/js/api.hix/custom.js",
      "// hand written shared helper\n",
    ),
    ("out/rs/custom.rs", "// hand written rust file\n"),
  ];
  for (path, content) in handwritten {
    write(root, path, content);
  }

  let untouched = root.join("out/js/Empty.hix");
  fs::create_dir_all(&untouched).expect("empty adapter");
  let cfg = config(root);
  generate(&cfg).expect("first generate");
  let retained = root.join("out/js/Alpha.hix/api.js");
  assert!(retained.is_file());
  let stale = [
    "out/rs/beta.rs",
    "out/js/Beta.hix/api.js",
    "out/js/Beta.hix/api.d.ts",
    "out/js/api.hix/alpha/SharedRowD.js",
  ];
  for path in stale {
    assert!(root.join(path).is_file(), "never generated {path}");
  }

  // Removing beta also makes the shared decoder local to alpha.
  write(root, "src/api/mod.rs", "pub mod alpha;\n");
  generate(&cfg).expect("second generate");
  assert!(retained.is_file());
  for path in stale {
    assert!(!root.join(path).try_exists().unwrap(), "left stale {path}");
  }
  assert!(untouched.is_dir());
  assert!(!root.join("out/js/api.hix/alpha").exists());
  for (path, content) in handwritten {
    assert!(root.join(path).is_file(), "missing {path}");
    assert_eq!(read(root, path), content, "overwrote {path}");
  }
}

#[test]
fn handwritten_api_conflict_aborts_before_writing() {
  let tmp = route_pkg(
    "manual_api",
    "pub async fn ping() -> hix::Result<()> { Ok(()) }",
  );
  let root = &tmp.path;
  let path = "out/js/Route.hix/api.d.ts";
  let text = "export declare const custom: number\n";
  write(root, path, text);
  let err = generate(&config(root)).expect_err("handwritten declaration");
  assert!(err.to_string().contains("api.d.ts"), "{err}");
  assert_eq!(read(root, path), text);
  assert!(!root.join("out/js/Route.hix/api.js").exists());
  assert!(!root.join("out/rs/func.rs").exists());
}

/// A broken id map must leave the complete Rust output unchanged.
fn assert_rejected(root: &Path, reason: &str) -> String {
  let before = snapshot(&root.join("out/rs"));
  let text = generate(&config(root)).expect_err(reason).to_string();
  assert!(text.contains("func.rs"), "{text}");
  assert_eq!(snapshot(&root.join("out/rs")), before);
  text
}

#[test]
fn unparsable_func_file_fails_without_writing() {
  let tmp = generated_app("stable_demo");
  let root = &tmp.path;

  let mut broken = read(root, "out/rs/func.rs");
  broken.push_str("<<<<<<< HEAD\n");
  write(root, "out/rs/func.rs", &broken);
  assert_rejected(root, "unparsable func.rs must fail");
}

#[test]
fn missing_func_file_next_to_other_output_fails() {
  let tmp = generated_app("stable_demo");
  let root = &tmp.path;
  fs::remove_file(root.join("out/rs/func.rs")).expect("remove func.rs");
  assert_rejected(root, "missing func.rs must fail");
}

#[test]
fn duplicate_discriminant_fails() {
  let tmp = generated_app("stable_demo");
  let root = &tmp.path;

  let broken = read(root, "out/rs/func.rs").replace("RouteBeta = 2,", "RouteBeta = 1,");
  write(root, "out/rs/func.rs", &broken);
  let text = assert_rejected(root, "duplicate id must fail");
  assert!(text.contains("duplicate function id 1"), "{text}");
}

#[test]
fn malformed_retired_comment_fails_with_line() {
  let tmp = generated_app("stable_demo");
  let root = &tmp.path;

  let mut broken = read(root, "out/rs/func.rs");
  let line = broken.lines().count() + 1;
  broken.push_str("// Broken = x,\n");
  write(root, "out/rs/func.rs", &broken);
  let text = assert_rejected(root, "malformed retired comment must fail");
  assert!(
    text.contains(&format!(":{line}:")),
    "expected line {line} in `{text}`"
  );
}

#[test]
fn unchanged_input_keeps_ids_and_bytes() {
  let tmp = generated_app("stable_demo");
  let root = &tmp.path;
  let first = snapshot(&root.join("out/rs"));

  generate(&config(root)).expect("second");
  assert_eq!(snapshot(&root.join("out/rs")), first);
}

#[test]
fn keeps_function_id_stable() {
  let tmp = generated_app("incr_demo");
  let root = &tmp.path;
  let cfg = config(root);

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
  assert_eq!(func_id(&second, "RouteBeta"), 2);
  assert_eq!(func_id(&second, "RouteGamma"), 3);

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
  assert_eq!(func_id(&third, "RouteAlpha"), 1);
  assert_eq!(func_id(&third, "RouteBeta"), 2);
  assert_eq!(func_id(&third, "RouteGamma"), 3);
  assert!(!third.contains("// RouteAlpha"), "{third}");
}
