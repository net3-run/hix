//! Rust-side codec import helpers and shared JavaScript module emitters.

use ihash::{HashMap, HashMapExt, HashSet, HashSetExt};

use super::{
  Dir,
  node::{Node, Render, node_render, ref_bind_build},
};
use crate::{
  schema::{ApiIr, Inst},
  util::{HEADER, js_doc_inline, js_str, rel_import, upper_snake},
};

/// Builds one import line.
pub(super) fn import_line(name_set: &HashSet<String>, path: &str) -> String {
  let mut name_li = name_set.iter().cloned().collect::<Vec<_>>();
  name_li.sort();
  format!("import {{ {} }} from {}", name_li.join(", "), js_str(path))
}

/// Returns `/*#__PURE__*/ ` when evaluating `node` invokes a factory combinator.
pub(super) const fn pure_prefix(node: &Node) -> &'static str {
  if matches!(node, Node::Prim(_) | Node::Ref { .. }) {
    ""
  } else {
    "/*#__PURE__*/ "
  }
}

/// Emits one shared helper module (`<shared_dir>/_e.js` or `<shared_dir>/_d.js`).
pub(super) fn shared_emit(dir: Dir, shared_li: &[(String, Node)], pkg: &str) -> String {
  let mut codec_set = HashSet::new();
  let mut shared_set = HashSet::new();
  let mut decl_li = Vec::with_capacity(shared_li.len());
  let mut emitted_map = HashMap::new();
  let empty_map = HashMap::new();
  for (name, node) in shared_li {
    let code = {
      let mut state = Render {
        codec_set: &mut codec_set,
        codec_alias_map: &empty_map,
        shared_set: &mut shared_set,
        ref_map: &empty_map,
        shared_map: &emitted_map,
        shared_alias_map: &empty_map,
      };
      node_render(node, &mut state, true, "  ")
    };
    emitted_map.insert(node.key().to_owned(), name.clone());
    decl_li.push(format!("  {name} = /*#__PURE__*/ {code}"));
  }
  format!(
    "{HEADER}\n\n{}\n\nexport const\n{}\n",
    import_line(&codec_set, &format!("{pkg}/{}", dir.mode_file())),
    decl_li.join(",\n")
  )
}

/// State shared by shared codec emission.
pub(super) struct EmitCtx<'a> {
  /// Whole API model.
  pub ir: &'a ApiIr,
  /// Rendered nodes.
  pub node_li: &'a [Node],
  /// Canonical structural alias mapping.
  pub alias_of: &'a [Option<usize>],
  /// Shared folder name under the JS output root.
  pub shared_dir: &'a str,
  /// Shared helper names.
  pub shared_map: &'a HashMap<String, String>,
  /// Import identifiers reserved globally across shared modules.
  pub used_set: &'a HashSet<String>,
  /// `icode` package path.
  pub pkg: &'a str,
}

/// Emits one shared canonical codec file under `<shared_dir>/`.
pub(super) fn type_emit(dir: Dir, inst_idx: usize, ctx: &EmitCtx<'_>) -> (Vec<String>, String) {
  let kind = dir.suffix();
  let db = &ctx.ir.db;
  let inst = &db.inst_li[inst_idx];
  let node = &ctx.node_li[inst_idx];
  let mut cur_dir_li = Vec::with_capacity(inst.path_li.len() + 1);
  cur_dir_li.push(ctx.shared_dir.to_owned());
  cur_dir_li.extend(inst.path_li.iter().cloned());
  let mut file_seg_li = cur_dir_li.clone();
  file_seg_li.push(format!("{}{kind}", inst.name));

  let mut codec_set = HashSet::new();
  let mut shared_set = HashSet::new();
  let empty_alias = HashMap::new();
  let (ref_map, ref_entry_li) = ref_bind_build(db, ctx.alias_of, node, ctx.used_set);
  let body = {
    let mut state = Render {
      codec_set: &mut codec_set,
      codec_alias_map: &empty_alias,
      shared_set: &mut shared_set,
      ref_map: &ref_map,
      shared_map: ctx.shared_map,
      shared_alias_map: &empty_alias,
    };
    node_render(node, &mut state, true, "")
  };
  let mut imp_li = Vec::new();
  if !codec_set.is_empty() {
    imp_li.push(import_line(
      &codec_set,
      &format!("{}/{}", ctx.pkg, dir.mode_file()),
    ));
  }
  if !shared_set.is_empty() {
    let target = vec![ctx.shared_dir.to_owned(), dir.helper_stem().to_owned()];
    let rel = format!("{}.js", rel_import(&cur_dir_li, &target));
    imp_li.push(import_line(&shared_set, &rel));
  }
  for (id, ref_canon_idx) in ref_entry_li {
    let target = &db.inst_li[ref_canon_idx];
    let mut target_li = Vec::with_capacity(target.path_li.len() + 2);
    target_li.push(ctx.shared_dir.to_owned());
    target_li.extend(target.path_li.iter().cloned());
    target_li.push(format!("{}{kind}", target.name));
    let rel = format!("{}.js", rel_import(&cur_dir_li, &target_li));
    imp_li.push(format!("import {id} from {}", js_str(&rel)));
  }
  let pure = pure_prefix(node);
  let imp_block = if imp_li.is_empty() {
    String::new()
  } else {
    format!("{}\n\n", imp_li.join("\n"))
  };
  let text = format!("{HEADER}\n\n{imp_block}export default {pure}{body}\n");
  (file_seg_li, text)
}

/// Builds deduplicated flat constant entries `(doc, CONST_NAME, idx)` of one type.
pub(super) fn const_entry_li(
  inst: &Inst,
  node: &Node,
  used: &mut HashSet<String>,
) -> Vec<(String, String, usize)> {
  if inst.synthetic {
    return Vec::new();
  }
  let mut out = Vec::new();
  match node {
    Node::Struct { field_li, .. } => {
      for (idx, field) in field_li.iter().enumerate() {
        let Some(name) = &field.name else {
          continue;
        };
        let const_name = pick_const_name(&inst.name, name, idx, used);
        out.push((js_doc_inline(&field.doc), const_name, idx));
      }
    }
    Node::Enum { var_li, .. } => {
      for (idx, var) in var_li.iter().enumerate() {
        let Some(name) = &var.name else {
          continue;
        };
        let const_name = pick_const_name(&inst.name, name, idx, used);
        out.push((js_doc_inline(&var.doc), const_name, idx));
      }
    }
    _ => {}
  }
  out
}

/// Picks a unique flat `UPPER_SNAKE_CASE` constant name.
fn pick_const_name(
  type_name: &str,
  member_name: &str,
  idx: usize,
  used: &mut HashSet<String>,
) -> String {
  let base = upper_snake(type_name, member_name);
  let mut cand = base.clone();
  if !used.insert(cand.clone()) {
    cand = format!("{base}_{idx}");
    let mut seq = 2usize;
    while !used.insert(cand.clone()) {
      cand = format!("{base}_{idx}_{seq}");
      seq += 1;
    }
  }
  cand
}

/// Emits flat numeric index constants for one shared type (`<shared_dir>/<mod>/<Type>.js`).
pub(super) fn const_emit(
  inst_idx: usize,
  ir: &ApiIr,
  node_li: &[Node],
  shared_dir: &str,
) -> Option<(Vec<String>, String)> {
  let inst = &ir.db.inst_li[inst_idx];
  let mut used = HashSet::new();
  let entry_li = const_entry_li(inst, &node_li[inst_idx], &mut used);
  if entry_li.is_empty() {
    return None;
  }
  let mut file_seg_li = Vec::with_capacity(inst.path_li.len() + 2);
  file_seg_li.push(shared_dir.to_owned());
  file_seg_li.extend(inst.path_li.iter().cloned());
  file_seg_li.push(format!("{}.js", inst.name));
  let line_li = entry_li
    .iter()
    .map(|(doc, name, idx)| format!("  {doc}{name} = {idx}"))
    .collect::<Vec<_>>();
  Some((
    file_seg_li,
    format!("{HEADER}\n\nexport const\n{}\n", line_li.join(",\n")),
  ))
}

/// Relative import path of one shared canonical codec under `<shared_dir>/` from `from_dir_li`.
pub(super) fn shared_codec_rel(
  from_dir_li: &[String],
  shared_dir: &str,
  ir: &ApiIr,
  canon_idx: usize,
  dir: Dir,
) -> String {
  let inst = &ir.db.inst_li[canon_idx];
  let mut target = Vec::with_capacity(inst.path_li.len() + 2);
  target.push(shared_dir.to_owned());
  target.extend(inst.path_li.iter().cloned());
  target.push(format!("{}{}", inst.name, dir.suffix()));
  format!("{}.js", rel_import(from_dir_li, &target))
}

/// Relative import path of `<shared_dir>/_e.js` or `<shared_dir>/_d.js` from `from_dir_li`.
pub(super) fn shared_helper_rel(from_dir_li: &[String], shared_dir: &str, dir: Dir) -> String {
  let target = [shared_dir.to_owned(), dir.helper_stem().to_owned()];
  format!("{}.js", rel_import(from_dir_li, &target))
}
