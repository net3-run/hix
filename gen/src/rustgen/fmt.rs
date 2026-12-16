//! Rust formatter code generation for RPC arguments, stream items and business errors.

use ihash::{HashMap, HashMapExt};
use syn::{GenericArgument, PathArguments, Type};

use crate::{
  err::{GenErr, GenResult},
  model::{DefBody, FieldDef, TyTarget, VariantDef},
  scan::{BYTES, STR, UNIT},
  schema::{ArgIr, ArgMode, FnApi, ImportSet, SchemaDb, is_byte_slice},
  util::unraw,
};

/// Concrete type substitution bound to the module where that type was written.
#[derive(Clone)]
struct SubstTy {
  mod_idx: usize,
  ty: Type,
}

/// Generates readable `ArgBuf` formatter helpers for one route module.
pub(super) struct FmtGen<'a> {
  db: &'a mut SchemaDb,
  import: &'a mut ImportSet,
  /// Cached helper name keyed by `(def_idx, rendered_concrete_type)`.
  fn_map: HashMap<(usize, String), String>,
  /// Rendered helper functions emitted above `pub struct Service;`.
  helper_li: Vec<String>,
}

impl<'a> FmtGen<'a> {
  /// Creates an empty formatter generator for one route file.
  pub(super) fn new(db: &'a mut SchemaDb, import: &'a mut ImportSet) -> Self {
    Self {
      db,
      import,
      fn_map: HashMap::new(),
      helper_li: Vec::new(),
    }
  }

  /// Appends all generated helper functions into `out`.
  pub(super) fn write_helper_li(&self, out: &mut String) {
    for helper in &self.helper_li {
      out.push_str(helper);
      out.push('\n');
    }
  }

  /// Generates the argument formatter helper for `f` when it accepts business args.
  pub(super) fn gen_fn_arg(
    &mut self,
    fn_id: u32,
    f: &FnApi,
    borrow: bool,
  ) -> GenResult<Option<String>> {
    let biz_li = f
      .arg_li
      .iter()
      .filter_map(|arg| match arg {
        ArgIr::Biz { name, ty, .. } => Some((name.clone(), ty.clone())),
        ArgIr::Fw { .. } => None,
      })
      .collect::<Vec<_>>();
    if biz_li.is_empty() {
      return Ok(None);
    }
    let arg_buf = self.import.add("hix::ArgBuf");
    let fn_name = format!("__fmt_arg_{fn_id}");
    let param_ty = match f.arg_mode {
      ArgMode::Direct => self
        .db
        .rust_type(f.mod_idx, &biz_li[0].1, None, self.import)?,
      ArgMode::Struct => {
        let generic = if borrow { "<'_>" } else { "" };
        format!("__{}Args{generic}", f.variant)
      }
      ArgMode::Empty => return Ok(None),
    };
    let mut inner_body = String::from("  let mut __s = buf.scope();\n");
    let subst = HashMap::new();
    match f.arg_mode {
      ArgMode::Direct => {
        let (name, ty) = &biz_li[0];
        let bare = unraw(name);
        if is_sensitive_name(bare) {
          inner_body.push_str(&format!("  __s.redacted({bare:?});\n"));
        } else {
          let expr = self.fmt_type(f.mod_idx, ty, "__val", &subst, "__b")?;
          inner_body.push_str(&format!("  __s.field({bare:?}, |__b| {expr});\n"));
        }
      }
      ArgMode::Struct => {
        for (name, ty) in &biz_li {
          let bare = unraw(name);
          if is_sensitive_name(bare) {
            inner_body.push_str(&format!("  __s.redacted({bare:?});\n"));
          } else {
            let field_ref = format!("&__val.{name}");
            let expr = self.fmt_type(f.mod_idx, ty, &field_ref, &subst, "__b")?;
            inner_body.push_str(&format!("  __s.field({bare:?}, |__b| {expr});\n"));
          }
        }
      }
      ArgMode::Empty => {}
    }
    let val_param = if contains_ident(&inner_body, "__val") {
      "__val"
    } else {
      "_"
    };
    self.helper_li.push(format!(
      "fn {fn_name}(buf: &mut {arg_buf}, {val_param}: &{param_ty}) {{\n{inner_body}}}\n"
    ));
    Ok(Some(fn_name))
  }

  /// Generates a typed formatter helper `fn(&mut ArgBuf, &T)` for stream items or errors.
  pub(super) fn gen_type_fn(
    &mut self,
    suffix: &str,
    mod_idx: usize,
    ty: &Type,
  ) -> GenResult<String> {
    let arg_buf = self.import.add("hix::ArgBuf");
    let rust_ty = self.db.rust_type(mod_idx, ty, None, self.import)?;
    let fn_name = format!("__fmt_{suffix}");
    let subst = HashMap::new();
    let body_expr = self.fmt_type(mod_idx, ty, "__val", &subst, "buf")?;
    let val_param = if contains_ident(&body_expr, "__val") {
      "__val"
    } else {
      "_"
    };
    self.helper_li.push(format!(
      "fn {fn_name}(buf: &mut {arg_buf}, {val_param}: &{rust_ty}) {{\n  {body_expr};\n}}\n"
    ));
    Ok(fn_name)
  }

  /// Renders a formatting expression that writes `expr` (of type `&ty`) into `buf_var`.
  fn fmt_type(
    &mut self,
    mod_idx: usize,
    ty: &Type,
    expr: &str,
    subst: &HashMap<String, SubstTy>,
    buf_var: &str,
  ) -> GenResult<String> {
    if is_byte_slice(ty) {
      return Ok(format!("{buf_var}.byte_val({expr})"));
    }
    match ty {
      Type::Paren(paren) => self.fmt_type(mod_idx, &paren.elem, expr, subst, buf_var),
      Type::Group(group) => self.fmt_type(mod_idx, &group.elem, expr, subst, buf_var),
      Type::Reference(reference) => self.fmt_type(mod_idx, &reference.elem, expr, subst, buf_var),
      Type::Slice(slice) => {
        if is_u8_ty(&slice.elem) {
          return Ok(format!("{buf_var}.byte_val({expr})"));
        }
        let inner = self.fmt_type(mod_idx, &slice.elem, "__it", subst, "__b")?;
        let pat = if contains_ident(&inner, "__it") {
          "__it"
        } else {
          "_"
        };
        Ok(format!(
          "{buf_var}.seq_val(({expr}).iter(), |__b, {pat}| {inner})"
        ))
      }
      Type::Array(array) => {
        let inner = self.fmt_type(mod_idx, &array.elem, "__it", subst, "__b")?;
        let pat = if contains_ident(&inner, "__it") {
          "__it"
        } else {
          "_"
        };
        Ok(format!(
          "{buf_var}.seq_val(({expr}).iter(), |__b, {pat}| {inner})"
        ))
      }
      Type::Tuple(tuple) => {
        if tuple.elems.is_empty() {
          return Ok(format!("{buf_var}.raw(\"()\")"));
        }
        let mut stmt_li = Vec::with_capacity(tuple.elems.len());
        for (idx, elem) in tuple.elems.iter().enumerate() {
          let elem_ref = format!("&({expr}).{idx}");
          let inner = self.fmt_type(mod_idx, elem, &elem_ref, subst, "__b")?;
          stmt_li.push(format!("__f.item(|__b| {inner});"));
        }
        Ok(format!(
          "{buf_var}.tuple_val(\"\", |__f| {{ {} }})",
          stmt_li.join(" ")
        ))
      }
      Type::Path(path) => {
        if path.qself.is_none()
          && path.path.segments.len() == 1
          && let Some(sub) = subst.get(&path.path.segments[0].ident.to_string()).cloned()
        {
          return self.fmt_type(sub.mod_idx, &sub.ty, expr, &HashMap::new(), buf_var);
        }
        let seg_li = path
          .path
          .segments
          .iter()
          .map(|s| s.ident.to_string())
          .collect::<Vec<_>>();
        let target = self.db.scan.resolve_path(mod_idx, &seg_li)?;
        let arg_li = path_type_arg_li(&path.path);
        match target {
          TyTarget::Prim(id) => Ok(match id {
            UNIT => format!("{buf_var}.raw(\"()\")"),
            STR => format!("{buf_var}.str_val({expr})"),
            BYTES => format!("{buf_var}.byte_val({expr})"),
            _ => format!("{buf_var}.display_val({expr})"),
          }),
          TyTarget::Cow => Ok(format!("{buf_var}.str_val({expr})")),
          TyTarget::Phantom => Ok(format!("{buf_var}.raw(\"PhantomData\")")),
          TyTarget::Deref => {
            let inner_ty = arg_li
              .first()
              .ok_or_else(|| GenErr::new("deref wrapper missing inner type"))?;
            self.fmt_type(mod_idx, inner_ty, &format!("(&**({expr}))"), subst, buf_var)
          }
          TyTarget::Option => {
            let inner_ty = arg_li
              .first()
              .ok_or_else(|| GenErr::new("Option missing inner type"))?;
            let inner = self.fmt_type(mod_idx, inner_ty, "__v", subst, "__b")?;
            let option = self.import.add("core::option::Option");
            // Only forward concrete helpers. Reference coercions still need the closure.
            if subst.is_empty()
              && matches!(inner_ty, Type::Path(_))
              && let Some(helper) = inner.strip_suffix("(__b, __v)")
              && helper
                .strip_prefix("__fmt_t")
                .is_some_and(|i| i.parse::<usize>().is_ok())
            {
              return Ok(format!(
                "{buf_var}.opt_val({option}::as_ref({expr}), {helper})"
              ));
            }
            let pat = if contains_ident(&inner, "__v") {
              "__v"
            } else {
              "_"
            };
            Ok(format!(
              "{buf_var}.opt_val({option}::as_ref({expr}), |__b, {pat}| {inner})"
            ))
          }
          TyTarget::Vec => {
            let inner_ty = arg_li
              .first()
              .ok_or_else(|| GenErr::new("sequence missing inner type"))?;
            let inner = self.fmt_type(mod_idx, inner_ty, "__it", subst, "__b")?;
            let pat = if contains_ident(&inner, "__it") {
              "__it"
            } else {
              "_"
            };
            Ok(format!(
              "{buf_var}.seq_val(({expr}).iter(), |__b, {pat}| {inner})"
            ))
          }
          TyTarget::Map => {
            let key_ty = arg_li
              .first()
              .ok_or_else(|| GenErr::new("map missing key type"))?;
            let val_ty = arg_li
              .get(1)
              .ok_or_else(|| GenErr::new("map missing value type"))?;
            let fk = self.fmt_type(mod_idx, key_ty, "__k", subst, "__b")?;
            let fv = self.fmt_type(mod_idx, val_ty, "__v", subst, "__b")?;
            let k_pat = if contains_ident(&fk, "__k") {
              "__k"
            } else {
              "_"
            };
            let v_pat = if contains_ident(&fv, "__v") {
              "__v"
            } else {
              "_"
            };
            Ok(format!(
              "{buf_var}.map_val(({expr}).iter(), |__b, {k_pat}| {fk}, |__b, {v_pat}| {fv})"
            ))
          }
          TyTarget::Result => {
            let ok_ty = arg_li
              .first()
              .ok_or_else(|| GenErr::new("Result missing ok type"))?;
            let err_ty = arg_li
              .get(1)
              .ok_or_else(|| GenErr::new("Result missing err type"))?;
            let ok_fmt = self.fmt_type(mod_idx, ok_ty, "__v", subst, buf_var)?;
            let err_fmt = self.fmt_type(mod_idx, err_ty, "__e", subst, buf_var)?;
            let ok_pat = if contains_ident(&ok_fmt, "__v") {
              "__v"
            } else {
              "_"
            };
            let err_pat = if contains_ident(&err_fmt, "__e") {
              "__e"
            } else {
              "_"
            };
            Ok(format!(
              "match {expr} {{ Ok({ok_pat}) => {{ {buf_var}.raw(\"Ok(\"); {ok_fmt}; {buf_var}.raw(\")\"); }} Err({err_pat}) => {{ {buf_var}.raw(\"Err(\"); {err_fmt}; {buf_var}.raw(\")\"); }} }}"
            ))
          }
          TyTarget::Def(def_idx) => {
            let sub_ty = subst_syn_type(ty, mod_idx, self.db, subst)?;
            let concrete_rust_ty = self.db.rust_type(mod_idx, &sub_ty, None, self.import)?;
            let fn_name =
              self.ensure_def_helper(def_idx, &concrete_rust_ty, mod_idx, &arg_li, subst)?;
            Ok(format!("{fn_name}({buf_var}, {expr})"))
          }
          _ => Ok(format!("{buf_var}.raw(\"?\")")),
        }
      }
      _ => Ok(format!("{buf_var}.raw(\"?\")")),
    }
  }

  /// Ensures one concrete user struct/enum/alias helper exists and returns its name.
  fn ensure_def_helper(
    &mut self,
    def_idx: usize,
    concrete_rust_ty: &str,
    caller_mod_idx: usize,
    arg_li: &[&Type],
    caller_subst: &HashMap<String, SubstTy>,
  ) -> GenResult<String> {
    let key = (def_idx, concrete_rust_ty.to_owned());
    if let Some(name) = self.fn_map.get(&key) {
      return Ok(name.clone());
    }

    let def_body = self.db.scan.def_li[def_idx].body.clone();
    let def_mod_idx = self.db.scan.def_li[def_idx].mod_idx;
    let def_name = self.db.scan.def_li[def_idx].name.clone();
    let def_generic_li = self.db.scan.def_li[def_idx].generic_li.clone();
    let def_default_li = self.db.scan.def_li[def_idx].default_li.clone();

    let mut inner_subst = HashMap::new();
    for (idx, param) in def_generic_li.iter().enumerate() {
      if let Some(&arg_ty) = arg_li.get(idx) {
        let mut resolved = subst_syn_type(arg_ty, caller_mod_idx, self.db, caller_subst)?;
        self.db.qualify_path_mut(caller_mod_idx, &mut resolved)?;
        inner_subst.insert(
          param.clone(),
          SubstTy {
            mod_idx: caller_mod_idx,
            ty: resolved,
          },
        );
      } else if let Some(Some(default_ty)) = def_default_li.get(idx) {
        let mut resolved = subst_syn_type(default_ty, def_mod_idx, self.db, &inner_subst)?;
        self.db.qualify_path_mut(def_mod_idx, &mut resolved)?;
        inner_subst.insert(
          param.clone(),
          SubstTy {
            mod_idx: def_mod_idx,
            ty: resolved,
          },
        );
      }
    }

    let fn_name = format!("__fmt_t{}", self.fn_map.len());
    self.fn_map.insert(key, fn_name.clone());
    let arg_buf = self.import.add("hix::ArgBuf");

    if let DefBody::Alias(alias_ty) = def_body {
      let body = self.fmt_type(def_mod_idx, &alias_ty, "__val", &inner_subst, "buf")?;
      let val_param = if contains_ident(&body, "__val") {
        "__val"
      } else {
        "_"
      };
      self.helper_li.push(format!(
        "fn {fn_name}(buf: &mut {arg_buf}, {val_param}: &{concrete_rust_ty}) {{\n  {body};\n}}\n"
      ));
      return Ok(fn_name);
    }

    let body = match def_body {
      DefBody::Struct(field_li) => self.render_struct(def_idx, &field_li, &inner_subst)?,
      DefBody::Enum(var_li) => {
        let enum_path = self.db.def_rust_path(def_idx);
        let enum_alias = self.import.add(&enum_path);
        self.render_enum(def_mod_idx, &def_name, &enum_alias, &var_li, &inner_subst)?
      }
      DefBody::Alias(_) => unreachable!(),
    };

    let val_param = if contains_ident(&body, "__val") {
      "__val"
    } else {
      "_"
    };
    self.helper_li.push(format!(
      "fn {fn_name}(buf: &mut {arg_buf}, {val_param}: &{concrete_rust_ty}) {{\n{body}}}\n"
    ));
    Ok(fn_name)
  }

  /// Renders the body of one struct formatter helper.
  fn render_struct(
    &mut self,
    def_idx: usize,
    field_li: &[FieldDef],
    subst: &HashMap<String, SubstTy>,
  ) -> GenResult<String> {
    let def_mod_idx = self.db.scan.def_li[def_idx].mod_idx;
    let def_name = self.db.scan.def_li[def_idx].name.clone();
    let has_generics = !self.db.scan.def_li[def_idx].generic_li.is_empty();
    let has_debug = self.db.scan.def_li[def_idx]
      .derive_li
      .iter()
      .any(|d| d == "Debug");
    let vis_li = field_li
      .iter()
      .enumerate()
      .filter(|(_, f)| !f.skip)
      .collect::<Vec<_>>();
    if vis_li.is_empty() {
      return Ok(format!("  buf.raw({def_name:?});\n"));
    }
    let all_pub = vis_li.iter().all(|(_, f)| f.is_pub);
    if !all_pub {
      let has_sensitive = field_li.iter().any(|f| {
        f.name
          .as_deref()
          .is_some_and(|name| is_sensitive_name(unraw(name)))
      });
      return if !has_sensitive && !has_generics && has_debug {
        Ok("  buf.debug_val(__val);\n".to_owned())
      } else {
        Ok(format!("  buf.raw({def_name:?});\n"))
      };
    }
    let mut stmt_li = Vec::with_capacity(vis_li.len());
    let is_named = vis_li[0].1.name.is_some();
    if is_named {
      for (_, f) in vis_li {
        let name = f.name.as_deref().expect("named struct field");
        let bare = unraw(name);
        if is_sensitive_name(bare) {
          stmt_li.push(format!("    __f.redacted({bare:?});\n"));
        } else {
          let expr = self.fmt_type(def_mod_idx, &f.ty, &format!("&__val.{name}"), subst, "__b")?;
          stmt_li.push(format!("    __f.field({bare:?}, |__b| {expr});\n"));
        }
      }
      Ok(format!(
        "  buf.struct_val({def_name:?}, |__f| {{\n{}  }});\n",
        stmt_li.concat()
      ))
    } else {
      for (idx, f) in vis_li {
        let expr = self.fmt_type(def_mod_idx, &f.ty, &format!("&__val.{idx}"), subst, "__b")?;
        stmt_li.push(format!("    __f.item(|__b| {expr});\n"));
      }
      Ok(format!(
        "  buf.tuple_val({def_name:?}, |__f| {{\n{}  }});\n",
        stmt_li.concat()
      ))
    }
  }

  /// Renders the body of one enum formatter helper.
  fn render_enum(
    &mut self,
    def_mod_idx: usize,
    def_name: &str,
    enum_alias: &str,
    var_li: &[VariantDef],
    subst: &HashMap<String, SubstTy>,
  ) -> GenResult<String> {
    if var_li.is_empty() {
      return Ok("  match *__val {}\n".to_owned());
    }
    let mut out = String::from("  match __val {\n");
    for var in var_li {
      let label = format!("{def_name}::{}", var.name);
      if var.field_li.is_empty() {
        out.push_str(&format!(
          "    {enum_alias}::{} => buf.raw({label:?}),\n",
          var.name
        ));
        continue;
      }
      let is_named = var.field_li[0].name.is_some();
      let vis_li = var
        .field_li
        .iter()
        .enumerate()
        .filter(|(_, f)| !f.skip)
        .collect::<Vec<_>>();
      if is_named {
        if vis_li.is_empty() {
          out.push_str(&format!(
            "    {enum_alias}::{} {{ .. }} => buf.raw({label:?}),\n",
            var.name
          ));
          continue;
        }
        let mut pat_li = Vec::new();
        let mut stmt_li = Vec::new();
        let mut has_ignored = var.field_li.iter().any(|f| f.skip);
        for (idx, f) in vis_li {
          let fname = f.name.as_deref().expect("named variant field");
          let bare = unraw(fname);
          if is_sensitive_name(bare) {
            has_ignored = true;
            stmt_li.push(format!("      __f.redacted({bare:?});\n"));
          } else {
            let bind = format!("__f{idx}");
            let expr = self.fmt_type(def_mod_idx, &f.ty, &bind, subst, "__b")?;
            if contains_ident(&expr, &bind) {
              if fname == bind {
                pat_li.push(bind);
              } else {
                pat_li.push(format!("{fname}: {bind}"));
              }
            } else {
              has_ignored = true;
            }
            stmt_li.push(format!("      __f.field({bare:?}, |__b| {expr});\n"));
          }
        }
        if has_ignored {
          pat_li.push("..".to_owned());
        }
        out.push_str(&format!(
          "    {enum_alias}::{} {{ {} }} => buf.struct_val({label:?}, |__f| {{\n{}    }}),\n",
          var.name,
          pat_li.join(", "),
          stmt_li.concat()
        ));
      } else {
        let mut pat_li = Vec::with_capacity(var.field_li.len());
        let mut stmt_li = Vec::new();
        for (idx, f) in var.field_li.iter().enumerate() {
          if f.skip {
            pat_li.push("_".to_owned());
          } else {
            let bind = format!("__f{idx}");
            let expr = self.fmt_type(def_mod_idx, &f.ty, &bind, subst, "__b")?;
            if contains_ident(&expr, &bind) {
              pat_li.push(bind);
            } else {
              pat_li.push("_".to_owned());
            }
            stmt_li.push(format!("      __f.item(|__b| {expr});\n"));
          }
        }
        if stmt_li.is_empty() {
          out.push_str(&format!(
            "    {enum_alias}::{}({}) => buf.raw({label:?}),\n",
            var.name,
            pat_li.join(", ")
          ));
        } else {
          out.push_str(&format!(
            "    {enum_alias}::{}({}) => buf.tuple_val({label:?}, |__f| {{\n{}    }}),\n",
            var.name,
            pat_li.join(", "),
            stmt_li.concat()
          ));
        }
      }
    }
    out.push_str("  }\n");
    Ok(out)
  }
}

/// Substitutes any generic parameters inside `ty` using `subst` and resolves aliases.
fn subst_syn_type(
  ty: &Type,
  mod_idx: usize,
  db: &mut SchemaDb,
  subst: &HashMap<String, SubstTy>,
) -> GenResult<Type> {
  if subst.is_empty() {
    return db.expand_alias(mod_idx, ty);
  }
  let replaced = replace_type_param(ty, subst);
  db.expand_alias(mod_idx, &replaced)
}

/// Recursively replaces bare generic type identifiers found in `subst`.
fn replace_type_param(ty: &Type, subst: &HashMap<String, SubstTy>) -> Type {
  match ty {
    Type::Path(path) => {
      if path.qself.is_none()
        && path.path.segments.len() == 1
        && let Some(sub) = subst.get(&path.path.segments[0].ident.to_string())
      {
        return sub.ty.clone();
      }
      let mut out = path.clone();
      for seg in &mut out.path.segments {
        if let PathArguments::AngleBracketed(args) = &mut seg.arguments {
          for arg in &mut args.args {
            if let GenericArgument::Type(inner) = arg {
              *inner = replace_type_param(inner, subst);
            }
          }
        }
      }
      Type::Path(out)
    }
    Type::Reference(r) => {
      let mut out = r.clone();
      out.elem = Box::new(replace_type_param(&r.elem, subst));
      Type::Reference(out)
    }
    Type::Slice(s) => {
      let mut out = s.clone();
      out.elem = Box::new(replace_type_param(&s.elem, subst));
      Type::Slice(out)
    }
    Type::Array(a) => {
      let mut out = a.clone();
      out.elem = Box::new(replace_type_param(&a.elem, subst));
      Type::Array(out)
    }
    Type::Tuple(t) => {
      let mut out = t.clone();
      for elem in &mut out.elems {
        *elem = replace_type_param(elem, subst);
      }
      Type::Tuple(out)
    }
    Type::Paren(p) => {
      let mut out = p.clone();
      out.elem = Box::new(replace_type_param(&p.elem, subst));
      Type::Paren(out)
    }
    Type::Group(g) => {
      let mut out = g.clone();
      out.elem = Box::new(replace_type_param(&g.elem, subst));
      Type::Group(out)
    }
    other => other.clone(),
  }
}

/// Returns type arguments from the last path segment.
fn path_type_arg_li(path: &syn::Path) -> Vec<&Type> {
  let Some(last) = path.segments.last() else {
    return Vec::new();
  };
  let PathArguments::AngleBracketed(args) = &last.arguments else {
    return Vec::new();
  };
  args
    .args
    .iter()
    .filter_map(|arg| match arg {
      GenericArgument::Type(ty) => Some(ty),
      _ => None,
    })
    .collect()
}

/// Whether `ty` is bare `u8`.
fn is_u8_ty(ty: &Type) -> bool {
  matches!(ty, Type::Path(path) if path.qself.is_none() && path.path.is_ident("u8"))
}

/// Whether a parameter or field name is sensitive and should be redacted in logs.
///
/// Mirrors `hix::is_sensitive_name` so `higen` stays free of
/// runtime dependencies.
fn is_sensitive_name(name: &str) -> bool {
  let bare = name
    .strip_prefix("r#")
    .or_else(|| name.strip_prefix("R#"))
    .unwrap_or(name);
  const FULL_LI: &[&str] = &[
    "api_key",
    "secret_key",
    "private_key",
    "access_key",
    "session_id",
    "auth_header",
  ];
  if FULL_LI.iter().any(|k| bare.eq_ignore_ascii_case(k)) {
    return true;
  }
  const SEG_LI: &[&str] = &[
    "pwd",
    "password",
    "passwd",
    "passphrase",
    "secret",
    "token",
    "cookie",
    "credential",
    "authorization",
    "apikey",
    "sid",
  ];
  bare
    .split('_')
    .any(|seg| SEG_LI.iter().any(|k| seg.eq_ignore_ascii_case(k)))
}

/// Whether `code` references the standalone identifier `ident`.
fn contains_ident(code: &str, ident: &str) -> bool {
  let byte_li = code.as_bytes();
  let mut offset = 0usize;
  while let Some(pos) = code[offset..].find(ident) {
    let start = offset + pos;
    let end = start + ident.len();
    let left_ok =
      start == 0 || !(byte_li[start - 1].is_ascii_alphanumeric() || byte_li[start - 1] == b'_');
    let right_ok =
      end == byte_li.len() || !(byte_li[end].is_ascii_alphanumeric() || byte_li[end] == b'_');
    if left_ok && right_ok {
      return true;
    }
    offset = end;
  }
  false
}
