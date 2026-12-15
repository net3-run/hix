//! Direct tests of the compiled `higen` command line binary.

use hio_trait::ProcExitStatus;
mod common;

use std::fs;

use common::{cli_bin, run_proc, temp_dir, write, write_pkg};

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn cli_generates_both_sides_and_accepts_every_flag() {
  let tmp = temp_dir("cli");
  let root = &tmp.path;
  write_pkg(root, "cli_demo", &[]);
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
  let arg_li = vec![
    root.display().to_string(),
    "-j".to_owned(),
    root.join("out/js").display().to_string(),
    "--icode-pkg".to_owned(),
    "./rt".to_owned(),
    "--bigint-type".to_owned(),
    "Big,Other".to_owned(),
  ];
  let out = run_proc(&cli_bin(), &arg_li, Some(root)).ok("higen");
  assert!(out.contains("generated 1 route(s), 2 function(s)"), "{out}");
  assert!(root.join("src/gen/func.rs").is_file());
  assert!(root.join("src/gen/my_route.rs").is_file());
  assert!(root.join("src/gen/mod.rs").is_file());
  assert!(root.join("out/js/MyRoute/api.js").is_file());
  let route_js = fs::read_to_string(root.join("out/js/MyRoute/api.js")).expect("api.js");
  assert!(route_js.contains("from './rt/hix/req.js'"), "{route_js}");
  assert!(route_js.contains("getOne = ("), "{route_js}");
  assert!(route_js.contains("putOne = ("), "{route_js}");
  assert!(route_js.contains("u64n"), "{route_js}");
  assert!(route_js.contains("i64n"), "{route_js}");
  let route_dts = fs::read_to_string(root.join("out/js/MyRoute/api.d.ts")).expect("api.d.ts");
  assert!(
    route_dts.contains("type ReqOptLi = ReadonlyArray<"),
    "{route_dts}"
  );
  assert!(route_dts.contains("export function getOne("), "{route_dts}");
  assert!(!root.join("out/js/api").exists());
}

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn cli_auto_locates_cargo_toml_from_root_parent_and_subdir() {
  let tmp = temp_dir("cli_defaults");
  let root = &tmp.path;
  let crate_dir = root.join("srv");
  write_pkg(&crate_dir, "cli_defaults", &[]);
  write(&crate_dir, "src/api/mod.rs", "pub mod ping;\n");
  write(
    &crate_dir,
    "src/api/ping.rs",
    "pub async fn say_hi() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );
  // 1. From crate root without positional path (`higen -j web/ui`).
  let out = run_proc(
    &cli_bin(),
    &["-j".to_owned(), "web/ui".to_owned()],
    Some(&crate_dir),
  )
  .ok("higen crate root");
  assert!(out.contains("generated 1 route(s), 1 function(s)"), "{out}");
  assert!(crate_dir.join("src/gen/mod.rs").is_file());
  assert!(crate_dir.join("src/gen/func.rs").is_file());
  assert!(crate_dir.join("src/gen/ping.rs").is_file());
  assert!(crate_dir.join("web/ui/Ping/api.js").is_file());
  assert!(crate_dir.join("web/ui/Ping/api.d.ts").is_file());

  // 2. From parent dir passing target crate (`higen srv -j srv/web/ui_parent`).
  let out_parent = run_proc(
    &cli_bin(),
    &[
      "srv".to_owned(),
      "-j".to_owned(),
      "srv/web/ui_parent".to_owned(),
    ],
    Some(root),
  )
  .ok("higen parent");
  assert!(
    out_parent.contains("generated 1 route(s), 1 function(s)"),
    "{out_parent}"
  );
  assert!(crate_dir.join("web/ui_parent/Ping/api.js").is_file());

  // 3. From nested directory inside `src/api` walking up to nearest `Cargo.toml`.
  let sub_dir = crate_dir.join("src/api/nested");
  fs::create_dir_all(&sub_dir).expect("create nested dir");
  let out_nested = run_proc(
    &cli_bin(),
    &["-j".to_owned(), "../../../web/ui_nested".to_owned()],
    Some(&sub_dir),
  )
  .ok("higen nested");
  assert!(
    out_nested.contains("generated 1 route(s), 1 function(s)"),
    "{out_nested}"
  );
  assert!(crate_dir.join("web/ui_nested/Ping/api.js").is_file());

  // 4. Passing concrete files inside crate (`Cargo.toml` or source file).
  for target in ["Cargo.toml", "src/api/ping.rs"] {
    let out_file = run_proc(
      &cli_bin(),
      &[target.to_owned(), "-j".to_owned(), "web/ui_file".to_owned()],
      Some(&crate_dir),
    )
    .ok("higen file");
    assert!(
      out_file.contains("generated 1 route(s), 1 function(s)"),
      "{out_file}"
    );
    assert!(crate_dir.join("web/ui_file/Ping/api.js").is_file());
  }
}

#[test]
#[cfg_attr(not(unix), ignore = "child process tests require a Unix host")]
fn cli_handles_lib_only_custom_src_and_excludes_tests_or_gen_dir() {
  let tmp = temp_dir("cli_modes");
  let root = &tmp.path;

  // Crate with only `src/lib.rs` (no `src/api`).
  let lib_pkg = root.join("lib_only");
  write_pkg(&lib_pkg, "lib_only", &[]);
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
  let out_lib = run_proc(
    &cli_bin(),
    &["tests".to_owned(), "-j".to_owned(), "web/ui".to_owned()],
    Some(&lib_pkg),
  )
  .ok("higen lib_only");
  assert!(
    out_lib.contains("generated 1 route(s), 1 function(s)"),
    "{out_lib}"
  );
  assert!(lib_pkg.join("src/gen/health.rs").is_file());
  assert!(lib_pkg.join("web/ui/Health/api.js").is_file());
  assert!(!lib_pkg.join("web/ui/Bad").exists());

  // Crate with both `src/api` and explicit custom `src/rpc` + existing `src/gen`.
  let custom_pkg = root.join("custom_mod");
  write_pkg(&custom_pkg, "custom_mod", &[]);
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
  let out_rpc = run_proc(
    &cli_bin(),
    &[
      "src/rpc/mod.rs".to_owned(),
      "-j".to_owned(),
      "web/ui_rpc".to_owned(),
    ],
    Some(&custom_pkg),
  )
  .ok("higen custom rpc");
  assert!(
    out_rpc.contains("generated 1 route(s), 1 function(s)"),
    "{out_rpc}"
  );
  assert!(custom_pkg.join("src/gen/beta.rs").is_file());
  assert!(custom_pkg.join("web/ui_rpc/Beta/api.js").is_file());

  // Running from already-generated `src/gen` must NOT scan `src/gen/mod.rs` as API root.
  let out_from_gen = run_proc(
    &cli_bin(),
    &["-j".to_owned(), "../../web/ui_default".to_owned()],
    Some(&custom_pkg.join("src/gen")),
  )
  .ok("higen from src/gen");
  assert!(
    out_from_gen.contains("generated 1 route(s), 1 function(s)"),
    "{out_from_gen}"
  );
  assert!(custom_pkg.join("web/ui_default/Alpha/api.js").is_file());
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
  write_pkg(&srv, "cli_reject", &[]);
  write(&srv, "src/api/mod.rs", "pub mod ping;\n");
  write(
    &srv,
    "src/api/ping.rs",
    "pub async fn say_hi() -> hix::Result<u32> {\n  Ok(1)\n}\n",
  );

  let out_missing = run_proc(&cli_bin(), &["only-a-path".to_owned()], Some(&srv));
  assert!(
    !matches!(out_missing.status, ProcExitStatus::Exited(0)),
    "missing `-j` must fail: {:?}",
    out_missing.status
  );

  let out_removed_r = run_proc(
    &cli_bin(),
    &[
      "-r".to_owned(),
      "out/rs".to_owned(),
      "-j".to_owned(),
      "out/js".to_owned(),
    ],
    Some(&srv),
  );
  assert!(
    !matches!(out_removed_r.status, ProcExitStatus::Exited(0)),
    "removed `-r` flag must fail: {:?}",
    out_removed_r.status
  );

  for flag in ["-s", "--shared"] {
    let out_removed_s = run_proc(
      &cli_bin(),
      &[
        flag.to_owned(),
        "api".to_owned(),
        "-j".to_owned(),
        "out/js".to_owned(),
      ],
      Some(&srv),
    );
    assert!(
      !matches!(out_removed_s.status, ProcExitStatus::Exited(0)),
      "removed `{flag}` flag must fail: {:?}",
      out_removed_s.status
    );
  }

  let out_nonexistent = run_proc(
    &cli_bin(),
    &[
      "does_not_exist".to_owned(),
      "-j".to_owned(),
      "out/js".to_owned(),
    ],
    Some(&srv),
  );
  assert!(
    !matches!(out_nonexistent.status, ProcExitStatus::Exited(0)),
    "nonexistent dir must fail: {:?}",
    out_nonexistent.status
  );

  let out_ws = run_proc(
    &cli_bin(),
    &["-j".to_owned(), "out/js".to_owned()],
    Some(&ws_root),
  );
  assert!(
    !matches!(out_ws.status, ProcExitStatus::Exited(0)),
    "workspace root must fail: {:?}",
    out_ws.status
  );
  assert!(
    out_ws.err.contains("workspace Cargo.toml"),
    "{}",
    out_ws.err
  );
}
