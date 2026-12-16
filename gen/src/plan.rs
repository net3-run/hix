//! Output plan that rejects colliding paths before the first byte is written.

use std::{fs, io::ErrorKind, path::Path};

use ihash::{HashMap, HashSet, HashSetExt};

use crate::{
  HIX_SUFFIX, SHARED_DIR,
  err::{GenErr, GenResult},
  util,
};

/// Output tree of one generated file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tree {
  /// Rust dispatcher tree.
  Rs,
  /// JavaScript and declaration tree.
  Js,
}

impl Tree {
  /// Prefix that keeps the two trees from colliding with each other.
  const fn tag(self) -> &'static str {
    match self {
      Self::Rs => "rs",
      Self::Js => "js",
    }
  }
}

/// One planned file.
struct PlanFile {
  /// Output tree.
  tree: Tree,
  /// Path segments below the tree root.
  seg_li: Vec<String>,
  /// File text.
  text: String,
}

/// Every generated file, deduplicated on its case-folded path.
///
/// Both trees are planned and checked in full before `write` touches the disk,
/// so a conflict never leaves a half written tree behind. File systems that
/// fold case would merge `Foo.rs` and `foo.rs`, hence the check is ASCII case
/// insensitive regardless of the host file system. Non-ASCII paths are
/// rejected because they fold differently across file systems (`ß` folds to
/// `ss` on APFS but not on NTFS), so only ASCII paths compare the same
/// everywhere.
#[derive(Default)]
pub struct Plan {
  /// Planned files in write order.
  file_li: Vec<PlanFile>,
  /// Folded path to the first original path.
  path_map: HashMap<String, String>,
}

impl Plan {
  /// Plans one Rust file.
  pub fn rs(&mut self, name: String, text: String) -> GenResult<()> {
    self.push(Tree::Rs, vec![name], text)
  }

  /// Plans one JavaScript or declaration file.
  pub fn js(&mut self, seg_li: Vec<String>, text: String) -> GenResult<()> {
    self.push(Tree::Js, seg_li, text)
  }

  /// Plans one file, rejecting any path that an ASCII case folding file system
  /// would merge with an already planned one.
  ///
  /// Non-ASCII paths are rejected up front because no folding rule in the
  /// standard library matches every host file system.
  fn push(&mut self, tree: Tree, seg_li: Vec<String>, text: String) -> GenResult<()> {
    let path = format!("{}/{}", tree.tag(), seg_li.join("/"));
    if !path.is_ascii() {
      return Err(GenErr::new(format!(
        "generated output path `{path}` is not ASCII; generated paths must be ASCII to fold consistently on every file system"
      )));
    }
    let key = path.to_ascii_lowercase();
    if let Some(first) = self.path_map.insert(key, path.clone()) {
      return Err(GenErr::new(format!(
        "generated output path conflict: `{first}` and `{path}` map to the same path on a case-insensitive filesystem"
      )));
    }
    self.file_li.push(PlanFile { tree, seg_li, text });
    Ok(())
  }

  /// Writes every planned file and prunes stale generated files left behind by
  /// deleted routes or types without touching hand-written code.
  pub fn write(&self, rs_dir: &Path, js_dir: &Path) -> GenResult<()> {
    // Fail before writing either tree if a destination belongs to the application.
    for file in self.file_li.iter().filter(|file| file.tree == Tree::Js) {
      let mut path = js_dir.to_path_buf();
      path.extend(&file.seg_li);
      match fs::symlink_metadata(&path) {
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        Err(err) => return Err(GenErr::path(&path, err)),
        Ok(meta) if meta.is_file() && util::is_generated_file(&path)? => {}
        Ok(_) => {
          return Err(GenErr::path(
            &path,
            "refusing to overwrite a hand-written file",
          ));
        }
      }
    }
    let mut rs_keep = HashSet::new();
    let mut js_keep = HashSet::new();
    for file in &self.file_li {
      let rel_key = file.seg_li.join("/").to_ascii_lowercase();
      let root = match file.tree {
        Tree::Rs => {
          rs_keep.insert(rel_key);
          rs_dir
        }
        Tree::Js => {
          js_keep.insert(rel_key);
          js_dir
        }
      };
      let mut path = root.to_path_buf();
      path.extend(&file.seg_li);
      util::write_out(&path, &file.text)?;
    }
    prune_rs(rs_dir, &rs_keep)?;
    prune_js(js_dir, &js_keep)?;
    Ok(())
  }
}

/// Removes stale generated `.rs` files in `rs_dir` outside `keep`.
fn prune_rs(rs_dir: &Path, keep: &HashSet<String>) -> GenResult<()> {
  let entry_li = match fs::read_dir(rs_dir) {
    Ok(entry_li) => entry_li,
    Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
    Err(err) => return Err(GenErr::path(rs_dir, err)),
  };
  for entry in entry_li {
    let entry = entry.map_err(|e| GenErr::path(rs_dir, e))?;
    let path = entry.path();
    if path.extension().is_none_or(|ext| ext != "rs") || !path.is_file() {
      continue;
    }
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
      continue;
    };
    if !keep.contains(&name.to_ascii_lowercase()) && util::is_generated_file(&path)? {
      fs::remove_file(&path).map_err(|e| GenErr::path(&path, e))?;
    }
  }
  Ok(())
}

/// Removes stale `higen`-owned JS/DTS files in `js_dir` without touching
/// component source files (`_.js`, `_.styl`, `i18n/`, `demo/`, etc.).
fn prune_js(js_dir: &Path, keep: &HashSet<String>) -> GenResult<()> {
  let entry_li = match fs::read_dir(js_dir) {
    Ok(entry_li) => entry_li,
    Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
    Err(err) => return Err(GenErr::path(js_dir, err)),
  };
  for entry in entry_li {
    let entry = entry.map_err(|e| GenErr::path(js_dir, e))?;
    let path = entry.path();
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
      continue;
    };
    if !name.ends_with(HIX_SUFFIX)
      || name.starts_with('.')
      || !entry
        .file_type()
        .map_err(|err| GenErr::path(&path, err))?
        .is_dir()
    {
      continue;
    }
    let removed = if name.eq_ignore_ascii_case(SHARED_DIR) {
      prune_shared_dir(&path, name, keep)?
    } else {
      prune_js_pair(&path, name, keep)?
    };
    if removed {
      remove_if_empty(&path)?;
    }
  }
  Ok(())
}

/// Prunes `<dir>/api.js` and `<dir>/api.d.ts` when stale and `higen`-generated.
fn prune_js_pair(dir: &Path, prefix: &str, keep: &HashSet<String>) -> GenResult<bool> {
  let mut removed = false;
  for file_name in ["api.js", "api.d.ts"] {
    let rel = format!("{prefix}/{file_name}");
    if keep.contains(&rel.to_ascii_lowercase()) {
      continue;
    }
    let path = dir.join(file_name);
    if path.is_file() && !path.is_symlink() && util::is_generated_file(&path)? {
      fs::remove_file(&path).map_err(|e| GenErr::path(&path, e))?;
      removed = true;
    }
  }
  Ok(removed)
}

/// Recursively removes stale generated `.js` / `.d.ts` files under the shared `api.hix/` directory.
fn prune_shared_dir(dir: &Path, rel_prefix: &str, keep: &HashSet<String>) -> GenResult<bool> {
  let mut removed = false;
  let entry_li = fs::read_dir(dir).map_err(|err| GenErr::path(dir, err))?;
  for entry in entry_li {
    let entry = entry.map_err(|e| GenErr::path(dir, e))?;
    let path = entry.path();
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
      continue;
    };
    let rel = format!("{rel_prefix}/{name}");
    let ty = entry.file_type().map_err(|err| GenErr::path(&path, err))?;
    if ty.is_dir() {
      if prune_shared_dir(&path, &rel, keep)? {
        remove_if_empty(&path)?;
        removed = true;
      }
    } else if ty.is_file()
      && !matches!(name, "_.js" | "_.d.ts")
      && (name.ends_with(".js") || name.ends_with(".d.ts"))
      && !keep.contains(&rel.to_ascii_lowercase())
      && util::is_generated_file(&path)?
    {
      fs::remove_file(&path).map_err(|e| GenErr::path(&path, e))?;
      removed = true;
    }
  }
  Ok(removed)
}

/// Removes an empty directory cleanly (ignoring non-empty errors).
fn remove_if_empty(dir: &Path) -> GenResult<()> {
  match fs::remove_dir(dir) {
    Ok(()) => Ok(()),
    Err(err) if err.kind() == ErrorKind::DirectoryNotEmpty => Ok(()),
    Err(err) => Err(GenErr::path(dir, err)),
  }
}
