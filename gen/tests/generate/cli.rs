//! Direct tests of the compiled `higen` command line binary.

use std::{fs, path::Path};

use hio_trait::ProcExitStatus;

use crate::common::{Capture, ProcOut, read, run_proc, temp_dir, write, write_pkg};

const CLI: &str = env!("CARGO_BIN_EXE_higen");

fn cli(root: &Path, arg_li: &[&str]) -> ProcOut {
  run_proc(Path::new(CLI), arg_li, Some(root), Capture::Stdout)
}

fn ping_pkg(root: &Path, name: &str) {
  write_pkg(root, name);
  write(root, "src/api/mod.rs", "pub mod ping;\n");
  write(
    root,
    "src/api/ping.rs",
    "pub async fn say_hi() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );
}

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn cli_generates_both_sides_and_accepts_every_flag() {
  let tmp = temp_dir("cli");
  let root = &tmp.path;
  write_pkg(root, "cli_demo");
  write(root, "src/api/mod.rs", "pub mod my_route;\n");
  write(
    root,
    "src/api/my_route.rs",
    r#"pub type Big = u64;
pub type Other = i64;

pub async fn get_one(id: Big) -> hix::Result<Big> {
  Ok(id)
}

pub async fn put_one(id: Other) -> hix::Result<()> {
  let _ = id;
  Ok(())
}
"#,
  );
  let out = cli(
    root,
    &[
      &root.to_string_lossy(),
      "-j",
      &root.join("out/js").to_string_lossy(),
      "--icode-pkg",
      "./rt",
      "--hix-js",
      "./client/_.js",
      "--bigint-type",
      "Big,Other",
    ],
  )
  .ok("higen");
  assert!(out.contains("generated 1 route(s), 2 function(s)"), "{out}");
  assert!(root.join("src/gen/func.rs").is_file());
  assert!(root.join("src/gen/my_route.rs").is_file());
  assert!(root.join("src/gen/mod.rs").is_file());
  assert!(root.join("out/js/MyRoute.hix/api.js").is_file());
  let route_js = read(root, "out/js/MyRoute.hix/api.js");
  assert!(
    route_js.contains("import { req } from '../client/_.js'"),
    "{route_js}"
  );
  assert!(route_js.contains("from './rt/encode.js'"), "{route_js}");
  assert!(route_js.contains("from './rt/decode.js'"), "{route_js}");
  assert!(route_js.contains("getOne = ("), "{route_js}");
  assert!(route_js.contains("putOne = ("), "{route_js}");
  assert!(route_js.contains("u64n"), "{route_js}");
  assert!(route_js.contains("i64n"), "{route_js}");
  let route_dts = read(root, "out/js/MyRoute.hix/api.d.ts");
  assert!(
    route_dts.contains("import type { ReqOptLi } from '../client/_.js'"),
    "{route_dts}"
  );
  assert!(route_dts.contains("export function getOne("), "{route_dts}");
  assert!(!root.join("out/js/api.hix").exists());
}

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn cli_auto_locates_cargo_toml_from_root_parent_and_subdir() {
  let tmp = temp_dir("cli_defaults");
  let root = &tmp.path;
  let crate_dir = root.join("srv");
  ping_pkg(&crate_dir, "cli_defaults");
  let sub_dir = crate_dir.join("src/api/nested");
  fs::create_dir_all(&sub_dir).expect("create nested dir");

  // Each invocation must produce its own output, even for two files in the same crate.
  for (cwd, target, output) in [
    (&crate_dir, None, "web/ui"),
    (root, Some("srv"), "srv/web/ui_parent"),
    (&sub_dir, None, "../../../web/ui_nested"),
    (&crate_dir, Some("Cargo.toml"), "web/ui_manifest"),
    (&crate_dir, Some("src/api/ping.rs"), "web/ui_file"),
  ] {
    let out = match target {
      Some(path) => cli(cwd, &[path, "-j", output]),
      None => cli(cwd, &["-j", output]),
    }
    .ok(output);
    assert!(
      out.contains("generated 1 route(s), 1 function(s)"),
      "{output}: {out}"
    );
    assert!(
      cwd.join(output).join("Ping.hix/api.js").is_file(),
      "{output}"
    );
    assert!(
      cwd.join(output).join("Ping.hix/api.d.ts").is_file(),
      "{output}"
    );
    let generated = crate_dir.join("src/gen");
    for file in ["mod.rs", "func.rs", "ping.rs"] {
      assert!(generated.join(file).is_file(), "{output}: {file}");
    }
    fs::remove_dir_all(generated).expect("clear generated Rust before the next invocation");
  }
}

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn cli_handles_lib_only_custom_src_and_excludes_tests_or_gen_dir() {
  let tmp = temp_dir("cli_modes");
  let root = &tmp.path;

  // Crate with only `src/lib.rs` (no `src/api`).
  let lib_pkg = root.join("lib_only");
  write_pkg(&lib_pkg, "lib_only");
  write(&lib_pkg, "src/lib.rs", "pub mod health;\n");
  write(
    &lib_pkg,
    "src/health.rs",
    "pub async fn check() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );
  // Even if `tests/mod.rs` exists outside `src/`, running from `tests` still targets `src/lib.rs`.
  write(
    &lib_pkg,
    "tests/mod.rs",
    "pub async fn bad() -> hix::Result<()> { Ok(()) }\n",
  );
  let out_lib = cli(&lib_pkg, &["tests", "-j", "web/ui"]).ok("higen lib_only");
  assert!(
    out_lib.contains("generated 1 route(s), 1 function(s)"),
    "{out_lib}"
  );
  assert!(lib_pkg.join("src/gen/health.rs").is_file());
  assert!(lib_pkg.join("web/ui/Health.hix/api.js").is_file());
  assert!(!lib_pkg.join("web/ui/Bad.hix").exists());

  // Crate with both `src/api` and explicit custom `src/rpc` + existing `src/gen`.
  let custom_pkg = root.join("custom_mod");
  write_pkg(&custom_pkg, "custom_mod");
  write(&custom_pkg, "src/api/mod.rs", "pub mod alpha;\n");
  write(
    &custom_pkg,
    "src/api/alpha.rs",
    "pub async fn a() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );
  write(&custom_pkg, "src/rpc/mod.rs", "pub mod beta;\n");
  write(
    &custom_pkg,
    "src/rpc/beta.rs",
    "pub async fn b() -> hix::Result<u32> {\n  Ok(2)\n}\n",
  );
  let out_rpc = cli(&custom_pkg, &["src/rpc/mod.rs", "-j", "web/ui_rpc"]).ok("higen custom rpc");
  assert!(
    out_rpc.contains("generated 1 route(s), 1 function(s)"),
    "{out_rpc}"
  );
  assert!(custom_pkg.join("src/gen/beta.rs").is_file());
  assert!(custom_pkg.join("web/ui_rpc/Beta.hix/api.js").is_file());

  // Running from already-generated `src/gen` must NOT scan `src/gen/mod.rs` as API root.
  let out_from_gen =
    cli(&custom_pkg.join("src/gen"), &["-j", "../../web/ui_default"]).ok("higen from src/gen");
  assert!(
    out_from_gen.contains("generated 1 route(s), 1 function(s)"),
    "{out_from_gen}"
  );
  assert!(custom_pkg.join("web/ui_default/Alpha.hix/api.js").is_file());
}

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn cli_rejects_removed_rs_flag_missing_js_nonexistent_and_workspace_root() {
  let tmp = temp_dir("cli_reject");
  let root = &tmp.path;
  let ws_root = root.join("ws");
  write(
    &ws_root,
    "Cargo.toml",
    "[workspace]\nresolver = \"3\"\nmembers = [\"srv\"]\n",
  );
  let srv = ws_root.join("srv");
  ping_pkg(&srv, "cli_reject");

  for (cwd, arg_li, code, diagnostic) in [
    (&srv, &["."][..], 2, "--js"),
    (&srv, &["only-a-path"], 2, "--js"),
    (&srv, &["-r", "out/rs", "-j", "out/js"], 2, "-r"),
    (&srv, &["-s", "api", "-j", "out/js"], 2, "-s"),
    (&srv, &["--shared", "api", "-j", "out/js"], 2, "--shared"),
    (
      &srv,
      &["does_not_exist", "-j", "out/js"],
      1,
      "does_not_exist",
    ),
    (&ws_root, &["-j", "out/js"], 1, "workspace Cargo.toml"),
  ] {
    let out = run_proc(Path::new(CLI), arg_li, Some(cwd), Capture::Stderr);
    assert_eq!(
      out.status,
      ProcExitStatus::Exited(code),
      "{arg_li:?}: {}",
      out.text
    );
    assert!(out.text.contains(diagnostic), "{arg_li:?}: {}", out.text);
  }
}
