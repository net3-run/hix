//! Shared helpers of the generator integration tests.

use std::{
  env, fs,
  io::ErrorKind,
  path::{Path, PathBuf},
  process,
  time::{SystemTime, UNIX_EPOCH},
};

use higen::Config;
use hio_trait::ProcExitStatus;

pub fn read(root: &Path, rel: &str) -> String {
  fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

pub fn config(root: &Path) -> Config {
  Config::new(
    root.join("src/api"),
    root.join("out/rs"),
    root.join("out/js"),
  )
}

/// Reads a nonzero id from the generated enum.
pub fn func_id(func_rs: &str, variant: &str) -> u32 {
  func_rs
    .lines()
    .find_map(|line| {
      line
        .trim()
        .strip_prefix(variant)?
        .strip_prefix(" = ")?
        .strip_suffix(',')?
        .parse()
        .ok()
    })
    .filter(|id| *id != 0)
    .unwrap_or_else(|| panic!("missing or invalid {variant} id: {func_rs}"))
}

/// Writes a single-route package with no extra dependencies.
pub fn route_pkg(name: &str, src: &str) -> TempDir {
  let tmp = temp_dir(name);
  write_pkg(&tmp.path, name);
  write(&tmp.path, "src/api/mod.rs", "pub mod route;\n");
  write(&tmp.path, "src/api/route.rs", src);
  tmp
}

/// Temporary directory removed when the test ends.
pub struct TempDir {
  /// Directory path.
  pub path: PathBuf,
}

impl Drop for TempDir {
  fn drop(&mut self) {
    let _ = fs::remove_dir_all(&self.path);
  }
}

/// Creates one unique temporary directory.
pub fn temp_dir(tag: &str) -> TempDir {
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map(|d| d.as_nanos())
    .unwrap_or(0);
  let base = env::temp_dir();
  let pid = process::id();
  let mut seq = 0;
  loop {
    let path = base.join(format!("higen_{tag}_{pid}_{nanos}_{seq}"));
    match fs::create_dir(&path) {
      Ok(()) => return TempDir { path },
      Err(err) if err.kind() == ErrorKind::AlreadyExists => seq += 1,
      Err(err) => panic!("create {}: {err}", path.display()),
    }
  }
}

/// Writes one file, creating its parent directories.
pub fn write(root: &Path, rel: &str, text: &str) {
  let path = root.join(rel);
  if let Some(dir) = path.parent() {
    fs::create_dir_all(dir).expect("create parent");
  }
  fs::write(&path, text).expect("write file");
}

/// Writes a minimal standalone package around `src/api`.
pub fn write_pkg(root: &Path, name: &str) {
  let manifest = format!(
    "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n"
  );
  write(root, "Cargo.toml", &manifest);
  write(root, "src/lib.rs", "pub mod api;\n");
}

pub enum Capture {
  Stdout,
  Stderr,
}

pub struct ProcOut {
  pub text: String,
  pub status: ProcExitStatus,
}

impl ProcOut {
  pub fn ok(self, what: &str) -> String {
    assert!(
      matches!(self.status, ProcExitStatus::Exited(0)),
      "{what} failed: {:?}\n{}",
      self.status,
      self.text
    );
    self.text
  }
}

/// Pipe only the stream under test. Inherit the other so it cannot block the child.
#[cfg(unix)]
pub fn run_proc(program: &Path, arg_li: &[&str], cwd: Option<&Path>, capture: Capture) -> ProcOut {
  use std::{io::Read, os::fd::FromRawFd, rc::Rc};

  use hio::proc::{ProcSpawnDriver, SpawnOpt, StdioMode};
  use hio_exec::Executor;
  use hio_trait::{DriverCfg, IntoPathView, Platform, WatchDriver};

  let (driver, _wake) = hio::PlatPlatform::new_driver(&DriverCfg::new()).expect("platform driver");
  let arg_view_li = arg_li
    .iter()
    .map(|arg| arg.into_path_view())
    .collect::<Vec<_>>();
  let opt = SpawnOpt::new()
    .with_arg_li(&arg_view_li)
    .with_cwd(cwd.map(|dir| dir.into_path_view()))
    .with_stdin(StdioMode::Null);
  let opt = match capture {
    Capture::Stdout => opt.with_stdout(StdioMode::Pipe),
    Capture::Stderr => opt.with_stderr(StdioMode::Pipe),
  };
  let spawned = driver
    .proc_spawn(program.into_path_view(), &opt, &[])
    .unwrap_or_else(|e| panic!("spawn {}: {e:?}", program.display()));
  let fd = spawned.stdout.or(spawned.stderr).expect("child pipe");
  // SAFETY: the only pipe read end is transferred once and closed by File.
  let mut pipe = unsafe { fs::File::from_raw_fd(fd) };
  let mut text = String::new();
  let read = pipe.read_to_string(&mut text);
  let exec = Executor::new(Rc::clone(&driver));
  let status = exec
    .block_on(driver.proc_wait_exit(spawned.pid))
    .expect("wait child");
  read.expect("read child output");
  ProcOut { text, status }
}

#[cfg(not(unix))]
pub fn run_proc(
  _program: &Path,
  _arg_li: &[&str],
  _cwd: Option<&Path>,
  _capture: Capture,
) -> ProcOut {
  panic!("child process tests require a Unix host");
}
