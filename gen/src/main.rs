//! Command line entry of the API scanner and generator.

use std::{
  io::{Write, stderr, stdout},
  path::PathBuf,
  process::exit,
};

use clap_args::clap::{Arg, ArgAction, Command, value_parser};
use higen::{Config, DEFAULT_ICODE_PKG, DEFAULT_SHARED_DIR, GenResult, Report, generate};

/// Builds the command line surface.
fn command(cmd: Command) -> Command {
  cmd
    .name("higen")
    .about("Generate the Rust RPC dispatcher and webc-aligned browser icode modules")
    .arg(
      Arg::new("dir")
        .default_value(".")
        .value_parser(value_parser!(PathBuf))
        .help(
          "Rust crate or API directory (auto-locates nearest Cargo.toml for src/api and src/gen)",
        ),
    )
    .arg(
      Arg::new("js")
        .short('j')
        .long("js")
        .required(true)
        .value_parser(value_parser!(PathBuf))
        .help("Output directory of the generated JS and declaration files (e.g. webc/ui)"),
    )
    .arg(
      Arg::new("shared")
        .short('s')
        .long("shared")
        .default_value(DEFAULT_SHARED_DIR)
        .help("Shared JS folder name inside `--js` for types reused across routes"),
    )
    .arg(
      Arg::new("icode_pkg")
        .long("icode-pkg")
        .default_value(DEFAULT_ICODE_PKG)
        .help("Frontend icode package name or source path"),
    )
    .arg(
      Arg::new("bigint_type")
        .long("bigint-type")
        .action(ArgAction::Append)
        .value_delimiter(',')
        .help("Type alias names mapped to u64n or i64n"),
    )
}

fn run() -> GenResult<Option<Report>> {
  let Some(arg_match) = clap_args::parse!(command) else {
    return Ok(None);
  };
  let dir = arg_match
    .get_one::<PathBuf>("dir")
    .cloned()
    .expect("defaulted by clap");
  let js_dir = arg_match
    .get_one::<PathBuf>("js")
    .cloned()
    .expect("required by clap");
  let shared_dir = arg_match
    .get_one::<String>("shared")
    .cloned()
    .expect("defaulted by clap");
  let icode_pkg = arg_match
    .get_one::<String>("icode_pkg")
    .cloned()
    .expect("defaulted by clap");
  let bigint_type_li = arg_match
    .get_many::<String>("bigint_type")
    .map(|value_li| value_li.cloned().collect::<Vec<_>>())
    .unwrap_or_default();
  let mut cfg = Config::resolve(&dir, js_dir)?;
  cfg.shared_dir = shared_dir;
  cfg.icode_pkg = icode_pkg;
  cfg.bigint_type_li = bigint_type_li;
  Ok(Some(generate(&cfg)?))
}

fn main() {
  match run() {
    Ok(Some(report)) => {
      let _ = writeln!(
        stdout().lock(),
        "generated {} route(s), {} function(s)",
        report.route_cnt,
        report.fn_cnt
      );
    }
    Ok(None) => {}
    Err(err) => {
      let _ = writeln!(stderr().lock(), "higen: {err}");
      exit(1);
    }
  }
}
