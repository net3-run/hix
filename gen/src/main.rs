//! Command line entry of the API scanner and generator.

use std::{
  io::{Write, stderr, stdout},
  path::PathBuf,
  process::exit,
};

use clap_args::clap::{Arg, ArgAction, Command, value_parser};
use higen::{Config, DEFAULT_HIX_JS, DEFAULT_ICODE_PKG, GenResult, Report, generate};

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
        .help("UI directory for generated <Component>.hix modules (e.g. web/ui)"),
    )
    .arg(
      Arg::new("icode_pkg")
        .long("icode-pkg")
        .default_value(DEFAULT_ICODE_PKG)
        .help("Frontend codec package name or source path"),
    )
    .arg(
      Arg::new("hix_js")
        .long("hix-js")
        .default_value(DEFAULT_HIX_JS)
        .help("RPC module specifier or path relative to the --js output directory"),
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
  let Some(mut arg_match) = clap_args::parse!(command) else {
    return Ok(None);
  };
  let dir = arg_match
    .remove_one::<PathBuf>("dir")
    .expect("defaulted by clap");
  let js_dir = arg_match
    .remove_one::<PathBuf>("js")
    .expect("required by clap");
  let mut cfg = Config::resolve(dir, js_dir)?;
  cfg.icode_pkg = arg_match
    .remove_one::<String>("icode_pkg")
    .expect("defaulted by clap");
  cfg.hix_js = arg_match
    .remove_one::<String>("hix_js")
    .expect("defaulted by clap");
  cfg.bigint_type_li = arg_match
    .remove_many::<String>("bigint_type")
    .into_iter()
    .flatten()
    .collect();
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
