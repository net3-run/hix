//! Node tree of one wire schema and its JavaScript codec rendering.

use ihash::{HashMap, HashMapExt, HashSet, HashSetExt};

use crate::{
  scan::{I128, U64N, UNIT},
  schema::{DefVal, FieldIr, Schema, SchemaDb, VarIr, enum_is_unit, prim_name},
  util::{js_ident, js_str},
};

/// One rendered schema node.
#[derive(Clone)]
pub(super) enum Node {
  Prim(u16),
  Ref {
    inst: String,
    key: String,
    slug: String,
  },
  Call {
    fn_id: &'static str,
    key: String,
    pure: bool,
    slug: String,
    child_li: Vec<Node>,
  },
  Arr {
    key: String,
    pure: bool,
    slug: String,
    inner: Box<Node>,
    len: usize,
  },
  Tuple {
    key: String,
    pure: bool,
    slug: String,
    child_li: Vec<Node>,
  },
  Def {
    fn_id: &'static str,
    key: String,
    pure: bool,
    slug: String,
    inner: Box<Node>,
    val: String,
    is_fn: bool,
  },
  Struct {
    key: String,
    pure: bool,
    slug: String,
    field_li: Vec<FieldNode>,
  },
  Enum {
    key: String,
    pure: bool,
    slug: String,
    var_li: Vec<VarNode>,
    is_unit: bool,
  },
}

/// One rendered struct field.
#[derive(Clone)]
pub(super) struct FieldNode {
  pub name: Option<String>,
  pub doc: String,
  pub node: Node,
}

/// One rendered enum variant.
#[derive(Clone)]
pub(super) struct VarNode {
  pub name: Option<String>,
  pub doc: String,
  pub node_li: Vec<Node>,
}

pub(super) type SharedLi = Vec<(String, Node)>;
pub(super) type SharedMap = HashMap<String, String>;
pub(super) type RefBind = (HashMap<String, String>, Vec<(String, usize)>);

impl Node {
  /// Stable key.
  pub fn key(&self) -> &str {
    match self {
      Self::Prim(id) => prim_name(*id),
      Self::Ref { key, .. }
      | Self::Call { key, .. }
      | Self::Arr { key, .. }
      | Self::Tuple { key, .. }
      | Self::Def { key, .. }
      | Self::Struct { key, .. }
      | Self::Enum { key, .. } => key.as_str(),
    }
  }

  /// Whether the node is safe to hoist into a shared helper.
  pub fn pure(&self) -> bool {
    match self {
      Self::Prim(_) => true,
      Self::Ref { .. } => false,
      Self::Call { pure, .. }
      | Self::Arr { pure, .. }
      | Self::Tuple { pure, .. }
      | Self::Def { pure, .. }
      | Self::Struct { pure, .. }
      | Self::Enum { pure, .. } => *pure,
    }
  }

  /// Readable helper-name fragment.
  pub fn slug(&self) -> &str {
    match self {
      Self::Prim(id) => prim_name(*id),
      Self::Ref { slug, .. }
      | Self::Call { slug, .. }
      | Self::Arr { slug, .. }
      | Self::Tuple { slug, .. }
      | Self::Def { slug, .. }
      | Self::Struct { slug, .. }
      | Self::Enum { slug, .. } => slug.as_str(),
    }
  }

  /// Visits every direct child node without allocating a temporary list.
  pub fn visit_child(&self, mut f: impl FnMut(&Node)) {
    match self {
      Self::Prim(_) | Self::Ref { .. } => {}
      Self::Call { child_li, .. } | Self::Tuple { child_li, .. } => {
        for child in child_li {
          f(child);
        }
      }
      Self::Arr { inner, .. } | Self::Def { inner, .. } => f(inner),
      Self::Struct { field_li, .. } => {
        for field in field_li {
          f(&field.node);
        }
      }
      Self::Enum { var_li, .. } => {
        for var in var_li {
          for child in &var.node_li {
            f(child);
          }
        }
      }
    }
  }

  /// Whether this is a primitive node.
  pub fn is_prim(&self) -> bool {
    matches!(self, Self::Prim(_))
  }
}

/// Renders one schema into a node tree.
pub(super) fn node_of(db: &SchemaDb, schema: &Schema) -> Node {
  match schema {
    Schema::Prim(id) => Node::Prim(*id),
    Schema::Ref(key) => Node::Ref {
      inst: key.clone(),
      key: format!("@{key}"),
      slug: key.replace(['/', '<', '>', ',', '(', ')', '@', ' ', ':', ';'], "_"),
    },
    Schema::Vec(inner) => call_node("vec", vec![node_of(db, inner)]),
    Schema::Opt(inner) => call_node("opt", vec![node_of(db, inner)]),
    Schema::Res(ok, err) => call_node("res", vec![node_of(db, ok), node_of(db, err)]),
    Schema::Map(k, v) => call_node("map", vec![node_of(db, k), node_of(db, v)]),
    Schema::Tuple(item_li) => {
      let child_li = item_li.iter().map(|s| node_of(db, s)).collect::<Vec<_>>();
      let pure = child_li.iter().all(Node::pure);
      let mut key = String::from("tuple([");
      let mut slug = String::from("tuple");
      for (idx, child) in child_li.iter().enumerate() {
        if idx > 0 {
          key.push(',');
        }
        key.push_str(child.key());
        slug.push_str(&cap(child.slug()));
      }
      key.push_str("])");
      Node::Tuple {
        key,
        pure,
        slug,
        child_li,
      }
    }
    Schema::Arr(inner, len) => {
      let inner = node_of(db, inner);
      let pure = inner.pure();
      let key = format!("arr({},{len})", inner.key());
      let slug = format!("arr{}_{len}", cap(inner.slug()));
      Node::Arr {
        key,
        pure,
        slug,
        inner: Box::new(inner),
        len: *len,
      }
    }
    Schema::Def(inner, val) => {
      let is_fn = matches!(
        val,
        DefVal::Arr(_) | DefVal::ByteList(_) | DefVal::Repeat(_, _)
      );
      let val = val_expr(val, inner);
      let inner = node_of(db, inner);
      let fn_id = if is_fn { "defFn" } else { "def" };
      let pure = inner.pure();
      let key = format!("{fn_id}({},{})", inner.key(), val);
      let val_slug: String = val
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(12)
        .collect();
      let slug = format!("{fn_id}{}_{val_slug}", cap(inner.slug()));
      Node::Def {
        fn_id,
        key,
        pure,
        slug,
        inner: Box::new(inner),
        val,
        is_fn,
      }
    }
    Schema::Struct(field_li) => struct_node(db, field_li),
    Schema::Enum(var_li) => enum_node(db, var_li),
  }
}

/// Builds one combinator call node.
fn call_node(fn_id: &'static str, child_li: Vec<Node>) -> Node {
  let pure = child_li.iter().all(Node::pure);
  let mut key = String::with_capacity(16);
  let mut slug = String::from(fn_id);
  key.push_str(fn_id);
  key.push('(');
  for (idx, child) in child_li.iter().enumerate() {
    if idx > 0 {
      key.push(',');
    }
    key.push_str(child.key());
    slug.push_str(&cap(child.slug()));
  }
  key.push(')');
  Node::Call {
    fn_id,
    key,
    pure,
    slug,
    child_li,
  }
}

/// Builds one struct node.
fn struct_node(db: &SchemaDb, field_li: &[FieldIr]) -> Node {
  let field_li = field_li
    .iter()
    .map(|f| FieldNode {
      name: f.name.clone(),
      doc: f.doc.clone(),
      node: node_of(db, &f.schema),
    })
    .collect::<Vec<_>>();
  let pure = field_li.iter().all(|f| f.node.pure());
  let mut key = String::from("struct([");
  let mut slug = String::from("struct");
  for (idx, field) in field_li.iter().enumerate() {
    if idx > 0 {
      key.push(',');
    }
    key.push_str(field.node.key());
    if idx < 3 {
      slug.push_str(&cap(field.node.slug()));
    }
  }
  key.push_str("])");
  Node::Struct {
    key,
    pure,
    slug,
    field_li,
  }
}

/// Builds one enum node.
fn enum_node(db: &SchemaDb, var_li: &[VarIr]) -> Node {
  let is_unit = enum_is_unit(var_li);
  let var_li = var_li
    .iter()
    .map(|v| VarNode {
      name: Some(v.name.clone()),
      doc: v.doc.clone(),
      node_li: v.field_li.iter().map(|f| node_of(db, &f.schema)).collect(),
    })
    .collect::<Vec<_>>();
  let pure = var_li.iter().flat_map(|v| v.node_li.iter()).all(Node::pure);
  let key = if is_unit {
    format!("enu({})", var_li.len())
  } else {
    let mut key = String::from("enuVal([");
    for (var_idx, var) in var_li.iter().enumerate() {
      if var_idx > 0 {
        key.push(',');
      }
      if var.node_li.is_empty() {
        continue;
      }
      key.push('[');
      for (field_idx, node) in var.node_li.iter().enumerate() {
        if field_idx > 0 {
          key.push(',');
        }
        key.push_str(node.key());
      }
      key.push(']');
    }
    key.push_str("])");
    key
  };
  Node::Enum {
    key,
    pure,
    slug: format!("enu_{}", var_li.len()),
    var_li,
    is_unit,
  }
}

/// A unit schema used when a default value has no matching element schema.
const UNIT_SCHEMA: Schema = Schema::Prim(UNIT);

/// Whether a schema encodes with the BigInt suffix.
fn is_big(schema: &Schema) -> bool {
  match schema {
    Schema::Prim(U64N..=I128) => true,
    Schema::Def(inner, _) => is_big(inner),
    _ => false,
  }
}

/// Unwraps any `Schema::Def` wrapper to reveal the underlying container schema.
fn unwrap_def(mut schema: &Schema) -> &Schema {
  while let Schema::Def(inner, _) = schema {
    schema = inner;
  }
  schema
}

/// Renders one `[key, val]` entry literal of a `Schema::Map` default.
fn map_pair_expr(val: &DefVal, k: &Schema, v: &Schema) -> String {
  match val {
    DefVal::Arr(pair_li) => {
      let mut out = String::from("[");
      for (idx, item) in pair_li.iter().enumerate() {
        if idx > 0 {
          out.push_str(", ");
        }
        let item_schema = if idx == 0 { k } else { v };
        out.push_str(&val_expr(item, item_schema));
      }
      out.push(']');
      out
    }
    other => val_expr(other, k),
  }
}

/// Schema of one element inside a default array.
fn elem_schema(schema: &Schema, idx: usize) -> &Schema {
  match schema {
    Schema::Arr(inner, _) | Schema::Vec(inner) | Schema::Opt(inner) => inner,
    Schema::Def(inner, _) => elem_schema(inner, idx),
    Schema::Tuple(item_li) => item_li.get(idx).unwrap_or(&UNIT_SCHEMA),
    Schema::Struct(field_li) => field_li.get(idx).map(|f| &f.schema).unwrap_or(&UNIT_SCHEMA),
    Schema::Res(ok, err) => match idx {
      0 => &UNIT_SCHEMA,
      1 => ok,
      _ => err,
    },
    Schema::Enum(var_li) => {
      if idx == 0 {
        return &UNIT_SCHEMA;
      }
      let var_idx = var_li.iter().position(|v| v.default).unwrap_or(0);
      var_li
        .get(var_idx)
        .and_then(|v| v.field_li.get(idx - 1))
        .map(|f| &f.schema)
        .unwrap_or(&UNIT_SCHEMA)
    }
    _ => schema,
  }
}

/// Renders one default value.
fn val_expr(val: &DefVal, schema: &Schema) -> String {
  match val {
    DefVal::Unit => "undefined".to_owned(),
    DefVal::Bool(v) => v.to_string(),
    DefVal::Num(v) => {
      if is_big(schema) {
        format!("{v}n")
      } else {
        v.clone()
      }
    }
    DefVal::Big(v) => format!("{v}n"),
    DefVal::Str(v) => js_str(v),
    DefVal::ByteList(v) => {
      let mut out = String::from("new Uint8Array([");
      for (idx, byte) in v.iter().enumerate() {
        if idx > 0 {
          out.push_str(", ");
        }
        out.push_str(&byte.to_string());
      }
      out.push_str("])");
      out
    }
    DefVal::Arr(item_li) => {
      let mut out = String::from("[");
      if let Schema::Map(k, v) = unwrap_def(schema) {
        for (idx, item) in item_li.iter().enumerate() {
          if idx > 0 {
            out.push_str(", ");
          }
          out.push_str(&map_pair_expr(item, k, v));
        }
      } else {
        for (idx, item) in item_li.iter().enumerate() {
          if idx > 0 {
            out.push_str(", ");
          }
          out.push_str(&val_expr(item, elem_schema(schema, idx)));
        }
      }
      out.push(']');
      out
    }
    DefVal::Repeat(v, len) => {
      if *len == 0 {
        return "[]".to_owned();
      }
      let rendered = if let Schema::Map(k, v_schema) = unwrap_def(schema) {
        map_pair_expr(v, k, v_schema)
      } else {
        val_expr(v, elem_schema(schema, 0))
      };
      if matches!(
        &**v,
        DefVal::Unit | DefVal::Bool(_) | DefVal::Num(_) | DefVal::Big(_) | DefVal::Str(_)
      ) {
        format!("Array({len}).fill({rendered})")
      } else {
        format!("Array.from({{ length: {len} }}, () => {rendered})")
      }
    }
  }
}

/// Capitalizes the first character.
fn cap(text: &str) -> String {
  let mut iter = text.chars();
  match iter.next() {
    Some(first) => format!("{}{}", first.to_ascii_uppercase(), iter.as_str()),
    None => String::new(),
  }
}

/// Counts non-root pure nodes.
pub(super) fn sub_count(
  node: &Node,
  count_map: &mut HashMap<String, i32>,
  node_map: &mut HashMap<String, Node>,
  root: bool,
) {
  node.visit_child(|child| sub_count(child, count_map, node_map, false));
  if !root && node.pure() && !node.is_prim() {
    let key = node.key();
    if let Some(count) = count_map.get_mut(key) {
      *count += 1;
    } else {
      count_map.insert(key.to_owned(), 1);
      node_map.insert(key.to_owned(), node.clone());
    }
  }
}

/// Collects distinct non-root pure sub-expression nodes inside `node`.
pub(super) fn sub_collect_unique(
  node: &Node,
  seen_set: &mut HashSet<String>,
  node_map: &mut HashMap<String, Node>,
  root: bool,
) {
  node.visit_child(|child| sub_collect_unique(child, seen_set, node_map, false));
  if !root && node.pure() && !node.is_prim() {
    let key = node.key().to_owned();
    node_map.entry(key.clone()).or_insert_with(|| node.clone());
    seen_set.insert(key);
  }
}

/// Subtracts the use count of every descendant.
fn desc_subtract(node: &Node, delta: i32, count_map: &mut HashMap<String, i32>) {
  node.visit_child(|child| {
    if child.is_prim() {
      return;
    }
    if let Some(count) = count_map.get_mut(child.key()) {
      *count -= delta;
    }
    desc_subtract(child, delta, count_map);
  });
}

/// Picks repeated sub-expressions and names them.
pub(super) fn shared_select(
  count_map: &mut HashMap<String, i32>,
  node_map: &HashMap<String, Node>,
  used_set: &mut HashSet<String>,
) -> (SharedLi, SharedMap) {
  let mut cand_li = count_map
    .iter()
    .filter(|(_, count)| **count >= 2)
    .map(|(key, _)| key.clone())
    .collect::<Vec<_>>();
  cand_li.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
  let mut picked_li = Vec::new();
  for key in cand_li {
    let count = *count_map.get(&key).unwrap_or(&0);
    if count < 2 {
      continue;
    }
    let Some(node) = node_map.get(&key).cloned() else {
      continue;
    };
    picked_li.push((key.clone(), node.clone()));
    desc_subtract(&node, count - 1, count_map);
  }
  picked_li.sort_by(|(a, _), (b, _)| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
  let mut shared_li = Vec::with_capacity(picked_li.len());
  let mut shared_map = HashMap::new();
  for (key, node) in picked_li {
    let name = helper_name_pick(node.slug(), used_set);
    shared_map.insert(key, name.clone());
    shared_li.push((name, node));
  }
  (shared_li, shared_map)
}

/// Picks a unique helper name.
fn helper_name_pick(slug: &str, used_set: &mut HashSet<String>) -> String {
  let mut base: String = slug
    .chars()
    .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
    .take(32)
    .collect();
  if base.is_empty() {
    base.push_str("sub");
  }
  if !base.starts_with(|c: char| c.is_ascii_lowercase()) {
    base.insert(0, 'c');
  }
  let mut name = base.clone();
  let mut idx = 2;
  while used_set.contains(&name) {
    name = format!("{base}_{idx}");
    idx += 1;
  }
  used_set.insert(name.clone());
  name
}

/// Mutable state of one render pass.
pub(super) struct Render<'a> {
  /// Combinators used by the file.
  pub codec_set: &'a mut HashSet<String>,
  /// Optional local alias overrides for imported combinators.
  pub codec_alias_map: &'a HashMap<String, String>,
  /// Shared helpers used by the file.
  pub shared_set: &'a mut HashSet<String>,
  /// Reference import identifiers.
  pub ref_map: &'a HashMap<String, String>,
  /// Shared helper names.
  pub shared_map: &'a HashMap<String, String>,
  /// Optional local alias overrides for imported shared helpers.
  pub shared_alias_map: &'a HashMap<String, String>,
}

/// Records combinator usage and returns its local identifier.
fn comb_name(state: &mut Render<'_>, raw: &str) -> String {
  state.codec_set.insert(raw.to_owned());
  state
    .codec_alias_map
    .get(raw)
    .cloned()
    .unwrap_or_else(|| raw.to_owned())
}

/// Renders one node.
pub(super) fn node_render(
  node: &Node,
  state: &mut Render<'_>,
  inline: bool,
  top_indent: &str,
) -> String {
  if !inline && let Some(name) = state.shared_map.get(node.key()) {
    state.shared_set.insert(name.clone());
    return state
      .shared_alias_map
      .get(name)
      .cloned()
      .unwrap_or_else(|| name.clone());
  }
  match node {
    Node::Prim(id) => comb_name(state, prim_name(*id)),
    Node::Ref { inst, .. } => state
      .ref_map
      .get(inst)
      .cloned()
      .expect("every reference node is bound"),
    Node::Call {
      fn_id, child_li, ..
    } => {
      let fn_name = comb_name(state, fn_id);
      let inner = child_li
        .iter()
        .map(|c| node_render(c, state, false, ""))
        .collect::<Vec<_>>()
        .join(", ");
      format!("{fn_name}({inner})")
    }
    Node::Arr { inner, len, .. } => {
      let fn_name = comb_name(state, "arr");
      let inner = node_render(inner, state, false, "");
      format!("{fn_name}({inner}, {len})")
    }
    Node::Tuple { child_li, .. } => {
      let fn_name = comb_name(state, "tuple");
      let inner = child_li
        .iter()
        .map(|c| node_render(c, state, false, ""))
        .collect::<Vec<_>>()
        .join(", ");
      format!("{fn_name}([{inner}])")
    }
    Node::Def {
      fn_id,
      val,
      is_fn,
      inner,
      ..
    } => {
      let fn_name = comb_name(state, fn_id);
      let inner = node_render(inner, state, false, "");
      if *is_fn {
        format!("{fn_name}({inner}, /*#__NO_SIDE_EFFECTS__*/ () => {val})")
      } else {
        format!("{fn_name}({inner}, {val})")
      }
    }
    Node::Struct { field_li, .. } => {
      let fn_name = comb_name(state, "struct");
      if field_li.is_empty() {
        return format!("{fn_name}([])");
      }
      let inner_indent = format!("{top_indent}  ");
      let line_li = field_li
        .iter()
        .enumerate()
        .map(|(idx, field)| {
          format!(
            "{inner_indent}{}{}",
            idx_comment(idx, field.name.as_deref()),
            node_render(&field.node, state, false, "")
          )
        })
        .collect::<Vec<_>>();
      format!("{fn_name}([\n{}\n{top_indent}])", line_li.join(",\n"))
    }
    Node::Enum {
      var_li, is_unit, ..
    } => {
      if *is_unit {
        let fn_name = comb_name(state, "enu");
        return format!("{fn_name}({})", var_li.len());
      }
      let fn_name = comb_name(state, "enuVal");
      let inner_indent = format!("{top_indent}  ");
      let line_li = var_li
        .iter()
        .enumerate()
        .map(|(idx, var)| {
          let comment = idx_comment(idx, var.name.as_deref());
          if var.node_li.is_empty() {
            format!("{inner_indent}{comment}")
          } else {
            let item_li = var
              .node_li
              .iter()
              .map(|n| node_render(n, state, false, ""))
              .collect::<Vec<_>>()
              .join(", ");
            format!("{inner_indent}{comment}[{item_li}]")
          }
        })
        .collect::<Vec<_>>();
      let trail = if var_li.last().is_some_and(|v| v.node_li.is_empty()) {
        ","
      } else {
        ""
      };
      format!(
        "{fn_name}([\n{}{trail}\n{top_indent}])",
        line_li.join(",\n")
      )
    }
  }
}

/// Renders the `/* idx name */` prefix.
fn idx_comment(idx: usize, name: Option<&str>) -> String {
  match name {
    Some(name) => format!("/* {idx} {name} */ "),
    None => String::new(),
  }
}

/// Collects reference keys of one node.
pub(super) fn ref_collect(node: &Node, out_set: &mut HashSet<String>) {
  if let Node::Ref { inst, .. } = node {
    out_set.insert(inst.clone());
  }
  node.visit_child(|child| ref_collect(child, out_set));
}

/// Binds canonical referenced instances to non-colliding import identifiers.
pub(super) fn ref_bind_build(
  db: &SchemaDb,
  alias_of: &[Option<usize>],
  node: &Node,
  used_set: &HashSet<String>,
) -> RefBind {
  let mut raw_ref_set = HashSet::new();
  ref_collect(node, &mut raw_ref_set);
  let mut canon_key_map: HashMap<usize, Vec<String>> = HashMap::new();
  for inst in raw_ref_set {
    let raw_idx = db
      .inst_of_key(&inst)
      .expect("every reference instance exists");
    let canon_idx = alias_of[raw_idx].unwrap_or(raw_idx);
    canon_key_map.entry(canon_idx).or_default().push(inst);
  }
  let mut canon_idx_li = canon_key_map.keys().copied().collect::<Vec<_>>();
  canon_idx_li.sort_by(|&a, &b| {
    let ia = &db.inst_li[a];
    let ib = &db.inst_li[b];
    ia.path_li
      .cmp(&ib.path_li)
      .then_with(|| ia.name.cmp(&ib.name))
  });
  let mut taken = used_set.clone();
  let mut ref_map = HashMap::new();
  let mut ref_entry_li = Vec::with_capacity(canon_idx_li.len());
  for canon_idx in canon_idx_li {
    let raw_id = js_ident(&db.inst_li[canon_idx].name);
    let id = if taken.contains(&raw_id)
      || !raw_id.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
    {
      let mut name = format!("_ref_{raw_id}");
      let mut idx = 2;
      while taken.contains(&name) {
        name = format!("_ref_{raw_id}_{idx}");
        idx += 1;
      }
      taken.insert(name.clone());
      name
    } else {
      taken.insert(raw_id.clone());
      raw_id
    };
    if let Some(raw_key_li) = canon_key_map.get(&canon_idx) {
      for raw_key in raw_key_li {
        ref_map.insert(raw_key.clone(), id.clone());
      }
    }
    ref_entry_li.push((id, canon_idx));
  }
  (ref_map, ref_entry_li)
}
