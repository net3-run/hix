//! TypeScript declaration and type rendering.

use ihash::{HashMap, HashMapExt, HashSet, HashSetExt};

use super::{codec::const_entry_li, node::Node};
use crate::{
  scan::{BOOL, BYTES, I128, STR, U64N, UNIT},
  schema::{ApiIr, FieldIr, Schema, VarIr},
  util::{HEADER, file_seg, js_doc, js_doc_inline, js_ident, js_str, rel_import, ts_ident},
};

/// Global TypeScript / DOM type names that imported aliases must not shadow.
pub(super) const TS_GLOBAL_LI: &[&str] = &[
  "Uint8Array",
  "Array",
  "Promise",
  "AsyncIterable",
  "AsyncGenerator",
  "AbortSignal",
  "ReadonlyArray",
];

/// Type rendering context shared by declaration emitters.
pub(super) struct TsCtx<'a> {
  /// Whole API model.
  pub ir: &'a ApiIr,
  /// Local TypeScript identifier chosen for each referenced instance index.
  pub ref_name_map: &'a HashMap<usize, String>,
}

impl TsCtx<'_> {
  /// Renders one schema as a TypeScript type and collects referenced instances.
  pub fn ty(&self, schema: &Schema, dep_set: &mut HashSet<usize>) -> String {
    match schema {
      Schema::Prim(id) => match *id {
        UNIT => "void".to_owned(),
        BOOL => "boolean".to_owned(),
        STR => "string".to_owned(),
        BYTES => "Uint8Array".to_owned(),
        U64N..=I128 => "bigint".to_owned(),
        _ => "number".to_owned(),
      },
      Schema::Ref(key) => {
        let inst_idx = self
          .ir
          .db
          .inst_of_key(key)
          .expect("every schema reference exists");
        if !self.ir.db.inst_li[inst_idx].synthetic {
          dep_set.insert(inst_idx);
        }
        self
          .ref_name_map
          .get(&inst_idx)
          .cloned()
          .unwrap_or_else(|| ts_ident(&self.ir.db.inst_li[inst_idx].name))
      }
      Schema::Vec(inner) => format!("Array<{}>", self.ty(inner, dep_set)),
      Schema::Opt(inner) => format!("{} | undefined", self.ty(inner, dep_set)),
      Schema::Res(ok, err) => format!(
        "[0, {}] | [1, {}]",
        self.ty(ok, dep_set),
        self.ty(err, dep_set)
      ),
      Schema::Map(k, v) => format!("Array<[{}, {}]>", self.ty(k, dep_set), self.ty(v, dep_set)),
      Schema::Tuple(item_li) => {
        format!("[{}]", self.join_ty(item_li.iter(), dep_set))
      }
      Schema::Arr(inner, len) => {
        let item = self.ty(inner, dep_set);
        if *len <= 12 {
          let mut out = String::from("[");
          for idx in 0..*len {
            if idx > 0 {
              out.push_str(", ");
            }
            out.push_str(&item);
          }
          out.push(']');
          out
        } else {
          format!("Array<{item}>")
        }
      }
      Schema::Def(inner, _) => self.ty(inner, dep_set),
      Schema::Struct(field_li) => {
        format!("[{}]", self.field_li(field_li, dep_set).join(", "))
      }
      Schema::Enum(var_li) => self.enum_ty(var_li, dep_set),
    }
  }

  /// Type of one optional argument, without the redundant `undefined` union.
  pub fn optional_inner(&self, schema: &Schema, dep_set: &mut HashSet<usize>) -> String {
    match schema {
      Schema::Def(inner, _) => self.optional_inner(inner, dep_set),
      Schema::Opt(inner) => self.ty(inner, dep_set),
      _ => self.ty(schema, dep_set),
    }
  }

  /// Field entries of one struct tuple, labeled only when any field is named.
  fn field_li(&self, field_li: &[FieldIr], dep_set: &mut HashSet<usize>) -> Vec<String> {
    let labeled = field_li.iter().any(|f| f.name.is_some());
    field_li
      .iter()
      .enumerate()
      .map(|(idx, field)| {
        let ty = self.ty(&field.schema, dep_set);
        let doc = js_doc_inline(&field.doc);
        match &field.name {
          Some(name) => format!("{doc}{}: {ty}", js_ident(name)),
          None if labeled => format!("{doc}arg_{idx}: {ty}"),
          None => format!("{doc}{ty}"),
        }
      })
      .collect()
  }

  /// Union of every enum variant.
  fn enum_ty(&self, var_li: &[VarIr], dep_set: &mut HashSet<usize>) -> String {
    if var_li.is_empty() {
      return "never".to_owned();
    }
    if var_li.iter().all(|v| v.field_li.is_empty()) {
      let mut out = String::new();
      for idx in 0..var_li.len() {
        if idx > 0 {
          out.push_str(" | ");
        }
        out.push_str(&idx.to_string());
      }
      return out;
    }
    let mut item_li = Vec::with_capacity(var_li.len());
    for (idx, var) in var_li.iter().enumerate() {
      let doc = js_doc_inline(&var.doc);
      if var.field_li.is_empty() {
        item_li.push(format!("{doc}[{idx}]"));
        continue;
      }
      let labeled = var.field_li.iter().any(|f| f.name.is_some());
      let tag = if labeled {
        format!("tag: {idx}")
      } else {
        idx.to_string()
      };
      let field_text = self.field_li(&var.field_li, dep_set).join(", ");
      item_li.push(format!("{doc}[{tag}, {field_text}]"));
    }
    item_li.join(" | ")
  }

  /// Joins several schema types.
  fn join_ty<'a>(
    &self,
    item_li: impl Iterator<Item = &'a Schema>,
    dep_set: &mut HashSet<usize>,
  ) -> String {
    let mut out = String::new();
    for (idx, item) in item_li.enumerate() {
      if idx > 0 {
        out.push_str(", ");
      }
      out.push_str(&self.ty(item, dep_set));
    }
    out
  }
}

/// Picks non-colliding local TS identifiers for a set of referenced instances.
pub(super) fn ref_name_pick(
  ir: &ApiIr,
  dep_idx_li: &[usize],
  used: &mut HashSet<String>,
) -> HashMap<usize, String> {
  let mut out = HashMap::new();
  for &idx in dep_idx_li {
    let inst = &ir.db.inst_li[idx];
    let simple = ts_ident(&inst.name);
    let mut local = simple.clone();
    if used.contains(&local) {
      let prefix = inst
        .path_li
        .iter()
        .map(|s| file_seg(s))
        .collect::<Vec<_>>()
        .join("_");
      let base = if prefix.is_empty() {
        format!("_type_{simple}")
      } else {
        js_ident(&format!("{prefix}_{simple}"))
      };
      local = base.clone();
      let mut seq = 2usize;
      while used.contains(&local) {
        local = format!("{base}_{seq}");
        seq += 1;
      }
    }
    used.insert(local.clone());
    out.insert(idx, local);
  }
  out
}

/// Relative `.js` import specifier for one shared type declaration module under `<shared_dir>/`.
pub(super) fn shared_type_import_path(
  ir: &ApiIr,
  from_dir_li: &[String],
  shared_dir: &str,
  inst_idx: usize,
) -> String {
  let target = &ir.db.inst_li[inst_idx];
  let mut target_li = Vec::with_capacity(target.path_li.len() + 2);
  target_li.push(shared_dir.to_owned());
  target_li.extend(target.path_li.iter().cloned());
  target_li.push(target.name.clone());
  format!("{}.js", rel_import(from_dir_li, &target_li))
}

/// Renders one shared type declaration file `<shared_dir>/<mod>/<Type>.d.ts`.
pub(super) fn type_dts_one(
  inst_idx: usize,
  ir: &ApiIr,
  node_li: &[Node],
  shared_dir: &str,
) -> (Vec<String>, String) {
  let inst = &ir.db.inst_li[inst_idx];
  let schema = inst
    .node
    .as_ref()
    .expect("every non-synthetic instance has a built schema");
  let own_name = ts_ident(&inst.name);
  let empty_map = HashMap::new();
  let probe = TsCtx {
    ir,
    ref_name_map: &empty_map,
  };
  let mut dep_set = HashSet::new();
  let _ = probe.ty(schema, &mut dep_set);
  dep_set.remove(&inst_idx);

  let mut dep_li = dep_set.into_iter().collect::<Vec<_>>();
  dep_li.sort_by(|&a, &b| {
    let ia = &ir.db.inst_li[a];
    let ib = &ir.db.inst_li[b];
    ia.path_li
      .cmp(&ib.path_li)
      .then_with(|| ia.name.cmp(&ib.name))
  });

  let mut used: HashSet<String> = TS_GLOBAL_LI.iter().map(|s| (*s).to_owned()).collect();
  used.insert(own_name.clone());
  let ref_name_map = ref_name_pick(ir, &dep_li, &mut used);
  let ctx = TsCtx {
    ir,
    ref_name_map: &ref_name_map,
  };
  let mut dummy = HashSet::new();
  let ty_text = ctx.ty(schema, &mut dummy);

  let mut from_dir_li = Vec::with_capacity(inst.path_li.len() + 1);
  from_dir_li.push(shared_dir.to_owned());
  from_dir_li.extend(inst.path_li.iter().cloned());

  let mut out = format!("{HEADER}\n\n");
  for idx in &dep_li {
    let orig = ts_ident(&ir.db.inst_li[*idx].name);
    let local = &ref_name_map[idx];
    let spec = if &orig == local {
      orig
    } else {
      format!("{orig} as {local}")
    };
    let rel = shared_type_import_path(ir, &from_dir_li, shared_dir, *idx);
    out.push_str(&format!("import type {{ {spec} }} from {}\n", js_str(&rel)));
  }
  if !dep_li.is_empty() {
    out.push('\n');
  }
  out.push_str(&js_doc(&inst.doc, ""));
  out.push_str(&format!("export type {own_name} = {ty_text}\n"));
  let mut const_used = HashSet::new();
  for (doc, const_name, val_idx) in const_entry_li(inst, &node_li[inst_idx], &mut const_used) {
    if !doc.is_empty() {
      out.push_str(doc.trim_end());
      out.push('\n');
    }
    out.push_str(&format!("export declare const {const_name}: {val_idx}\n"));
  }
  let mut seg_li = from_dir_li;
  seg_li.push(format!("{}.d.ts", inst.name));
  (seg_li, out)
}

/// Renders one single-route type alias and its constants inline inside `<Comp>/api.d.ts`.
pub(super) fn inline_type_dts(
  inst_idx: usize,
  ir: &ApiIr,
  ctx: &TsCtx<'_>,
  const_li: &[(String, String, usize)],
) -> String {
  let inst = &ir.db.inst_li[inst_idx];
  let schema = inst
    .node
    .as_ref()
    .expect("every non-synthetic instance has a built schema");
  let export_name = &ctx.ref_name_map[&inst_idx];
  let mut dummy = HashSet::new();
  let ty_text = ctx.ty(schema, &mut dummy);
  let mut out = js_doc(&inst.doc, "");
  out.push_str(&format!("export type {export_name} = {ty_text}\n"));
  for (doc, const_name, val_idx) in const_li {
    if !doc.is_empty() {
      out.push_str(doc.trim_end());
      out.push('\n');
    }
    out.push_str(&format!("export declare const {const_name}: {val_idx}\n"));
  }
  out
}
