//! JavaScript, declaration and frontend call generation aligned with `webc` layout.

mod codec;
mod node;
mod route;
mod ts;

use ihash::{HashMap, HashMapExt, HashSet, HashSetExt};

use self::{
  codec::{EmitCtx, const_emit, shared_emit, type_emit},
  node::{Node, node_of, shared_select, sub_collect_unique, sub_count},
  route::{route_dts, route_js},
  ts::type_dts_one,
};
use crate::{
  err::{GenErr, GenResult},
  plan::Plan,
  schema::{ApiIr, ArgMode, Schema},
  util::pascal,
};

/// Codec direction for wire serialization or deserialization.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Dir {
  Enc,
  Dec,
}

impl Dir {
  /// Short filename suffix (`"E"` or `"D"`).
  pub const fn suffix(self) -> &'static str {
    match self {
      Self::Enc => "E",
      Self::Dec => "D",
    }
  }

  /// Stem of the directional shared helper module (`"_e"` or `"_d"`).
  pub const fn helper_stem(self) -> &'static str {
    match self {
      Self::Enc => "_e",
      Self::Dec => "_d",
    }
  }

  /// File name of the directional shared helper module (`"_e.js"` or `"_d.js"`).
  pub const fn helper_file(self) -> &'static str {
    match self {
      Self::Enc => "_e.js",
      Self::Dec => "_d.js",
    }
  }

  /// Subpath under the icode JS package (`"encode.js"` or `"decode.js"`).
  pub const fn mode_file(self) -> &'static str {
    match self {
      Self::Enc => "encode.js",
      Self::Dec => "decode.js",
    }
  }
}

/// Names reserved by generated codec modules.
const RESERVED_LI: &[&str] = &[
  "unit",
  "bool",
  "u8",
  "i8",
  "u16",
  "i16",
  "u32",
  "i32",
  "u64",
  "i64",
  "u64n",
  "i64n",
  "u128",
  "i128",
  "f32",
  "f64",
  "str",
  "bytes",
  "vec",
  "arr",
  "opt",
  "res",
  "map",
  "tuple",
  "struct",
  "enu",
  "enuVal",
  "def",
  "defFn",
  "arguments",
  "async",
  "await",
  "break",
  "case",
  "catch",
  "class",
  "const",
  "continue",
  "default",
  "delete",
  "do",
  "else",
  "enum",
  "eval",
  "export",
  "extends",
  "false",
  "finally",
  "for",
  "function",
  "if",
  "implements",
  "import",
  "in",
  "instanceof",
  "interface",
  "let",
  "new",
  "null",
  "of",
  "package",
  "private",
  "protected",
  "public",
  "return",
  "static",
  "super",
  "switch",
  "this",
  "throw",
  "true",
  "try",
  "typeof",
  "var",
  "void",
  "while",
  "with",
  "yield",
];

/// Cross-route sharing partition used by codec, route, and declaration emitters.
struct JsLayout<'a> {
  ir: &'a ApiIr,
  node_li: &'a [Node],
  alias_of: &'a [Option<usize>],
  shared_dir: &'a str,
  shared_type_set: &'a HashSet<usize>,
  shared_enc_canon_set: &'a HashSet<usize>,
  shared_dec_canon_set: &'a HashSet<usize>,
  enc_shared_map: &'a HashMap<String, String>,
  dec_shared_map: &'a HashMap<String, String>,
}

impl<'a> JsLayout<'a> {
  /// Returns the canonical representative index of `inst_idx`.
  pub fn canon_of(&self, inst_idx: usize) -> usize {
    self.alias_of[inst_idx].unwrap_or(inst_idx)
  }

  /// Whether canonical codec `(canon_idx, dir)` belongs to the shared directory.
  pub fn is_shared_codec(&self, canon_idx: usize, dir: Dir) -> bool {
    match dir {
      Dir::Enc => self.shared_enc_canon_set.contains(&canon_idx),
      Dir::Dec => self.shared_dec_canon_set.contains(&canon_idx),
    }
  }

  /// Shared pure helper map for `dir`.
  pub fn shared_map(&self, dir: Dir) -> &'a HashMap<String, String> {
    match dir {
      Dir::Enc => self.enc_shared_map,
      Dir::Dec => self.dec_shared_map,
    }
  }
}

/// Walks `schema` and adds every reachable non-synthetic raw instance to `raw_out`,
/// and canonical instances to `canon_out`.
fn walk_schema(
  ir: &ApiIr,
  schema: &Schema,
  alias_of: &[Option<usize>],
  raw_out: &mut HashSet<usize>,
  canon_out: &mut HashSet<usize>,
) {
  match schema {
    Schema::Prim(_) => {}
    Schema::Ref(key) => {
      let inst_idx = ir
        .db
        .inst_of_key(key)
        .expect("every schema reference exists");
      walk_inst(ir, inst_idx, alias_of, raw_out, canon_out);
    }
    Schema::Vec(inner) | Schema::Opt(inner) | Schema::Arr(inner, _) | Schema::Def(inner, _) => {
      walk_schema(ir, inner, alias_of, raw_out, canon_out);
    }
    Schema::Res(ok, err) => {
      walk_schema(ir, ok, alias_of, raw_out, canon_out);
      walk_schema(ir, err, alias_of, raw_out, canon_out);
    }
    Schema::Map(k, v) => {
      walk_schema(ir, k, alias_of, raw_out, canon_out);
      walk_schema(ir, v, alias_of, raw_out, canon_out);
    }
    Schema::Tuple(item_li) => {
      for item in item_li {
        walk_schema(ir, item, alias_of, raw_out, canon_out);
      }
    }
    Schema::Struct(field_li) => {
      for field in field_li {
        walk_schema(ir, &field.schema, alias_of, raw_out, canon_out);
      }
    }
    Schema::Enum(var_li) => {
      for var in var_li {
        for field in &var.field_li {
          walk_schema(ir, &field.schema, alias_of, raw_out, canon_out);
        }
      }
    }
  }
}

/// Records non-synthetic reachability for `inst_idx` and recursively visits its fields.
fn walk_inst(
  ir: &ApiIr,
  inst_idx: usize,
  alias_of: &[Option<usize>],
  raw_out: &mut HashSet<usize>,
  canon_out: &mut HashSet<usize>,
) {
  let inst = &ir.db.inst_li[inst_idx];
  if !inst.synthetic {
    if !raw_out.insert(inst_idx) {
      return;
    }
    let canon = alias_of[inst_idx].unwrap_or(inst_idx);
    canon_out.insert(canon);
  }
  if let Some(schema) = &inst.node {
    walk_schema(ir, schema, alias_of, raw_out, canon_out);
  }
}

/// Ensures every canonical child codec reachable from `canon_set` is also marked shared.
fn close_shared_canon(ir: &ApiIr, alias_of: &[Option<usize>], canon_set: &mut HashSet<usize>) {
  let mut stack = canon_set.iter().copied().collect::<Vec<_>>();
  while let Some(canon_idx) = stack.pop() {
    let mut raw_child_set = HashSet::new();
    let mut canon_child_set = HashSet::new();
    if let Some(schema) = &ir.db.inst_li[canon_idx].node {
      walk_schema(
        ir,
        schema,
        alias_of,
        &mut raw_child_set,
        &mut canon_child_set,
      );
    }
    for child in canon_child_set {
      if canon_set.insert(child) {
        stack.push(child);
      }
    }
  }
}

type SubCountResult = (HashMap<String, i32>, HashMap<String, Node>);

/// Collects pure sub-expression counts across shared codecs (per shared codec) plus
/// non-shared nodes of each route (at most +1 per route).
fn count_dir_sub(
  ir: &ApiIr,
  node_li: &[Node],
  alias_of: &[Option<usize>],
  route_slot_li: &[Vec<usize>],
  route_local_canon_li: &[HashSet<usize>],
  shared_canon_set: &HashSet<usize>,
) -> SubCountResult {
  let mut count_map: HashMap<String, i32> = HashMap::new();
  let mut node_map: HashMap<String, Node> = HashMap::new();

  // Shared canonical codecs count sub-expressions internally once per codec.
  for &canon_idx in shared_canon_set {
    sub_count(&node_li[canon_idx], &mut count_map, &mut node_map, true);
  }

  // Non-shared codecs + route synthetic call slots contribute +1 per unique key per route,
  // so single-route combinators remain inlined inside `<Comp>/api.js` rather than leaking to `_e/_d`.
  for (local_canon_set, slot_li) in route_local_canon_li.iter().zip(route_slot_li) {
    let mut route_seen = HashSet::new();
    for &canon_idx in local_canon_set {
      sub_collect_unique(&node_li[canon_idx], &mut route_seen, &mut node_map, true);
    }
    for &slot_inst in slot_li {
      if !ir.db.inst_li[slot_inst].synthetic {
        let canon = alias_of[slot_inst].unwrap_or(slot_inst);
        if !shared_canon_set.contains(&canon) {
          sub_collect_unique(&node_li[canon], &mut route_seen, &mut node_map, true);
        }
      } else if !matches!(node_li[slot_inst], Node::Prim(_)) {
        sub_collect_unique(&node_li[slot_inst], &mut route_seen, &mut node_map, true);
      }
    }
    for key in route_seen {
      *count_map.entry(key).or_insert(0) += 1;
    }
  }

  (count_map, node_map)
}

/// Collects canonical type indices reused across at least two routes and closes dependencies.
fn shared_canon_collect(
  ir: &ApiIr,
  alias_of: &[Option<usize>],
  route_cnt_map: HashMap<usize, usize>,
) -> HashSet<usize> {
  let mut set: HashSet<usize> = route_cnt_map
    .into_iter()
    .filter(|&(_, cnt)| cnt >= 2)
    .map(|(canon, _)| canon)
    .collect();
  close_shared_canon(ir, alias_of, &mut set);
  set
}

/// Drops shared canonical indices from each route's local canonical set.
fn local_canon_filter(
  route_canon_li: Vec<HashSet<usize>>,
  shared_set: &HashSet<usize>,
) -> Vec<HashSet<usize>> {
  route_canon_li
    .into_iter()
    .map(|set| {
      set
        .into_iter()
        .filter(|c| !shared_set.contains(c))
        .collect()
    })
    .collect()
}

struct SharedDirIn<'a> {
  dir: Dir,
  ir: &'a ApiIr,
  node_li: &'a [Node],
  alias_of: &'a [Option<usize>],
  idx_li: &'a [usize],
  slot_li: &'a [Vec<usize>],
  local_canon_li: &'a [HashSet<usize>],
  shared_canon_set: &'a HashSet<usize>,
  shared_dir: &'a str,
  pkg: &'a str,
}

/// Emits shared combinator helper `_e`/`_d` and canonical codecs for one direction.
fn emit_dir_shared(plan: &mut Plan, input: SharedDirIn<'_>) -> GenResult<HashMap<String, String>> {
  let used_set: HashSet<String> = RESERVED_LI.iter().map(|s| (*s).to_owned()).collect();
  let mut used_helpers = used_set.clone();
  let (mut count_map, node_map) = count_dir_sub(
    input.ir,
    input.node_li,
    input.alias_of,
    input.slot_li,
    input.local_canon_li,
    input.shared_canon_set,
  );
  let (shared_li, shared_map) = shared_select(&mut count_map, &node_map, &mut used_helpers);
  if !shared_li.is_empty() {
    plan.js(
      vec![
        input.shared_dir.to_owned(),
        input.dir.helper_file().to_owned(),
      ],
      shared_emit(input.dir, &shared_li, input.pkg),
    )?;
  }
  let emit_ctx = EmitCtx {
    ir: input.ir,
    node_li: input.node_li,
    alias_of: input.alias_of,
    shared_dir: input.shared_dir,
    shared_map: &shared_map,
    used_set: &used_helpers,
    pkg: input.pkg,
  };
  for &idx in input.idx_li {
    if input.shared_canon_set.contains(&idx) {
      let (mut seg_li, text) = type_emit(input.dir, idx, &emit_ctx);
      let file = seg_li.pop().ok_or_else(|| {
        GenErr::new(format!(
          "type `{}` has an empty output path",
          input.ir.db.inst_li[idx].name
        ))
      })?;
      seg_li.push(format!("{file}.js"));
      plan.js(seg_li, text)?;
    }
  }
  Ok(shared_map)
}

/// Plans every JS and declaration file.
pub fn emit(
  plan: &mut Plan,
  ir: &ApiIr,
  cfg: &crate::Config,
  func_map: &HashMap<String, u32>,
) -> GenResult<()> {
  let db = &ir.db;
  let shared_dir = cfg.shared_dir.as_str();
  for route in &ir.route_li {
    if route.name != "root" && pascal(&route.name).eq_ignore_ascii_case(shared_dir) {
      return Err(GenErr::new(format!(
        "route `{}` maps to component directory `{}`, which collides with `--shared {shared_dir}`",
        route.name,
        pascal(&route.name)
      )));
    }
  }

  let node_li = db
    .inst_li
    .iter()
    .map(|inst| {
      let node = inst.node.as_ref().ok_or_else(|| {
        GenErr::new(format!(
          "type `{}` has no built schema",
          inst.path_li.join("/")
        ))
      })?;
      Ok(node_of(db, node))
    })
    .collect::<GenResult<Vec<_>>>()?;

  let mut idx_li = (0..db.inst_li.len()).collect::<Vec<_>>();
  idx_li.sort_by(|&a, &b| {
    let ia = &db.inst_li[a];
    let ib = &db.inst_li[b];
    ia.path_li
      .cmp(&ib.path_li)
      .then_with(|| ia.name.cmp(&ib.name))
  });

  let mut alias_map: HashMap<String, usize> = HashMap::new();
  let mut alias_of: Vec<Option<usize>> = vec![None; db.inst_li.len()];
  for &idx in &idx_li {
    let inst = &db.inst_li[idx];
    if inst.synthetic {
      continue;
    }
    let ns = format!("{}/{}", inst.path_li.join("/"), node_li[idx].key());
    match alias_map.get(&ns) {
      Some(&first) => alias_of[idx] = Some(first),
      None => {
        alias_map.insert(ns, idx);
      }
    }
  }

  let route_cnt = ir.route_li.len();
  let mut route_enc_canon = Vec::with_capacity(route_cnt);
  let mut route_dec_canon = Vec::with_capacity(route_cnt);
  let mut route_type_li = Vec::with_capacity(route_cnt);
  let mut route_enc_slot_li = Vec::with_capacity(route_cnt);
  let mut route_dec_slot_li = Vec::with_capacity(route_cnt);

  let mut type_route_cnt: HashMap<usize, usize> = HashMap::new();
  let mut enc_route_cnt: HashMap<usize, usize> = HashMap::new();
  let mut dec_route_cnt: HashMap<usize, usize> = HashMap::new();

  for route in &ir.route_li {
    let mut enc_raw = HashSet::new();
    let mut enc_canon = HashSet::new();
    let mut dec_raw = HashSet::new();
    let mut dec_canon = HashSet::new();
    let mut enc_slot_li = Vec::new();
    let mut dec_slot_li = Vec::new();

    for f in &route.fn_li {
      match f.arg_mode {
        ArgMode::Empty => {}
        ArgMode::Direct => {
          if let Some(inst) = f.arg_inst {
            enc_slot_li.push(inst);
            walk_inst(ir, inst, &alias_of, &mut enc_raw, &mut enc_canon);
          }
        }
        ArgMode::Struct => {
          if let Some(inst) = f.wrap_inst {
            enc_slot_li.push(inst);
            walk_inst(ir, inst, &alias_of, &mut enc_raw, &mut enc_canon);
          }
        }
      }
      if f.item.is_some() {
        if let Some(inst) = f.item_inst {
          dec_slot_li.push(inst);
          walk_inst(ir, inst, &alias_of, &mut dec_raw, &mut dec_canon);
        }
      } else if let Some(inst) = f.ok_inst {
        dec_slot_li.push(inst);
        walk_inst(ir, inst, &alias_of, &mut dec_raw, &mut dec_canon);
      }
      if let Some(inst) = f.err_inst {
        dec_slot_li.push(inst);
        walk_inst(ir, inst, &alias_of, &mut dec_raw, &mut dec_canon);
      }
    }

    let mut all_type = enc_raw;
    all_type.extend(dec_raw);
    for &idx in &all_type {
      *type_route_cnt.entry(idx).or_insert(0) += 1;
    }
    for &canon in &enc_canon {
      *enc_route_cnt.entry(canon).or_insert(0) += 1;
    }
    for &canon in &dec_canon {
      *dec_route_cnt.entry(canon).or_insert(0) += 1;
    }

    route_enc_canon.push(enc_canon);
    route_dec_canon.push(dec_canon);
    route_type_li.push(all_type);
    route_enc_slot_li.push(enc_slot_li);
    route_dec_slot_li.push(dec_slot_li);
  }

  let shared_type_set: HashSet<usize> = type_route_cnt
    .into_iter()
    .filter(|&(_, cnt)| cnt >= 2)
    .map(|(idx, _)| idx)
    .collect();
  let shared_enc_canon_set = shared_canon_collect(ir, &alias_of, enc_route_cnt);
  let shared_dec_canon_set = shared_canon_collect(ir, &alias_of, dec_route_cnt);

  let route_local_enc = local_canon_filter(route_enc_canon, &shared_enc_canon_set);
  let route_local_dec = local_canon_filter(route_dec_canon, &shared_dec_canon_set);

  let enc_shared_map = emit_dir_shared(
    plan,
    SharedDirIn {
      dir: Dir::Enc,
      ir,
      node_li: &node_li,
      alias_of: &alias_of,
      idx_li: &idx_li,
      slot_li: &route_enc_slot_li,
      local_canon_li: &route_local_enc,
      shared_canon_set: &shared_enc_canon_set,
      shared_dir,
      pkg: &cfg.icode_pkg,
    },
  )?;
  let dec_shared_map = emit_dir_shared(
    plan,
    SharedDirIn {
      dir: Dir::Dec,
      ir,
      node_li: &node_li,
      alias_of: &alias_of,
      idx_li: &idx_li,
      slot_li: &route_dec_slot_li,
      local_canon_li: &route_local_dec,
      shared_canon_set: &shared_dec_canon_set,
      shared_dir,
      pkg: &cfg.icode_pkg,
    },
  )?;

  // Emit shared type declarations & numeric index constants under `<shared_dir>/`.
  for &idx in &idx_li {
    if !shared_type_set.contains(&idx) {
      continue;
    }
    if let Some((seg_li, text)) = const_emit(idx, ir, &node_li, shared_dir) {
      plan.js(seg_li, text)?;
    }
    let (dts_seg_li, dts_text) = type_dts_one(idx, ir, &node_li, shared_dir);
    plan.js(dts_seg_li, dts_text)?;
  }

  // Emit `<Comp>/api.js` and `<Comp>/api.d.ts` (or `api.js` / `api.d.ts` for root).
  let layout = JsLayout {
    ir,
    node_li: &node_li,
    alias_of: &alias_of,
    shared_dir,
    shared_type_set: &shared_type_set,
    shared_enc_canon_set: &shared_enc_canon_set,
    shared_dec_canon_set: &shared_dec_canon_set,
    enc_shared_map: &enc_shared_map,
    dec_shared_map: &dec_shared_map,
  };
  for (r_idx, route) in ir.route_li.iter().enumerate() {
    let from_dir_li = if route.name == "root" {
      Vec::new()
    } else {
      vec![pascal(&route.name)]
    };
    let mut local_type_li = route_type_li[r_idx]
      .iter()
      .copied()
      .filter(|idx| !shared_type_set.contains(idx))
      .collect::<Vec<_>>();
    local_type_li.sort_by(|&a, &b| {
      let ia = &db.inst_li[a];
      let ib = &db.inst_li[b];
      ia.path_li
        .cmp(&ib.path_li)
        .then_with(|| ia.name.cmp(&ib.name))
    });

    let js_text = route_js(route, &from_dir_li, &local_type_li, &layout, func_map, cfg)?;
    let dts_text = route_dts(route, &from_dir_li, &local_type_li, &layout)?;

    let mut js_seg = from_dir_li.clone();
    js_seg.push("api.js".to_owned());
    let mut dts_seg = from_dir_li;
    dts_seg.push("api.d.ts".to_owned());
    plan.js(js_seg, js_text)?;
    plan.js(dts_seg, dts_text)?;
  }
  Ok(())
}
