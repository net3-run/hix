//! Stable `Func` enum and Rust dispatcher generation.

mod fmt;

use std::{fs, io::ErrorKind, path::Path};

use ihash::{HashMap, HashMapExt, HashSet, HashSetExt};
use syn::{Expr, GenericArgument, Item, Lit, PathArguments, Type};

use self::fmt::FmtGen;
use crate::{
  err::{GenErr, GenResult, path_text},
  model::FwKind,
  plan::Plan,
  schema::{ApiIr, ArgIr, ArgMode, FnApi, ImportSet, RouteApi, SchemaDb, is_byte_slice},
  util::{HEADER, is_generated_file, unraw},
};

/// One entry of the generated stable function enum.
pub struct FuncEntry {
  /// Enum variant.
  pub variant: String,
  /// Wire id.
  pub id: u32,
  /// Whether the variant still exists.
  pub active: bool,
}

/// Assigns stable ids to every current function.
pub fn assign_func(ir: &ApiIr, rs_dir: &Path) -> GenResult<Vec<FuncEntry>> {
  let OldFunc {
    active: mut old_active,
    gone: mut old_gone,
    mut max_id,
  } = read_old(rs_dir)?;
  let mut variant_li = ir
    .route_li
    .iter()
    .flat_map(|r| r.fn_li.iter().map(|f| f.variant.clone()))
    .collect::<Vec<_>>();
  variant_li.sort();
  let mut out = Vec::with_capacity(variant_li.len() + old_active.len() + old_gone.len());
  for variant in variant_li {
    let id = if let Some(id) = old_active.remove(&variant) {
      id
    } else if let Some(id) = old_gone.remove(&variant) {
      id
    } else {
      max_id = max_id
        .checked_add(1)
        .ok_or_else(|| GenErr::new("function id overflow"))?;
      max_id
    };
    out.push(FuncEntry {
      variant,
      id,
      active: true,
    });
  }
  for (variant, id) in old_active {
    out.push(FuncEntry {
      variant,
      id,
      active: false,
    });
  }
  for (variant, id) in old_gone {
    out.push(FuncEntry {
      variant,
      id,
      active: false,
    });
  }
  out.sort_by(|a, b| a.id.cmp(&b.id).then_with(|| a.variant.cmp(&b.variant)));
  let mut seen = HashSet::new();
  for entry in &out {
    if !seen.insert(entry.id) {
      return Err(GenErr::new(format!(
        "duplicate function id {} in the existing generated enum",
        entry.id
      )));
    }
  }
  Ok(out)
}

/// Entries of the existing generated enum.
#[derive(Default)]
struct OldFunc {
  /// Active variants.
  active: HashMap<String, u32>,
  /// Commented variants.
  gone: HashMap<String, u32>,
  /// Highest id ever used.
  max_id: u32,
}

/// Reads the existing generated enum from `<rs_dir>/func.rs`.
///
/// The `rs_dir` directory is owned by the generator and `func.rs` is its only id
/// source. Missing, unreadable or malformed history is a hard error instead of a
/// silent renumbering: deleting the whole `rs_dir` directory is the explicit way
/// to renumber every function.
fn read_old(rs_dir: &Path) -> GenResult<OldFunc> {
  let func_path = rs_dir.join("func.rs");
  let text = match fs::read_to_string(&func_path) {
    Ok(text) => text,
    Err(err) if err.kind() == ErrorKind::NotFound => {
      if has_rs_file(rs_dir)? {
        return Err(GenErr::path(
          &func_path,
          format!(
            "missing while {} still holds generated `.rs` files; refusing to renumber, delete the whole output directory to renumber explicitly",
            path_text(rs_dir)
          ),
        ));
      }
      return Ok(OldFunc::default());
    }
    Err(err) => return Err(GenErr::path(&func_path, err)),
  };
  let ast =
    syn::parse_file(&text).map_err(|err| GenErr::at(&err, &func_path, err.span().start().line))?;
  let mut active = HashMap::new();
  let mut id_li = HashSet::new();
  let mut max_id = 0u32;
  let mut found = false;
  for item in ast.items {
    let Item::Enum(item_enum) = item else {
      continue;
    };
    if item_enum.ident != "Func" {
      continue;
    }
    let enum_line = item_enum.ident.span().start().line;
    if found {
      return Err(GenErr::at("duplicate `Func` enum", &func_path, enum_line));
    }
    found = true;
    for variant in item_enum.variants {
      let name = variant.ident.to_string();
      let line = variant.ident.span().start().line;
      let Some((_, expr)) = variant.discriminant else {
        return Err(GenErr::at(
          format!("function `{name}` must carry an explicit id"),
          &func_path,
          line,
        ));
      };
      let Expr::Lit(lit) = expr else {
        return Err(GenErr::at(
          format!("function `{name}` id must be an integer literal"),
          &func_path,
          line,
        ));
      };
      let Lit::Int(int) = lit.lit else {
        return Err(GenErr::at(
          format!("function `{name}` id must be an integer literal"),
          &func_path,
          line,
        ));
      };
      let id = int
        .base10_parse::<u32>()
        .map_err(|err| GenErr::at(format!("function `{name}` id: {err}"), &func_path, line))?;
      if id == 0 {
        return Err(GenErr::at(
          format!("function `{name}` id must be non-zero"),
          &func_path,
          line,
        ));
      }
      if active.contains_key(&name) {
        return Err(GenErr::at(
          format!("duplicate function `{name}`"),
          &func_path,
          line,
        ));
      }
      if !id_li.insert(id) {
        return Err(GenErr::at(
          format!("duplicate function id {id}"),
          &func_path,
          line,
        ));
      }
      max_id = max_id.max(id);
      active.insert(name, id);
    }
  }
  if !found {
    return Err(GenErr::at("missing `pub enum Func`", &func_path, 1));
  }
  // Retired variants are exactly the `// Name = Id,` comment lines left by the
  // emitter; every other comment shape means the file was tampered with.
  let mut gone = HashMap::new();
  for (idx, raw) in text.lines().enumerate() {
    let line_no = idx + 1;
    let line = raw.trim();
    if line.is_empty() || (idx == 0 && line == HEADER) {
      continue;
    }
    let Some(rest) = line.strip_prefix("//") else {
      continue;
    };
    let Some((name, value)) = rest.split_once('=') else {
      return Err(GenErr::at(
        format!("malformed retired function comment `{line}`"),
        &func_path,
        line_no,
      ));
    };
    let name = name.trim();
    let value = value.trim();
    let Some(value) = value.strip_suffix(',') else {
      return Err(GenErr::at(
        format!("retired function comment `{line}` must end with `,`"),
        &func_path,
        line_no,
      ));
    };
    if !is_ident(name) {
      return Err(GenErr::at(
        format!("retired function comment `{line}` has an invalid name"),
        &func_path,
        line_no,
      ));
    }
    let Ok(id) = value.trim().parse::<u32>() else {
      return Err(GenErr::at(
        format!("retired function comment `{line}` has an invalid id"),
        &func_path,
        line_no,
      ));
    };
    if id == 0 {
      return Err(GenErr::at(
        format!("retired function `{name}` id must be non-zero"),
        &func_path,
        line_no,
      ));
    }
    if gone.contains_key(name) {
      return Err(GenErr::at(
        format!("duplicate retired function `{name}`"),
        &func_path,
        line_no,
      ));
    }
    match active.get(name) {
      // A stale comment for a live id is dropped below.
      Some(&active_id) if active_id == id => {}
      Some(_) => {
        return Err(GenErr::at(
          format!("retired function `{name}` conflicts with a live id"),
          &func_path,
          line_no,
        ));
      }
      None => {
        if !id_li.insert(id) {
          return Err(GenErr::at(
            format!("duplicate function id {id}"),
            &func_path,
            line_no,
          ));
        }
      }
    }
    max_id = max_id.max(id);
    gone.insert(name.to_owned(), id);
  }
  for name in active.keys() {
    gone.remove(name);
  }
  Ok(OldFunc {
    active,
    gone,
    max_id,
  })
}

/// Whether `dir` directly holds any `.rs` file.
///
/// A missing directory means a first generation; every other read failure is an
/// error instead of an empty history.
fn has_rs_file(dir: &Path) -> GenResult<bool> {
  let entry_li = match fs::read_dir(dir) {
    Ok(entry_li) => entry_li,
    Err(err) if err.kind() == ErrorKind::NotFound => return Ok(false),
    Err(err) => return Err(GenErr::path(dir, err)),
  };
  for entry in entry_li {
    let entry = entry.map_err(|err| GenErr::path(dir, err))?;
    let path = entry.path();
    if path.extension().is_some_and(|ext| ext == "rs")
      && path.is_file()
      && is_generated_file(&path)?
    {
      return Ok(true);
    }
  }
  Ok(false)
}

/// Whether `name` is a plain Rust identifier.
fn is_ident(name: &str) -> bool {
  let mut char_li = name.chars();
  char_li
    .next()
    .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_')
    && char_li.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

/// Plans every Rust file; `func.rs` first and `mod.rs` last.
pub fn emit(plan: &mut Plan, ir: &mut ApiIr, func_li: &[FuncEntry]) -> GenResult<()> {
  let id_map = func_li
    .iter()
    .map(|entry| (entry.variant.clone(), entry.id))
    .collect::<HashMap<_, _>>();
  plan.rs("func.rs".to_owned(), func_rs(func_li))?;
  let mut mod_li = String::from("pub mod func;\n");
  let mut mount_chain = String::new();
  let db = &mut ir.db;
  for route in &ir.route_li {
    mod_li.push_str(&format!("pub mod {};\n", route.name));
    let http_path = if route.name == "root" {
      "/".to_owned()
    } else {
      format!("/{}", unraw(&route.name))
    };
    mount_chain.push_str(&format!(
      "\n    .put(\"{http_path}\", {}::service().with_cfg(cfg))",
      route.name
    ));
    let text = route_rs(db, route, &id_map)?;
    plan.rs(format!("{}.rs", unraw(&route.name)), text)?;
  }
  let mount_body = if mount_chain.is_empty() {
    "  let _ = cfg;\n  router\n".to_owned()
  } else {
    format!("  router{mount_chain}\n")
  };
  let mod_text = format!(
    "{HEADER}\n\n\
use hio_srv::{{Router, Service}};\n\
use hix::RpcCfg;\n\n\
{mod_li}\n\
/// Mounts every generated RPC route on `router` with default [`RpcCfg`].\n\
pub fn mount<S, C>(router: Router<S, C>) -> Router<S, impl Service<S>>\n\
where\n  \
S: 'static,\n  \
C: Service<S>,\n\
{{\n  \
mount_with(router, RpcCfg::default())\n\
}}\n\n\
/// Mounts every generated RPC route on `router` with `cfg`.\n\
pub fn mount_with<S, C>(router: Router<S, C>, cfg: RpcCfg) -> Router<S, impl Service<S>>\n\
where\n  \
S: 'static,\n  \
C: Service<S>,\n\
{{\n\
{mount_body}\
}}\n"
  );
  plan.rs("mod.rs".to_owned(), mod_text)
}

/// Renders the stable enum file.
fn func_rs(func_li: &[FuncEntry]) -> String {
  let mut out = format!(
    "{HEADER}\n\n#[repr(u32)]\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Func {{\n"
  );
  for entry in func_li {
    if entry.active {
      out.push_str(&format!("  {} = {},\n", entry.variant, entry.id));
    } else {
      out.push_str(&format!("  // {} = {},\n", entry.variant, entry.id));
    }
  }
  out.push_str("}\n");
  out
}

/// Per-function formatter helper names emitted for one route.
struct FnFmtSpec {
  arg_fn: Option<String>,
  item_fn: Option<String>,
  err_fn: Option<String>,
}

/// Renders one route dispatcher.
fn route_rs(
  db: &mut SchemaDb,
  route: &RouteApi,
  id_map: &HashMap<String, u32>,
) -> GenResult<String> {
  let mut import = ImportSet::new();
  for name in [
    "Service",
    "service",
    "_ctx",
    "func_id",
    "_call_id",
    "_arg",
    "tx",
    "a0",
    "result",
    "LOG_TARGET",
    "__buf",
    "__ok",
    "__val",
    "__s",
    "__f",
    "__b",
    "__it",
    "__k",
    "__v",
    "__e",
  ] {
    import.reserve(name);
  }
  let max_input = route
    .fn_li
    .iter()
    .map(|f| f.arg_li.len())
    .max()
    .unwrap_or(0);
  for idx in 0..max_input {
    import.reserve(&format!("v{idx}"));
  }
  let rc = import.add("std::rc::Rc");
  let ctx = import.add("hix::Ctx");
  let frame = import.add("hix::FrameTx");
  let func_meta = import.add("hix::FuncMeta");
  let handler = import.add("hix::RpcHandler");
  let service = import.add("hix::RpcService");
  let state = import.add("hix::State");

  let route_name = unraw(&route.name);
  let mut body = format!(
    "/// Log target of `{route_name}` calls.\nconst LOG_TARGET: &str = \"hix::{route_name}\";\n\n"
  );
  let mut borrow_map = HashMap::new();
  for (idx, f) in route.fn_li.iter().enumerate() {
    if f.arg_mode == ArgMode::Struct {
      let (text, borrow) = arg_struct(db, f, &mut import)?;
      borrow_map.insert(idx, borrow);
      body.push_str(&text);
      body.push('\n');
    }
  }

  let mut fmt_spec_li = Vec::with_capacity(route.fn_li.len());
  let helper_text = {
    let mut fmt_gen = FmtGen::new(db, &mut import);
    for (idx, f) in route.fn_li.iter().enumerate() {
      let id = func_id(id_map, route, &f.variant)?;
      let borrow = borrow_map.get(&idx).copied().unwrap_or(false);
      let arg_fn = fmt_gen.gen_fn_arg(id, f, borrow)?;
      let item_fn = match f.arg_li.iter().find_map(|arg| match arg {
        ArgIr::Fw {
          kind: FwKind::StreamTx,
          item_ty,
        } => item_ty.as_ref(),
        _ => None,
      }) {
        Some(item_ty) => Some(fmt_gen.gen_type_fn(&format!("item_{id}"), f.mod_idx, item_ty)?),
        None => None,
      };
      let err_fn = match &f.err_ty {
        Some(err_ty) => Some(fmt_gen.gen_type_fn(&format!("err_{id}"), f.mod_idx, err_ty)?),
        None => None,
      };
      fmt_spec_li.push(FnFmtSpec {
        arg_fn,
        item_fn,
        err_fn,
      });
    }
    let mut helper_text = String::new();
    fmt_gen.write_helper_li(&mut helper_text);
    helper_text
  };
  body.push_str(&helper_text);

  body.push_str("/// Route dispatcher.\npub struct Service;\n\n");
  body.push_str(&format!("impl {handler} for Service {{\n"));
  body.push_str("  fn writes_head(&self, func_id: u32) -> bool {\n");
  let head_li = route
    .fn_li
    .iter()
    .filter(|f| f.writes_head)
    .map(|f| func_id(id_map, route, &f.variant))
    .collect::<GenResult<Vec<_>>>()?;
  if head_li.is_empty() {
    body.push_str("    let _ = func_id;\n    false\n");
  } else {
    let pat = head_li
      .iter()
      .map(u32::to_string)
      .collect::<Vec<_>>()
      .join(" | ");
    body.push_str(&format!("    matches!(func_id, {pat})\n"));
  }
  body.push_str("  }\n\n");

  body.push_str(&format!(
    "  fn func_meta(&self, func_id: u32) -> Option<{func_meta}> {{\n    match func_id {{\n"
  ));
  for f in &route.fn_li {
    let id = func_id(id_map, route, &f.variant)?;
    let qual = format!("{route_name}::{}", unraw(&f.name));
    let rel = rel_file(&db.scan.pkg_dir, &f.file);
    let is_stream = f.item.is_some();
    body.push_str(&format!(
      "      {id} => Some({func_meta} {{\n        name: {qual:?},\n        target: LOG_TARGET,\n        file: Some({rel:?}),\n        line: Some({}),\n        is_stream: {is_stream},\n      }}),\n",
      f.line
    ));
  }
  body.push_str("      _ => None,\n    }\n  }\n\n");

  body.push_str(&format!(
    "  async fn call(\n    &self,\n    _ctx: {rc}<{ctx}>,\n    func_id: u32,\n    _call_id: u32,\n    _arg: Vec<u8>,\n    tx: {frame},\n  ) {{\n"
  ));
  body.push_str("    match func_id {\n");
  for (idx, f) in route.fn_li.iter().enumerate() {
    let id = func_id(id_map, route, &f.variant)?;
    body.push_str(&format!("      {id} => {{\n"));
    body.push_str(&fn_body(db, f, &fmt_spec_li[idx], &mut import)?);
    body.push_str("      }\n");
  }
  body.push_str(&format!(
    "      _ => {{\n        let _ = tx.send_status({state}::MissFunc).await;\n      }}\n"
  ));
  body.push_str("    }\n  }\n}\n\n");
  body.push_str(&format!(
    "/// Builds the route service.\npub fn service() -> {service}<Service> {{\n  {service}::new(Service)\n}}\n"
  ));
  let mut out = format!("{HEADER}\n\n");
  for line in import.line_li() {
    out.push_str(&line);
    out.push('\n');
  }
  out.push('\n');
  out.push_str(&body);
  Ok(out)
}

/// Package-relative forward-slash path of `file`.
fn rel_file(pkg_dir: &Path, file: &Path) -> String {
  let rel = match file.strip_prefix(pkg_dir) {
    Ok(rel) => rel,
    Err(_) => {
      return file
        .file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    }
  };
  rel
    .components()
    .map(|c| c.as_os_str().to_string_lossy().into_owned())
    .collect::<Vec<_>>()
    .join("/")
}

/// Resolves the wire id of `variant`, which the function enum must contain.
pub(crate) fn func_id(
  id_map: &HashMap<String, u32>,
  route: &RouteApi,
  variant: &str,
) -> GenResult<u32> {
  id_map.get(variant).copied().ok_or_else(|| {
    GenErr::new(format!(
      "route `{}` references function `{variant}` missing from the generated enum",
      route.name
    ))
  })
}

/// Renders one generated argument wrapper and reports whether it borrows `'a`.
fn arg_struct(db: &mut SchemaDb, f: &FnApi, import: &mut ImportSet) -> GenResult<(String, bool)> {
  let mut field_text_li = Vec::new();
  let mut borrow = false;
  for arg in &f.arg_li {
    let ArgIr::Biz { ty, .. } = arg else {
      continue;
    };
    if needs_life(ty) {
      borrow = true;
    }
  }
  let life = if borrow { Some("'a") } else { None };
  for arg in &f.arg_li {
    let ArgIr::Biz {
      name, ty, optional, ..
    } = arg
    else {
      continue;
    };
    let ty = if is_byte_slice(ty) {
      "Vec<u8>".to_owned()
    } else {
      db.rust_type(f.mod_idx, ty, life, import)?
    };
    let attr = if *optional {
      "  #[icode(default)]\n"
    } else {
      ""
    };
    field_text_li.push(format!("{attr}  {name}: {ty},"));
  }
  let generic = if borrow { "<'a>" } else { "" };
  Ok((
    format!(
      "/// Generated argument wrapper.\n#[derive(icode::Decode)]\nstruct __{}Args{generic} {{\n{}\n}}\n",
      f.variant,
      field_text_li.join("\n")
    ),
    borrow,
  ))
}

/// Renders one match arm body.
fn fn_body(
  db: &mut SchemaDb,
  f: &FnApi,
  fmt: &FnFmtSpec,
  import: &mut ImportSet,
) -> GenResult<String> {
  let state = import.add("hix::State");
  let mut out = String::new();
  let decode_ty = match f.arg_mode {
    ArgMode::Empty => None,
    ArgMode::Direct => {
      let ty = f
        .arg_li
        .iter()
        .find_map(|arg| match arg {
          ArgIr::Biz { ty, .. } => Some(ty),
          ArgIr::Fw { .. } => None,
        })
        .ok_or_else(|| GenErr::new("internal: direct argument is missing"))?;
      Some(db.rust_type(f.mod_idx, ty, None, import)?)
    }
    ArgMode::Struct => Some(format!("__{}Args", f.variant)),
  };

  if let Some(ref decode_ty) = decode_ty {
    out.push_str(&format!(
      "        let a0 = match icode::decode::<{decode_ty}>(&_arg) {{\n          Ok(v) => v,\n          Err(e) => {{\n            if tx.wants_err_log(LOG_TARGET) {{\n              tx.set_err_log(e.to_string());\n            }}\n            let _ = tx.send_status({state}::ArgsInvalid).await;\n            return;\n          }}\n        }};\n"
    ));
    if let Some(ref arg_fn) = fmt.arg_fn {
      out.push_str(&format!(
        "        if tx.wants_arg_eager(LOG_TARGET) {{\n          let mut __buf = tx.arg_buf();\n          {arg_fn}(&mut __buf, &a0);\n          tx.set_arg_log(__buf.finish());\n        }}\n"
      ));
    }
  } else {
    out.push_str(
      "        if tx.wants_arg_eager(LOG_TARGET) {\n          tx.set_arg_log(String::new());\n        }\n",
    );
  }

  let mut call_arg_li = Vec::new();
  for (pos, arg) in f.arg_li.iter().enumerate() {
    match arg {
      ArgIr::Biz { name, ty, .. } => {
        call_arg_li.push(match f.arg_mode {
          ArgMode::Direct => "a0".to_owned(),
          _ if is_byte_slice(ty) => format!("&a0.{name}"),
          _ => format!("a0.{name}"),
        });
      }
      ArgIr::Fw { kind, item_ty, .. } => {
        let var = format!("v{pos}");
        match kind {
          FwKind::Ctx => call_arg_li.push("&_ctx".to_owned()),
          FwKind::SetCookie | FwKind::SetHeader => {
            let handle = import.add(kind.path());
            let rc = import.add("std::rc::Rc");
            out.push_str(&format!(
              "        let {var} = {handle}::new({rc}::clone(&_ctx));\n"
            ));
            call_arg_li.push(var);
          }
          FwKind::StreamTx => {
            let ty = match item_ty {
              Some(ty) => db.rust_type(f.mod_idx, ty, None, import)?,
              None => "()".to_owned(),
            };
            if let Some(ref item_fn) = fmt.item_fn {
              out.push_str(&format!(
                "        let {var} = tx.stream_tx_fmt::<{ty}>({item_fn});\n"
              ));
            } else {
              out.push_str(&format!("        let {var} = tx.stream_tx::<{ty}>();\n"));
            }
            call_arg_li.push(var);
          }
          FwKind::Ext | FwKind::Uid | FwKind::UidOr0 => {
            let extract = if let Some(ty) = item_ty {
              let ty = db.rust_type(f.mod_idx, ty, None, import)?;
              let ext = import.add(kind.path());
              call_arg_li.push(format!("{ext}({var})"));
              format!("_ctx.extract::<{ty}>()")
            } else {
              let uid = import.add(kind.path());
              let method = if *kind == FwKind::UidOr0 {
                "or_0"
              } else {
                "require"
              };
              call_arg_li.push(var.clone());
              format!("{uid}::{method}(&_ctx)")
            };
            let late_block = if decode_ty.is_some()
              && let Some(ref arg_fn) = fmt.arg_fn
            {
              format!(
                "            if tx.wants_arg_late(LOG_TARGET, true) {{\n              let mut __buf = tx.arg_buf();\n              {arg_fn}(&mut __buf, &a0);\n              tx.set_arg_log(__buf.finish());\n            }}\n"
              )
            } else {
              "            if tx.wants_arg_late(LOG_TARGET, true) {\n              tx.set_arg_log(String::new());\n            }\n".to_owned()
            };
            out.push_str(&format!(
              "        let {var} = match {extract}.await {{\n          Ok(v) => v,\n          Err(e) => {{\n{late_block}            let _ = tx.send_state(e.0, e.1).await;\n            return;\n          }}\n        }};\n"
            ));
          }
          FwKind::State => {}
        }
      }
    }
  }
  let fn_path = fn_rust_path(db, f);
  let fn_alias = import.add(&fn_path);
  out.push_str(&format!(
    "        let result = {fn_alias}({}).await;\n        let __ok = result.is_ok();\n",
    call_arg_li.join(", ")
  ));
  if let Some(ref err_fn) = fmt.err_fn {
    let api_err = import.add("hix::ApiErr");
    out.push_str(&format!(
      "        if let Err({api_err}::Biz(ref __e)) = result\n          && tx.wants_err_log(LOG_TARGET)\n        {{\n          let mut __buf = tx.err_buf();\n          {err_fn}(&mut __buf, __e);\n          tx.set_err_log(__buf.finish());\n        }}\n"
    ));
  }
  if f.item.is_some() {
    out.push_str("        let _ = tx.reply_stream(result).await;\n");
  } else {
    out.push_str("        let _ = tx.reply(result).await;\n");
  }
  if let Some(ref decode_ty) = decode_ty
    && let Some(ref arg_fn) = fmt.arg_fn
  {
    out.push_str(&format!(
      "        if tx.wants_arg_late(LOG_TARGET, !__ok)\n          && let Ok(a0) = icode::decode::<{decode_ty}>(&_arg)\n        {{\n          let mut __buf = tx.arg_buf();\n          {arg_fn}(&mut __buf, &a0);\n          tx.set_arg_log(__buf.finish());\n        }}\n"
    ));
  } else {
    out.push_str(
      "        if tx.wants_arg_late(LOG_TARGET, !__ok) {\n          tx.set_arg_log(String::new());\n        }\n",
    );
  }
  Ok(out)
}

/// Absolute Rust path of one business function.
fn fn_rust_path(db: &SchemaDb, f: &FnApi) -> String {
  let mut seg_li = vec!["crate".to_owned()];
  seg_li.extend(db.scan.api_mod_li().iter().cloned());
  seg_li.extend(db.scan.module_li[f.mod_idx].path_li.iter().cloned());
  seg_li.push(f.name.clone());
  seg_li.join("::")
}

/// Whether the wrapper needs a lifetime parameter for this field.
fn needs_life(ty: &Type) -> bool {
  if is_byte_slice(ty) {
    return false;
  }
  has_life(ty)
}

/// Whether a type mentions a lifetime, so the wrapper needs one.
fn has_life(ty: &Type) -> bool {
  match ty {
    Type::Reference(_) => true,
    Type::Path(path) => {
      // `Cow` always borrows from the request even when the lifetime is elided.
      if path.path.segments.last().is_some_and(|s| s.ident == "Cow") {
        return true;
      }
      if let Some(last) = path.path.segments.last()
        && let PathArguments::AngleBracketed(bracket) = &last.arguments
        && bracket
          .args
          .iter()
          .any(|arg| matches!(arg, GenericArgument::Lifetime(_)))
      {
        return true;
      }
      path.path.segments.iter().any(|seg| match &seg.arguments {
        PathArguments::AngleBracketed(bracket) => bracket.args.iter().any(|arg| match arg {
          GenericArgument::Type(inner) => has_life(inner),
          _ => false,
        }),
        _ => false,
      })
    }
    Type::Slice(slice) => has_life(&slice.elem),
    Type::Array(array) => has_life(&array.elem),
    Type::Tuple(tuple) => tuple.elems.iter().any(has_life),
    Type::Paren(paren) => has_life(&paren.elem),
    Type::Group(group) => has_life(&group.elem),
    _ => false,
  }
}
