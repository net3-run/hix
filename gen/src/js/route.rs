//! Route call modules (`<Comp>/api.js`) and their declarations (`<Comp>/api.d.ts`).

use std::cmp::Ordering;

use ihash::{HashMap, HashMapExt, HashSet, HashSetExt};

use super::{
  Dir, JsLayout,
  codec::{const_entry_li, pure_prefix, shared_codec_rel, shared_helper_rel},
  node::{Node, Render, node_render, ref_collect},
  ts::{TS_GLOBAL_LI, TsCtx, inline_type_dts, ref_name_pick, shared_type_import_path},
};
use crate::{
  err::{GenErr, GenResult},
  rustgen::func_id,
  scan::UNIT,
  schema::{ApiIr, ArgIr, ArgMode, FnApi, RouteApi, prim_name},
  util::{HEADER, camel, js_doc, js_ident, js_str, ts_ident, unraw},
};

/// Parameter role in one route function expression.
enum CodecExpr {
  /// No encoder or decoder (`0`).
  Zero,
  /// Imported primitive combinator passed by identifier or invoked directly.
  Prim(String),
  /// Local or imported identifier referencing a canonical or synthetic codec.
  Ident(String),
}

/// Registers one slot `(inst_opt, dir)` against `canon_of` and collects local/shared dependencies.
struct SynSlot<'a> {
  layout: &'a JsLayout<'a>,
  ref_set: &'a mut HashSet<(usize, Dir)>,
  enc_comb_set: &'a mut HashSet<String>,
  dec_comb_set: &'a mut HashSet<String>,
  syn_map: &'a mut HashMap<(Dir, String), usize>,
  syn_li: &'a mut Vec<(Dir, Node)>,
}

/// Planned codec source of one function slot.
enum SlotSpec {
  Zero,
  Prim(Dir, String),
  Ref(usize, Dir),
  Syn(usize),
}

impl SynSlot<'_> {
  fn register(&mut self, inst_opt: Option<usize>, dir: Dir) -> SlotSpec {
    let Some(inst) = inst_opt else {
      return SlotSpec::Zero;
    };
    let ir = self.layout.ir;
    let node = &self.layout.node_li[inst];
    if matches!(node, Node::Prim(UNIT)) {
      return SlotSpec::Zero;
    }
    if !ir.db.inst_li[inst].synthetic {
      let canon_idx = self.layout.canon_of(inst);
      self.ref_set.insert((canon_idx, dir));
      return SlotSpec::Ref(canon_idx, dir);
    }
    if let Node::Prim(id) = node {
      let raw = prim_name(*id).to_owned();
      match dir {
        Dir::Enc => {
          self.enc_comb_set.insert(raw.clone());
        }
        Dir::Dec => {
          self.dec_comb_set.insert(raw.clone());
        }
      }
      return SlotSpec::Prim(dir, raw);
    }
    let mut inner_ref_set = HashSet::new();
    let target_comb = match dir {
      Dir::Enc => &mut *self.enc_comb_set,
      Dir::Dec => &mut *self.dec_comb_set,
    };
    node_comb_collect(
      ir,
      node,
      target_comb,
      self.layout.shared_map(dir),
      &mut inner_ref_set,
    );
    for raw_idx in inner_ref_set {
      self.ref_set.insert((self.layout.canon_of(raw_idx), dir));
    }
    let key = (dir, node.key().to_owned());
    let idx = if let Some(&existing) = self.syn_map.get(&key) {
      existing
    } else {
      let next = self.syn_li.len();
      self.syn_map.insert(key, next);
      self.syn_li.push((dir, node.clone()));
      next
    };
    SlotSpec::Syn(idx)
  }
}

/// Collects combinators, shared helpers (ignoring them during traversal), and raw ref indices used by `node`.
fn node_comb_collect(
  ir: &ApiIr,
  node: &Node,
  comb_set: &mut HashSet<String>,
  shared_map: &HashMap<String, String>,
  raw_ref_out: &mut HashSet<usize>,
) {
  let mut raw_ref_set = HashSet::new();
  ref_collect(node, &mut raw_ref_set);
  let mut dummy_ref_map = HashMap::new();
  for key in raw_ref_set {
    let idx = ir
      .db
      .inst_of_key(&key)
      .expect("every schema reference exists");
    raw_ref_out.insert(idx);
    dummy_ref_map.insert(key, "_".to_owned());
  }
  let mut dummy_shared = HashSet::new();
  let empty = HashMap::new();
  let mut state = Render {
    codec_set: comb_set,
    codec_alias_map: &empty,
    shared_set: &mut dummy_shared,
    ref_map: &dummy_ref_map,
    shared_map,
    shared_alias_map: &empty,
  };
  let _ = node_render(node, &mut state, true, "");
}

/// Business parameter names of one generated JS function.
fn biz_param_li(f: &FnApi) -> Vec<String> {
  let mut out = Vec::new();
  for arg in &f.arg_li {
    let ArgIr::Biz { name, .. } = arg else {
      continue;
    };
    let mut name = js_ident(name.as_str());
    if name == "opt_li" {
      name.push_str("_arg");
    }
    while out.contains(&name) {
      name.push('_');
    }
    out.push(name);
  }
  out
}

/// Exported camelCase JS function names of one route, rejecting duplicates.
fn fn_export_name_li(route: &RouteApi) -> GenResult<Vec<String>> {
  let mut out = Vec::with_capacity(route.fn_li.len());
  let mut seen: HashMap<String, &str> = HashMap::new();
  for f in &route.fn_li {
    let js_name = camel(&f.name);
    if let Some(prev) = seen.insert(js_name.clone(), &f.name) {
      return Err(GenErr::at(
        format!(
          "functions `{prev}` and `{}` map to the same JS export name `{js_name}`",
          f.name
        ),
        &f.file,
        f.line,
      ));
    }
    out.push(js_name);
  }
  Ok(out)
}

/// Splits referenced canonical `(canon_idx, dir)` codecs into imported shared codecs and
/// topologically ordered inlined local codecs (dependencies before dependents).
type CodecKey = (usize, Dir);
type CodecDepMap = HashMap<CodecKey, Vec<CodecKey>>;

fn split_codec(
  layout: &JsLayout<'_>,
  seed_ref_set: &HashSet<CodecKey>,
) -> (Vec<CodecKey>, Vec<CodecKey>) {
  let ir = layout.ir;
  let mut visited = HashSet::new();
  let mut shared_set = HashSet::new();
  let mut local_dep_map: CodecDepMap = HashMap::new();

  let mut stack = seed_ref_set.iter().copied().collect::<Vec<_>>();
  while let Some((canon_idx, dir)) = stack.pop() {
    if !visited.insert((canon_idx, dir)) {
      continue;
    }
    if layout.is_shared_codec(canon_idx, dir) {
      shared_set.insert((canon_idx, dir));
      continue;
    }
    let mut raw_ref_set = HashSet::new();
    ref_collect(&layout.node_li[canon_idx], &mut raw_ref_set);
    let mut dep_li = Vec::new();
    let mut seen_dep = HashSet::new();
    for key in raw_ref_set {
      let raw_idx = ir
        .db
        .inst_of_key(&key)
        .expect("every schema reference exists");
      let child_canon = layout.canon_of(raw_idx);
      if seen_dep.insert(child_canon) {
        dep_li.push((child_canon, dir));
        stack.push((child_canon, dir));
      }
    }
    dep_li.sort_by(|&(ca, da), &(cb, db)| cmp_canon(ir, ca, da, cb, db));
    local_dep_map.insert((canon_idx, dir), dep_li);
  }

  let mut shared_li = shared_set.into_iter().collect::<Vec<_>>();
  shared_li.sort_by(|&(ca, da), &(cb, db)| cmp_canon(ir, ca, da, cb, db));

  let mut local_root_li = local_dep_map.keys().copied().collect::<Vec<_>>();
  local_root_li.sort_by(|&(ca, da), &(cb, db)| cmp_canon(ir, ca, da, cb, db));

  let mut emitted = HashSet::new();
  let mut local_ordered = Vec::with_capacity(local_dep_map.len());
  for item in local_root_li {
    topo_push(item, &local_dep_map, &mut emitted, &mut local_ordered);
  }
  (shared_li, local_ordered)
}

/// Depth-first topological post-order push.
fn topo_push(
  item: CodecKey,
  dep_map: &CodecDepMap,
  emitted: &mut HashSet<CodecKey>,
  out: &mut Vec<CodecKey>,
) {
  if emitted.contains(&item) {
    return;
  }
  if let Some(dep_li) = dep_map.get(&item) {
    for &dep in dep_li {
      if dep_map.contains_key(&dep) {
        topo_push(dep, dep_map, emitted, out);
      }
    }
  }
  emitted.insert(item);
  out.push(item);
}

/// Deterministic sort order for `(canon_idx, dir)` pairs.
fn cmp_canon(ir: &ApiIr, ca: usize, da: Dir, cb: usize, db: Dir) -> Ordering {
  let ia = &ir.db.inst_li[ca];
  let ib = &ir.db.inst_li[cb];
  ia.path_li
    .cmp(&ib.path_li)
    .then_with(|| ia.name.cmp(&ib.name))
    .then_with(|| da.cmp(&db))
}

/// Emits `<Comp>/api.js` (or `api.js` for root) for one route.
pub(super) fn route_js(
  route: &RouteApi,
  from_dir_li: &[String],
  local_type_li: &[usize],
  layout: &JsLayout<'_>,
  func_map: &HashMap<String, u32>,
  cfg: &crate::Config,
) -> GenResult<String> {
  let ir = layout.ir;
  let fn_export_li = fn_export_name_li(route)?;
  let mut used_local: HashSet<String> = fn_export_li.iter().cloned().collect();

  // Reserve and build deduplicated inline type constants before adding function
  // parameters so constant exports match `api.d.ts` verbatim.
  let mut const_export_li = Vec::new();
  for &inst_idx in local_type_li {
    let inst = &ir.db.inst_li[inst_idx];
    let node = &layout.node_li[inst_idx];
    for (doc, name, val_idx) in const_entry_li(inst, node, &mut used_local) {
      const_export_li.push((doc, name, val_idx));
    }
  }

  used_local.insert("opt_li".to_owned());
  for f in &route.fn_li {
    for param in biz_param_li(f) {
      used_local.insert(param);
    }
  }

  let mut use_req = false;
  let mut use_req_cap = false;
  let mut use_stream = false;
  let mut use_stream_cap = false;
  let mut seed_ref_set = HashSet::new();
  let mut enc_comb_set = HashSet::new();
  let mut dec_comb_set = HashSet::new();
  let mut syn_map = HashMap::new();
  let mut syn_li = Vec::new();
  let mut fn_slot_li = Vec::with_capacity(route.fn_li.len());

  {
    let mut planner = SynSlot {
      layout,
      ref_set: &mut seed_ref_set,
      enc_comb_set: &mut enc_comb_set,
      dec_comb_set: &mut dec_comb_set,
      syn_map: &mut syn_map,
      syn_li: &mut syn_li,
    };
    for f in &route.fn_li {
      let arg_slot = match f.arg_mode {
        ArgMode::Empty => SlotSpec::Zero,
        ArgMode::Direct => {
          let inst = f
            .arg_inst
            .ok_or_else(|| codec_missing(route, f, "argument"))?;
          planner.register(Some(inst), Dir::Enc)
        }
        ArgMode::Struct => {
          let inst = f
            .wrap_inst
            .ok_or_else(|| codec_missing(route, f, "struct"))?;
          planner.register(Some(inst), Dir::Enc)
        }
      };
      let ret_slot = match (f.item.is_some(), f.needs_captcha) {
        (true, true) => {
          use_stream_cap = true;
          planner.register(f.item_inst, Dir::Dec)
        }
        (true, false) => {
          use_stream = true;
          planner.register(f.item_inst, Dir::Dec)
        }
        (false, true) => {
          use_req_cap = true;
          planner.register(f.ok_inst, Dir::Dec)
        }
        (false, false) => {
          use_req = true;
          planner.register(f.ok_inst, Dir::Dec)
        }
      };
      let err_slot = planner.register(f.err_inst, Dir::Dec);
      fn_slot_li.push((arg_slot, ret_slot, err_slot));
    }
  }

  let (shared_codec_li, local_codec_li) = split_codec(layout, &seed_ref_set);

  let r_local = if use_req || use_req_cap || use_stream || use_stream_cap {
    Some(local_pick("R", &mut used_local))
  } else {
    None
  };
  let req_local = use_req.then(|| local_pick("req", &mut used_local));
  let req_cap_local = use_req_cap.then(|| local_pick("reqCap", &mut used_local));
  let stream_local = use_stream.then(|| local_pick("stream", &mut used_local));
  let stream_cap_local = use_stream_cap.then(|| local_pick("streamCap", &mut used_local));

  let mut codec_local_map = HashMap::new();
  let mut codec_imp_li = Vec::with_capacity(shared_codec_li.len());
  for &(canon_idx, dir) in &shared_codec_li {
    let inst = &ir.db.inst_li[canon_idx];
    let local = local_pick(&format!("{}{}", inst.name, dir.suffix()), &mut used_local);
    let path = shared_codec_rel(from_dir_li, layout.shared_dir, ir, canon_idx, dir);
    codec_imp_li.push(format!("import {local} from {}", js_str(&path)));
    codec_local_map.insert((canon_idx, dir), local);
  }
  for &(canon_idx, dir) in &local_codec_li {
    let inst = &ir.db.inst_li[canon_idx];
    let local = local_pick(&format!("{}{}", inst.name, dir.suffix()), &mut used_local);
    codec_local_map.insert((canon_idx, dir), local);
  }

  // Map every non-synthetic instance key to its canonical local identifier per direction.
  let mut ref_str_map_e = HashMap::new();
  let mut ref_str_map_d = HashMap::new();
  for (raw_idx, inst) in ir.db.inst_li.iter().enumerate() {
    if inst.synthetic {
      continue;
    }
    let canon_idx = layout.canon_of(raw_idx);
    if let Some(local) = codec_local_map.get(&(canon_idx, Dir::Enc)) {
      ref_str_map_e.insert(inst.key.clone(), local.clone());
    }
    if let Some(local) = codec_local_map.get(&(canon_idx, Dir::Dec)) {
      ref_str_map_d.insert(inst.key.clone(), local.clone());
    }
  }

  // Probe local inlined codecs + syn_li for primitive combinators and shared `_e`/`_d` helpers.
  let mut probe_shared_e = HashSet::new();
  let mut probe_shared_d = HashSet::new();
  let empty_map = HashMap::new();
  for &(canon_idx, dir) in &local_codec_li {
    let node = &layout.node_li[canon_idx];
    let (comb_set, shared_set, ref_map) = match dir {
      Dir::Enc => (&mut enc_comb_set, &mut probe_shared_e, &ref_str_map_e),
      Dir::Dec => (&mut dec_comb_set, &mut probe_shared_d, &ref_str_map_d),
    };
    let mut state = Render {
      codec_set: comb_set,
      codec_alias_map: &empty_map,
      shared_set,
      ref_map,
      shared_map: layout.shared_map(dir),
      shared_alias_map: &empty_map,
    };
    node_render_probe(node, &mut state);
  }
  for (dir, node) in &syn_li {
    let (comb_set, shared_set, ref_map) = match dir {
      Dir::Enc => (&mut enc_comb_set, &mut probe_shared_e, &ref_str_map_e),
      Dir::Dec => (&mut dec_comb_set, &mut probe_shared_d, &ref_str_map_d),
    };
    let mut state = Render {
      codec_set: comb_set,
      codec_alias_map: &empty_map,
      shared_set,
      ref_map,
      shared_map: layout.shared_map(*dir),
      shared_alias_map: &empty_map,
    };
    let _ = node_render(node, &mut state, true, "");
  }

  let dec_alias_map = comb_alias_pick(&dec_comb_set, "", &mut used_local);
  let enc_alias_map = comb_alias_pick(&enc_comb_set, Dir::Enc.suffix(), &mut used_local);
  let dec_shared_alias_map = comb_alias_pick(&probe_shared_d, Dir::Dec.suffix(), &mut used_local);
  let enc_shared_alias_map = comb_alias_pick(&probe_shared_e, Dir::Enc.suffix(), &mut used_local);

  let mut syn_name_li = Vec::with_capacity(syn_li.len());
  for idx in 0..syn_li.len() {
    syn_name_li.push(local_pick(&format!("_{idx}"), &mut used_local));
  }

  let mut const_decl_li = Vec::new();
  if let Some(r_name) = &r_local {
    let route_val = if route.name == "root" {
      ""
    } else {
      unraw(&route.name)
    };
    const_decl_li.push(format!("  {r_name} = {}", js_str(route_val)));
  }

  for &(canon_idx, dir) in &local_codec_li {
    let node = &layout.node_li[canon_idx];
    let local = &codec_local_map[&(canon_idx, dir)];
    let (codec_alias_map, ref_map, shared_alias_map) = match dir {
      Dir::Enc => (&enc_alias_map, &ref_str_map_e, &enc_shared_alias_map),
      Dir::Dec => (&dec_alias_map, &ref_str_map_d, &dec_shared_alias_map),
    };
    let mut dummy_comb = HashSet::new();
    let mut dummy_shared = HashSet::new();
    let mut state = Render {
      codec_set: &mut dummy_comb,
      codec_alias_map,
      shared_set: &mut dummy_shared,
      ref_map,
      shared_map: layout.shared_map(dir),
      shared_alias_map,
    };
    let body = node_render(node, &mut state, true, "  ");
    let pure = pure_prefix(node);
    const_decl_li.push(format!("  {local} = {pure}{body}"));
  }

  for (idx, (dir, node)) in syn_li.iter().enumerate() {
    let (codec_alias_map, ref_map, shared_alias_map) = match dir {
      Dir::Enc => (&enc_alias_map, &ref_str_map_e, &enc_shared_alias_map),
      Dir::Dec => (&dec_alias_map, &ref_str_map_d, &dec_shared_alias_map),
    };
    let mut dummy_comb = HashSet::new();
    let mut dummy_shared = HashSet::new();
    let mut state = Render {
      codec_set: &mut dummy_comb,
      codec_alias_map,
      shared_set: &mut dummy_shared,
      ref_map,
      shared_map: layout.shared_map(*dir),
      shared_alias_map,
    };
    let code = node_render(node, &mut state, true, "  ");
    const_decl_li.push(format!("  {} = /*#__PURE__*/ {code}", syn_name_li[idx]));
  }

  let mut out = format!("{HEADER}\n\n");
  if !route.doc.is_empty() {
    out.push_str(&js_doc(&route.doc, ""));
    out.push('\n');
  }

  let icode_pkg = cfg.icode_pkg.trim_end_matches('/');
  if let Some(line) = runtime_import_line(
    req_local.as_deref(),
    "reqCap",
    req_cap_local.as_deref(),
    &format!("{icode_pkg}/hix/req.js"),
  ) {
    out.push_str(&line);
    out.push('\n');
  }
  if let Some(line) = runtime_import_line(
    stream_local.as_deref(),
    "streamCap",
    stream_cap_local.as_deref(),
    &format!("{icode_pkg}/hix/stream.js"),
  ) {
    out.push_str(&line);
    out.push('\n');
  }
  if !dec_alias_map.is_empty() {
    out.push_str(&format!(
      "{}\n",
      comb_import_line(&dec_alias_map, &format!("{icode_pkg}/decode.js"))
    ));
  }
  if !enc_alias_map.is_empty() {
    out.push_str(&format!(
      "{}\n",
      comb_import_line(&enc_alias_map, &format!("{icode_pkg}/encode.js"))
    ));
  }
  if !dec_shared_alias_map.is_empty() {
    let rel = shared_helper_rel(from_dir_li, layout.shared_dir, Dir::Dec);
    out.push_str(&format!(
      "{}\n",
      comb_import_line(&dec_shared_alias_map, &rel)
    ));
  }
  if !enc_shared_alias_map.is_empty() {
    let rel = shared_helper_rel(from_dir_li, layout.shared_dir, Dir::Enc);
    out.push_str(&format!(
      "{}\n",
      comb_import_line(&enc_shared_alias_map, &rel)
    ));
  }
  for line in codec_imp_li {
    out.push_str(&line);
    out.push('\n');
  }

  if !const_decl_li.is_empty() {
    out.push_str("\nconst\n");
    out.push_str(&const_decl_li.join(",\n"));
    out.push('\n');
  }

  let mut export_li = Vec::with_capacity(const_export_li.len() + route.fn_li.len());
  for (doc, name, val_idx) in const_export_li {
    export_li.push(format!("  {doc}{name} = {val_idx}"));
  }
  let r_name = r_local.as_deref().unwrap_or("");
  for ((f, (arg_slot, ret_slot, err_slot)), fn_name) in
    route.fn_li.iter().zip(&fn_slot_li).zip(&fn_export_li)
  {
    let arg_codec = slot_expr(
      arg_slot,
      &enc_alias_map,
      &dec_alias_map,
      &codec_local_map,
      &syn_name_li,
    );
    let ret_codec = slot_expr(
      ret_slot,
      &enc_alias_map,
      &dec_alias_map,
      &codec_local_map,
      &syn_name_li,
    );
    let err_codec = slot_expr(
      err_slot,
      &enc_alias_map,
      &dec_alias_map,
      &codec_local_map,
      &syn_name_li,
    );
    let id = func_id(func_map, route, &f.variant)?;
    let caller = match (f.item.is_some(), f.needs_captcha) {
      (true, true) => stream_cap_local.as_deref().expect("streamCap local"),
      (true, false) => stream_local.as_deref().expect("stream local"),
      (false, true) => req_cap_local.as_deref().expect("reqCap local"),
      (false, false) => req_local.as_deref().expect("req local"),
    };
    let ret_expr = match ret_codec {
      CodecExpr::Zero => "0".to_owned(),
      CodecExpr::Prim(s) | CodecExpr::Ident(s) => s,
    };
    let err_expr = match err_codec {
      CodecExpr::Zero => "0".to_owned(),
      CodecExpr::Prim(s) | CodecExpr::Ident(s) => s,
    };
    let param_li = biz_param_li(f);
    let doc = js_doc(&f.doc, "  ");
    if f.arg_mode == ArgMode::Empty {
      export_li.push(format!(
        "{doc}  {fn_name} = /*#__PURE__*/ {caller}.bind(0, {r_name}, {id}, 0, {ret_expr}, {err_expr})"
      ));
    } else {
      let mut all_param_li = param_li.clone();
      all_param_li.push("opt_li".to_owned());
      let arg_call = match f.arg_mode {
        ArgMode::Empty => "0".to_owned(),
        ArgMode::Direct => {
          let p = param_li.first().map(String::as_str).unwrap_or("");
          match arg_codec {
            CodecExpr::Zero => "0".to_owned(),
            CodecExpr::Prim(s) | CodecExpr::Ident(s) => format!("{s}({p})"),
          }
        }
        ArgMode::Struct => match arg_codec {
          CodecExpr::Zero => "0".to_owned(),
          CodecExpr::Prim(s) | CodecExpr::Ident(s) => format!("{s}([{}])", param_li.join(", ")),
        },
      };
      export_li.push(format!(
        "{doc}  {fn_name} = ({}) => {caller}({r_name}, {id}, {arg_call}, {ret_expr}, {err_expr}, opt_li)",
        all_param_li.join(", ")
      ));
    }
  }
  if !export_li.is_empty() {
    out.push_str("\nexport const\n");
    out.push_str(&export_li.join(",\n"));
    out.push('\n');
  }
  Ok(out)
}

/// Probes `node` without descending into `Node::Ref` (those already resolved separately).
fn node_render_probe(node: &Node, state: &mut Render<'_>) {
  if !matches!(node, Node::Ref { .. }) {
    let _ = node_render(node, state, true, "");
  }
}

/// Resolves a `SlotSpec` into its JS identifier expression.
fn slot_expr(
  spec: &SlotSpec,
  enc_alias_map: &HashMap<String, String>,
  dec_alias_map: &HashMap<String, String>,
  codec_local_map: &HashMap<(usize, Dir), String>,
  syn_name_li: &[String],
) -> CodecExpr {
  match spec {
    SlotSpec::Zero => CodecExpr::Zero,
    SlotSpec::Prim(dir, raw) => {
      let map = match dir {
        Dir::Enc => enc_alias_map,
        Dir::Dec => dec_alias_map,
      };
      CodecExpr::Prim(map[raw].clone())
    }
    SlotSpec::Ref(canon_idx, dir) => CodecExpr::Ident(codec_local_map[&(*canon_idx, *dir)].clone()),
    SlotSpec::Syn(idx) => CodecExpr::Ident(syn_name_li[*idx].clone()),
  }
}

/// Assigns non-colliding local identifiers for a sorted set of combinator names.
fn comb_alias_pick(
  comb_set: &HashSet<String>,
  fallback_suffix: &str,
  used_local: &mut HashSet<String>,
) -> HashMap<String, String> {
  let mut name_li = comb_set.iter().cloned().collect::<Vec<_>>();
  name_li.sort();
  let mut out = HashMap::with_capacity(name_li.len());
  for raw in name_li {
    let base = if !used_local.contains(&raw) || fallback_suffix.is_empty() {
      raw.clone()
    } else {
      format!("{raw}{fallback_suffix}")
    };
    let local = local_pick(&base, used_local);
    out.insert(raw, local);
  }
  out
}

/// Builds a sorted `import { ... } from '...'` line honoring local aliases.
fn comb_import_line(alias_map: &HashMap<String, String>, path: &str) -> String {
  let mut pair_li = alias_map.iter().collect::<Vec<_>>();
  pair_li.sort_by_key(|(a, _)| *a);
  let spec_li = pair_li
    .into_iter()
    .map(|(orig, local)| import_spec_one(orig, local))
    .collect::<Vec<_>>();
  format!("import {{ {} }} from {}", spec_li.join(", "), js_str(path))
}

/// Builds `import default, { named } from '...'` omitting unused bindings.
fn runtime_import_line(
  default_local: Option<&str>,
  named_orig: &str,
  named_local: Option<&str>,
  path: &str,
) -> Option<String> {
  let quoted = js_str(path);
  match (default_local, named_local) {
    (Some(def), Some(named)) => Some(format!(
      "import {def}, {{ {} }} from {quoted}",
      import_spec_one(named_orig, named)
    )),
    (Some(def), None) => Some(format!("import {def} from {quoted}")),
    (None, Some(named)) => Some(format!(
      "import {{ {} }} from {quoted}",
      import_spec_one(named_orig, named)
    )),
    (None, None) => None,
  }
}

/// Formats `orig` or `orig as local`.
fn import_spec_one(orig: &str, local: &str) -> String {
  if orig == local {
    orig.to_owned()
  } else {
    format!("{orig} as {local}")
  }
}

/// Error for a missing codec instance on one generated function.
fn codec_missing(route: &RouteApi, f: &FnApi, kind: &str) -> GenErr {
  GenErr::new(format!(
    "route `{}` function `{}` has no {kind} codec instance",
    route.name, f.name
  ))
}

/// Picks one module-local name that is not taken.
fn local_pick(base: &str, used: &mut HashSet<String>) -> String {
  let mut name = js_ident(base);
  while used.contains(&name) {
    name.push('_');
  }
  used.insert(name.clone());
  name
}

/// Emits `<Comp>/api.d.ts` (or `api.d.ts` for root) for one route.
pub(super) fn route_dts(
  route: &RouteApi,
  from_dir_li: &[String],
  local_type_li: &[usize],
  layout: &JsLayout<'_>,
) -> GenResult<String> {
  let ir = layout.ir;
  let fn_export_li = fn_export_name_li(route)?;
  let empty_map = HashMap::new();
  let probe = TsCtx {
    ir,
    ref_name_map: &empty_map,
  };
  let mut dep_set = HashSet::new();
  for f in &route.fn_li {
    let _ = fn_signature(f, &camel(&f.name), &probe, &mut dep_set, "ReqOptLi");
  }
  for &idx in local_type_li {
    dep_set.insert(idx);
    if let Some(schema) = &ir.db.inst_li[idx].node {
      let _ = probe.ty(schema, &mut dep_set);
    }
  }
  let mut shared_dep_li = dep_set
    .into_iter()
    .filter(|idx| layout.shared_type_set.contains(idx))
    .collect::<Vec<_>>();
  shared_dep_li.sort_by(|&a, &b| cmp_inst(ir, a, b));

  let mut used: HashSet<String> = fn_export_li.iter().cloned().collect();
  for name in TS_GLOBAL_LI {
    used.insert((*name).to_owned());
  }
  let mut const_used: HashSet<String> = fn_export_li.iter().cloned().collect();
  let mut inline_const_li = Vec::with_capacity(local_type_li.len());
  for &inst_idx in local_type_li {
    let inst = &ir.db.inst_li[inst_idx];
    let node = &layout.node_li[inst_idx];
    let entry_li = const_entry_li(inst, node, &mut const_used);
    for (_, name, _) in &entry_li {
      used.insert(name.clone());
    }
    inline_const_li.push(entry_li);
  }

  let opt_local = local_pick("ReqOptLi", &mut used);
  let mut all_dep_li = Vec::with_capacity(shared_dep_li.len() + local_type_li.len());
  all_dep_li.extend(shared_dep_li.iter().copied());
  all_dep_li.extend(local_type_li.iter().copied());
  let ref_name_map = ref_name_pick(ir, &all_dep_li, &mut used);

  let ctx = TsCtx {
    ir,
    ref_name_map: &ref_name_map,
  };
  let mut dummy = HashSet::new();
  let fn_text_li = route
    .fn_li
    .iter()
    .zip(&fn_export_li)
    .map(|(f, js_name)| fn_signature(f, js_name, &ctx, &mut dummy, &opt_local))
    .collect::<Vec<_>>();

  let mut out = format!("{HEADER}\n\n");
  if !route.doc.is_empty() {
    out.push_str(&js_doc(&route.doc, ""));
    out.push('\n');
  }
  for idx in &shared_dep_li {
    let orig = ts_ident(&ir.db.inst_li[*idx].name);
    let local = &ref_name_map[idx];
    let spec = import_spec_one(&orig, local);
    let rel = shared_type_import_path(ir, from_dir_li, layout.shared_dir, *idx);
    out.push_str(&format!("import type {{ {spec} }} from {}\n", js_str(&rel)));
  }
  if !shared_dep_li.is_empty() {
    out.push('\n');
  }
  for (&idx, const_li) in local_type_li.iter().zip(&inline_const_li) {
    out.push_str(&inline_type_dts(idx, ir, &ctx, const_li));
    out.push('\n');
  }
  if !route.fn_li.is_empty() {
    out.push_str(&format!(
      "type {opt_local} = ReadonlyArray<readonly [1, AbortSignal] | readonly [2, ReadonlyArray<readonly [string, string]>]>\n\n"
    ));
  }
  out.push_str(&fn_text_li.join("\n"));
  Ok(out)
}

/// Deterministic sort order for raw instances by `(path_li, name)`.
fn cmp_inst(ir: &ApiIr, a: usize, b: usize) -> Ordering {
  let ia = &ir.db.inst_li[a];
  let ib = &ir.db.inst_li[b];
  ia.path_li
    .cmp(&ib.path_li)
    .then_with(|| ia.name.cmp(&ib.name))
}

/// Renders one exported function signature.
fn fn_signature(
  f: &FnApi,
  js_name: &str,
  ctx: &TsCtx<'_>,
  dep_set: &mut HashSet<usize>,
  opt_local: &str,
) -> String {
  let name_li = biz_param_li(f);
  let mut name_iter = name_li.iter();
  let mut param_li = Vec::new();
  for arg in &f.arg_li {
    let ArgIr::Biz {
      schema, optional, ..
    } = arg
    else {
      continue;
    };
    let name = name_iter.next().expect("biz param name matches");
    if *optional {
      let ty = ctx.optional_inner(schema, dep_set);
      param_li.push(format!("{name}?: {ty}"));
    } else {
      let ty = ctx.ty(schema, dep_set);
      param_li.push(format!("{name}: {ty}"));
    }
  }
  param_li.push(format!("opt_li?: {opt_local}"));
  let ret = if f.item.is_some() {
    let ty = f
      .item
      .as_ref()
      .map(|s| ctx.ty(s, dep_set))
      .unwrap_or_else(|| "void".to_owned());
    format!("AsyncGenerator<{ty}, void, unknown>")
  } else {
    let ty = if f.ok_unit {
      "void".to_owned()
    } else {
      ctx.ty(&f.ok, dep_set)
    };
    format!("Promise<{ty}>")
  };
  format!(
    "{}export function {js_name}({}): {ret}\n",
    js_doc(&f.doc, ""),
    param_li.join(", ")
  )
}
