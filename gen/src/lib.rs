//! Zero-macro Rust API scanner and code generator.
//!
//! The scanner reads a conventional API directory, resolves every reachable
//! wire type and emits a stable Rust dispatcher plus browser codecs aligned
//! with `webc` component layout and `icode.js`.

mod err;
mod js;
mod model;
mod plan;
mod rustgen;
mod scan;
mod schema;
mod util;

use std::{
  fs,
  path::{Path, PathBuf},
};

use ihash::HashMap;

pub use self::err::{GenErr, GenResult};
use self::{plan::Plan, schema as schema_api};

/// Default shared JS directory name inside the JS output root.
pub const DEFAULT_SHARED_DIR: &str = "api";
/// Default frontend icode package name or path.
pub const DEFAULT_ICODE_PKG: &str = "@i18n.site/icode";

/// Generator configuration.
#[derive(Debug, Clone)]
pub struct Config {
  /// Directory holding `mod.rs` or `lib.rs`.
  pub api_dir: PathBuf,
  /// Output directory of the Rust dispatcher.
  pub rs_dir: PathBuf,
  /// Output directory of the JS and declaration files.
  pub js_dir: PathBuf,
  /// Single-segment directory under `js_dir` holding shared multi-route JS modules.
  pub shared_dir: String,
  /// Frontend `icode` package name or path (also hosts `hix/` runtime modules).
  pub icode_pkg: String,
  /// Type alias names mapped to `u64n` or `i64n`.
  pub bigint_type_li: Vec<String>,
}

impl Config {
  /// Builds a configuration with the documented defaults.
  pub fn new(
    api_dir: impl Into<PathBuf>,
    rs_dir: impl Into<PathBuf>,
    js_dir: impl Into<PathBuf>,
  ) -> Self {
    Self {
      api_dir: api_dir.into(),
      rs_dir: rs_dir.into(),
      js_dir: js_dir.into(),
      shared_dir: DEFAULT_SHARED_DIR.to_owned(),
      icode_pkg: DEFAULT_ICODE_PKG.to_owned(),
      bigint_type_li: Vec::new(),
    }
  }

  /// Resolves `api_dir` and `<pkg>/src/gen` from `dir` or its nearest ancestor `Cargo.toml`.
  pub fn resolve(dir: impl AsRef<Path>, js_dir: impl Into<PathBuf>) -> GenResult<Self> {
    let input = dir.as_ref();
    let abs = fs::canonicalize(input).map_err(|err| GenErr::path(input, err))?;
    let start = if abs.is_file() {
      abs.parent().unwrap_or(&abs)
    } else {
      &abs
    };
    let pkg_dir = scan::file::find_package_dir(start)?;
    let src_dir = pkg_dir.join("src");
    let rs_dir = src_dir.join("gen");
    let default_api = src_dir.join("api");
    let has_default_api =
      default_api.join("mod.rs").is_file() || default_api.join("lib.rs").is_file();
    let has_start_root = start.join("mod.rs").is_file() || start.join("lib.rs").is_file();
    let custom_start = start.starts_with(&src_dir)
      && !start.starts_with(&rs_dir)
      && start != src_dir
      && !start.starts_with(&default_api)
      && has_start_root;
    let api_dir = if custom_start {
      start.to_path_buf()
    } else if has_default_api {
      default_api
    } else if src_dir.join("lib.rs").is_file() {
      src_dir
    } else {
      default_api
    };
    Ok(Self::new(api_dir, rs_dir, js_dir))
  }
}

/// Validates that `shared_dir` is a safe single ASCII directory name.
fn check_shared_dir(shared_dir: &str) -> GenResult<()> {
  if shared_dir.is_empty()
    || !shared_dir.is_ascii()
    || shared_dir == "."
    || shared_dir == ".."
    || !shared_dir
      .chars()
      .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
  {
    return Err(GenErr::new(format!(
      "invalid `--shared` directory `{shared_dir}`; expected a single ASCII folder name"
    )));
  }
  Ok(())
}

/// Scans the API directory and writes every generated file.
///
/// The whole output plan is built and checked before anything is written, so a
/// path conflict leaves no partial tree behind.
pub fn generate(cfg: &Config) -> GenResult<Report> {
  check_shared_dir(&cfg.shared_dir)?;
  let scan = scan::Scan::load(&cfg.api_dir, &cfg.bigint_type_li)?;
  let mut ir = schema_api::ApiIr::build(scan)?;
  let func_li = rustgen::assign_func(&ir, &cfg.rs_dir)?;
  let id_map = func_li
    .iter()
    .map(|entry| (entry.variant.clone(), entry.id))
    .collect::<HashMap<_, _>>();
  let mut plan = Plan::default();
  rustgen::emit(&mut plan, &mut ir, &func_li)?;
  js::emit(&mut plan, &ir, cfg, &id_map)?;
  plan.write(&cfg.rs_dir, &cfg.js_dir, &cfg.shared_dir)?;
  Ok(Report {
    route_cnt: ir.route_li.len(),
    fn_cnt: ir.route_li.iter().map(|r| r.fn_li.len()).sum(),
  })
}

/// Summary of one generation run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Report {
  /// Number of route groups.
  pub route_cnt: usize,
  /// Number of generated functions.
  pub fn_cnt: usize,
}
