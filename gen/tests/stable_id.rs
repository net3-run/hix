//! Stable function id tests for a missing or broken `func.rs`.

mod common;

use std::{fs, path::Path};

use common::{temp_dir, write, write_pkg};
use higen::{Config, generate};

/// Writes a package with two functions.
fn write_app(root: &Path) {
  write_pkg(root, "stable_demo", &[]);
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
}

fn config(root: &Path) -> Config {
  Config::new(
    root.join("src/api"),
    root.join("out/rs"),
    root.join("out/js"),
  )
}

fn read(root: &Path, rel: &str) -> String {
  fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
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
  write_pkg(root, "prune_demo", &[]);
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
  // Hand-written component & custom files next to generated ones.
  write(
    root,
    "out/js/Alpha/_.js",
    "// hand written\nexport default () => {}\n",
  );
  write(root, "out/js/Alpha/_.styl", ".Alpha\n  color red\n");
  write(root, "out/js/Beta/_.js", "// keep beta component\n");
  write(
    root,
    "out/js/api/custom.js",
    "// hand written shared helper\n",
  );
  write(root, "out/rs/custom.rs", "// hand written rust file\n");

  let cfg = config(root);
  generate(&cfg).expect("first generate");
  assert!(root.join("out/js/Alpha/api.js").is_file());
  assert!(root.join("out/js/Beta/api.js").is_file());
  assert!(root.join("out/js/api/alpha/SharedRowD.js").is_file());

  // Drop route `beta`: Beta/api.js, beta.rs, and shared SharedRowD.js (now single-route) must prune;
  // hand-written files must remain intact.
  write(root, "src/api/mod.rs", "pub mod alpha;\n");
  generate(&cfg).expect("second generate");

  assert!(!root.join("out/rs/beta.rs").exists());
  assert!(root.join("out/rs/custom.rs").is_file());
  assert!(!root.join("out/js/Beta/api.js").exists());
  assert!(!root.join("out/js/Beta/api.d.ts").exists());
  assert!(root.join("out/js/Beta/_.js").is_file());
  assert!(root.join("out/js/Alpha/_.js").is_file());
  assert!(root.join("out/js/Alpha/_.styl").is_file());
  assert!(root.join("out/js/Alpha/api.js").is_file());
  assert!(!root.join("out/js/api/alpha/SharedRowD.js").exists());
  assert!(root.join("out/js/api/custom.js").is_file());
}

#[test]
fn unparsable_func_file_fails_without_writing() {
  let tmp = temp_dir("stable_syntax");
  let root = &tmp.path;
  write_app(root);
  let cfg = config(root);
  generate(&cfg).expect("first");

  let mut broken = read(root, "out/rs/func.rs");
  broken.push_str("<<<<<<< HEAD\n");
  write(root, "out/rs/func.rs", &broken);
  let before = snapshot(&root.join("out/rs"));

  let err = generate(&cfg).expect_err("unparsable func.rs must fail");
  let text = err.to_string();
  assert!(text.contains("func.rs"), "{text}");
  assert_eq!(snapshot(&root.join("out/rs")), before);
}

#[test]
fn missing_func_file_next_to_other_output_fails() {
  let tmp = temp_dir("stable_missing");
  let root = &tmp.path;
  write_app(root);
  let cfg = config(root);
  generate(&cfg).expect("first");
  fs::remove_file(root.join("out/rs/func.rs")).expect("remove func.rs");
  let before = snapshot(&root.join("out/rs"));

  let err = generate(&cfg).expect_err("missing func.rs must fail");
  let text = err.to_string();
  assert!(text.contains("func.rs"), "{text}");
  assert_eq!(snapshot(&root.join("out/rs")), before);
}

#[test]
fn duplicate_discriminant_fails() {
  let tmp = temp_dir("stable_dup");
  let root = &tmp.path;
  write_app(root);
  let cfg = config(root);
  generate(&cfg).expect("first");

  let func = read(root, "out/rs/func.rs");
  let broken = func.replace("RouteBeta = 2,", "RouteBeta = 1,");
  assert_ne!(func, broken);
  write(root, "out/rs/func.rs", &broken);
  let before = snapshot(&root.join("out/rs"));

  let err = generate(&cfg).expect_err("duplicate id must fail");
  let text = err.to_string();
  assert!(text.contains("func.rs"), "{text}");
  assert!(text.contains("duplicate function id 1"), "{text}");
  assert_eq!(snapshot(&root.join("out/rs")), before);
}

#[test]
fn malformed_retired_comment_fails_with_line() {
  let tmp = temp_dir("stable_comment");
  let root = &tmp.path;
  write_app(root);
  let cfg = config(root);
  generate(&cfg).expect("first");

  let mut broken = read(root, "out/rs/func.rs");
  let line = broken.lines().count() + 1;
  broken.push_str("// Broken = x,\n");
  write(root, "out/rs/func.rs", &broken);
  let before = snapshot(&root.join("out/rs"));

  let err = generate(&cfg).expect_err("malformed retired comment must fail");
  let text = err.to_string();
  assert!(text.contains("func.rs"), "{text}");
  assert!(
    text.contains(&format!(":{line}:")),
    "expected line {line} in `{text}`"
  );
  assert_eq!(snapshot(&root.join("out/rs")), before);
}

#[test]
fn unchanged_input_keeps_ids_and_bytes() {
  let tmp = temp_dir("stable_same");
  let root = &tmp.path;
  write_app(root);
  let cfg = config(root);
  generate(&cfg).expect("first");
  let func = read(root, "out/rs/func.rs");
  assert!(func.contains("RouteAlpha = 1,"), "{func}");
  assert!(func.contains("RouteBeta = 2,"), "{func}");
  let first = snapshot(&root.join("out/rs"));

  generate(&cfg).expect("second");
  assert_eq!(snapshot(&root.join("out/rs")), first);
}
