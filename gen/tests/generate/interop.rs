//! Byte-level interop between generated JS codecs and Rust `icode`.

use std::{
  fs,
  path::{Path, PathBuf},
};

use higen::{Config, generate};
use icode::{Decode, Encode};

use crate::common::{Capture, func_id, read, route_pkg, run_proc, temp_dir, write, write_pkg};

/// Wire mirror of the generated `Item`.
#[derive(Debug, PartialEq, Encode, Decode, Default)]
struct Item {
  id: u32,
  name: String,
  tag_li: Vec<String>,
  #[icode(default = 8080)]
  port: u16,
  #[icode(skip)]
  cache: u64,
}

/// Old payload without the defaulted tail field.
#[derive(Debug, PartialEq, Encode)]
struct ItemV1 {
  id: u32,
  name: String,
  tag_li: Vec<String>,
}

/// Wire mirror of the generated `Kind`.
#[derive(Debug, PartialEq, Encode, Decode)]
enum Kind {
  Unit,
  Num(u32),
  Named { text: String, ok: bool },
}

/// Wire mirror of the generated `Wrap<T>`.
#[derive(Debug, PartialEq, Encode, Decode)]
struct Wrap<T> {
  item_li: Vec<T>,
  total: u32,
}

/// Wire mirror of the generated `__RouteKindArgs`.
#[derive(Debug, PartialEq, Decode)]
struct KindArgs {
  k: Kind,
  w: Wrap<Kind>,
}

/// Wire mirror of the generated `__RouteEchoArgs`.
#[derive(Debug, PartialEq, Decode)]
struct EchoArgs<'a> {
  body: Vec<u8>,
  tag: &'a str,
  #[icode(default)]
  tail: Option<u32>,
}

/// Old echo payload without the optional tail.
#[derive(Debug, PartialEq, Encode)]
struct EchoV1<'a> {
  body: Vec<u8>,
  tag: &'a str,
}

fn shared_models_src() -> &'static str {
  r#"use icode::{Decode, Encode};

/// One item.
#[derive(Encode, Decode, Default)]
pub struct Item {
  /// Item id.
  pub id: u32,
  /// Item name.
  pub name: String,
  /// Item tags.
  pub tag_li: Vec<String>,
  /// Item port, added later.
  #[icode(default = 8080)]
  pub port: u16,
  /// Local-only cache.
  #[icode(skip)]
  pub cache: u64,
}

/// One kind.
#[derive(Encode, Decode)]
pub enum Kind {
  /// Nothing.
  Unit,
  /// One number.
  Num(u32),
  /// Named data.
  Named {
    /// Text body.
    text: String,
    /// Flag.
    ok: bool,
  },
}

/// Page of items.
#[derive(Encode, Decode)]
pub struct Wrap<T> {
  pub item_li: Vec<T>,
  pub total: u32,
}
"#
}

fn route_src() -> &'static str {
  r#"use crate::model::{Item, Kind, Wrap};

pub async fn item(v: Item) -> hix::Result<Item> {
  Ok(v)
}

pub async fn kind(k: Kind, w: Wrap<Kind>) -> hix::Result<Wrap<Kind>> {
  let _ = k;
  Ok(w)
}

pub async fn echo(body: &[u8], tag: &str, tail: Option<u32>) -> hix::Result<()> {
  let _ = (body, tag, tail);
  Ok(())
}
"#
}

fn other_src() -> &'static str {
  r#"use crate::model::{Item, Kind, Wrap};

pub async fn mirror(v: Item, k: Kind, w: Wrap<Kind>) -> hix::Result<(Item, Wrap<Kind>)> {
  let _ = k;
  Ok((v, w))
}
"#
}

/// Generates browser modules backed by the installed codecs and a per-test runtime.
fn generate_js(root: &Path) -> PathBuf {
  let icode = Path::new(env!("CARGO_MANIFEST_DIR")).join("../node_modules/@i18n.site/icode");
  assert!(
    icode.is_dir(),
    "missing {} (run bun i in repo root)",
    icode.display()
  );
  let mut cfg = Config::new(root.join("src/api"), root.join("out/rs"), root.join("js"));
  cfg.icode_pkg = icode.to_string_lossy().into_owned();
  generate(&cfg).expect("generate");
  write(
    root,
    "js/hix/_.js",
    r#"export const rec_li = [],
  req = async (...arg_li) => {
    rec_li.push(['req', ...arg_li])
  },
  stream = (...arg_li) => {
    rec_li.push(['stream', ...arg_li])
    return (async function* () {})()
  }
"#,
  );
  icode
}

fn q(path: impl AsRef<Path>) -> String {
  format!("'{}'", path.as_ref().display())
}

/// Require both a successful exit and execution through the last assertion.
fn run_bun(dir: &Path, mut script: String) {
  script.push_str("\nconsole.log('higen-check-complete')\n");
  write(dir, "check.mjs", &script);
  let path = dir.join("check.mjs");
  let stdout = run_proc(
    Path::new("bun"),
    &[&path.to_string_lossy()],
    None,
    Capture::Stdout,
  )
  .ok("bun interop");
  assert!(
    stdout.lines().any(|line| line == "higen-check-complete"),
    "bun exited early: {stdout}"
  );
}

#[test]
fn generated_js_matches_rust_icode_bytes() {
  let tmp = temp_dir("interop");
  let root = &tmp.path;
  write_pkg(root, "interop_demo");
  write(root, "src/lib.rs", "pub mod api;\npub mod model;\n");
  write(root, "src/model.rs", shared_models_src());
  write(root, "src/api/mod.rs", "pub mod other;\npub mod route;\n");
  write(root, "src/api/route.rs", route_src());
  write(root, "src/api/other.rs", other_src());
  generate_js(root);

  // Types shared across `route` and `other` sink automatically under `js/api.hix/model/`.
  let model = root.join("js/api.hix/model");
  let item = Item {
    id: 7,
    name: "bob".to_owned(),
    tag_li: vec!["a".to_owned(), "b".to_owned()],
    port: 9000,
    cache: 42,
  };
  let kind = Kind::Named {
    text: "hey".to_owned(),
    ok: true,
  };
  let wrap = Wrap {
    item_li: vec![Kind::Unit, Kind::Num(5)],
    total: 2,
  };
  let v1 = ItemV1 {
    id: 7,
    name: "bob".to_owned(),
    tag_li: vec!["a".to_owned(), "b".to_owned()],
  };
  let echo_v1 = EchoV1 {
    body: vec![1, 2, 3],
    tag: "tag",
  };
  fs::write(root.join("rs_item.bin"), icode::encode(&item)).expect("write item");
  fs::write(root.join("rs_kind.bin"), icode::encode(&kind)).expect("write kind");
  fs::write(root.join("rs_wrap.bin"), icode::encode(&wrap)).expect("write wrap");
  fs::write(root.join("rs_item_v1.bin"), icode::encode(&v1)).expect("write v1");
  let old_echo = icode::encode(&echo_v1);

  let shared_js = |name: &str| q(model.join(name));
  let route_js = q(root.join("js/Route.hix/api.js"));
  let text = format!(
    r#"import {{ readFileSync, writeFileSync }} from 'node:fs'
import ItemE from {item_e}
import ItemD from {item_d}
import KindE from {kind_e}
import KindD from {kind_d}
import WrapE from {wrap_e}
import WrapD from {wrap_d}
import {{ ITEM_ID, ITEM_NAME, ITEM_PORT, ITEM_TAG_LI }} from {item_c}
import {{ KIND_NAMED, KIND_NUM, KIND_UNIT }} from {kind_c}
import {{ rec_li }} from {hix_js}
import {{ kind as callKind, echo as callEcho }} from {route_js}

const read = (name) => new Uint8Array(readFileSync({root} + '/' + name))
const eq = (a, b) => Buffer.from(a).equals(Buffer.from(b))
const fail = (msg) => {{ throw new Error(msg) }}

if (ITEM_ID !== 0 || ITEM_NAME !== 1 || ITEM_TAG_LI !== 2 || ITEM_PORT !== 3) fail('index constants')
if (KIND_UNIT !== 0 || KIND_NUM !== 1 || KIND_NAMED !== 2) fail('enum constants')

const item_bytes = read('rs_item.bin')
const item_val = ItemD(item_bytes)
if (item_val[ITEM_ID] !== 7 || item_val[ITEM_NAME] !== 'bob' || item_val[ITEM_TAG_LI].join(',') !== 'a,b') fail('item decode')
if (item_val[ITEM_PORT] !== 9000) fail('item port')
if (!eq(ItemE(item_val), item_bytes)) fail('item roundtrip')

const old_item = ItemD(read('rs_item_v1.bin'))
if (old_item[ITEM_PORT] !== 8080) fail('item default port')

const kind_bytes = read('rs_kind.bin')
const kind_val = KindD(kind_bytes)
if (kind_val[0] !== KIND_NAMED || kind_val[1] !== 'hey' || kind_val[2] !== true) fail('kind decode')
if (!eq(KindE(kind_val), kind_bytes)) fail('kind roundtrip')

const wrap_bytes = read('rs_wrap.bin')
const wrap_val = WrapD(wrap_bytes)
if (wrap_val[1] !== 2 || wrap_val[0][0][0] !== 0 || wrap_val[0][1][1] !== 5) fail('wrap decode')
if (!eq(WrapE(wrap_val), wrap_bytes)) fail('wrap roundtrip')

await callKind(kind_val, wrap_val)
await callEcho(new Uint8Array([1, 2, 3]), 'tag')
if (rec_li.length !== 2) fail('call count ' + rec_li.length)

writeFileSync({root} + '/js_item.bin', ItemE([7, 'bob', ['a', 'b'], 9000]))
writeFileSync({root} + '/js_kind.bin', KindE([KIND_NAMED, 'hey', true]))
writeFileSync({root} + '/js_wrap.bin', WrapE([[ [0], [1, 5] ], 2]))
writeFileSync({root} + '/js_args.bin', rec_li[0][3])
writeFileSync({root} + '/js_echo.bin', rec_li[1][3])
"#,
    item_e = shared_js("ItemE.js"),
    item_d = shared_js("ItemD.js"),
    kind_e = shared_js("KindE.js"),
    kind_d = shared_js("KindD.js"),
    wrap_e = shared_js("Wrap_KindE.js"),
    wrap_d = shared_js("Wrap_KindD.js"),
    item_c = shared_js("Item.js"),
    kind_c = shared_js("Kind.js"),
    hix_js = q(root.join("js/hix/_.js")),
    route_js = route_js,
    root = q(root),
  );
  run_bun(root, text);

  let js_item: Item =
    icode::decode(&fs::read(root.join("js_item.bin")).expect("js item")).expect("decode js item");
  assert_eq!(js_item.id, item.id);
  assert_eq!(js_item.name, item.name);
  assert_eq!(js_item.tag_li, item.tag_li);
  assert_eq!(js_item.port, item.port);
  assert_eq!(js_item.cache, 0, "skipped fields stay at their default");
  let js_kind: Kind =
    icode::decode(&fs::read(root.join("js_kind.bin")).expect("js kind")).expect("decode js kind");
  assert_eq!(js_kind, kind);
  let js_wrap: Wrap<Kind> =
    icode::decode(&fs::read(root.join("js_wrap.bin")).expect("js wrap")).expect("decode js wrap");
  assert_eq!(js_wrap, wrap);
  let js_args: KindArgs =
    icode::decode(&fs::read(root.join("js_args.bin")).expect("js args")).expect("decode js args");
  assert_eq!(js_args, KindArgs { k: kind, w: wrap });
  let echo_raw = fs::read(root.join("js_echo.bin")).expect("js echo");
  let js_echo: EchoArgs = icode::decode(&echo_raw).expect("decode js echo");
  assert_eq!(
    icode::decode::<EchoArgs>(&old_echo).expect("legacy echo"),
    js_echo
  );
  assert_eq!(
    js_echo,
    EchoArgs {
      body: vec![1, 2, 3],
      tag: "tag",
      tail: None,
    }
  );

  let item_dts = read(&model, "Item.d.ts");
  assert!(
    item_dts.contains("/** Item id. */ id: number"),
    "{item_dts}"
  );
  assert!(
    item_dts.contains("export declare const ITEM_ID: 0"),
    "{item_dts}"
  );
  let kind_dts = read(&model, "Kind.d.ts");
  assert!(kind_dts.contains("/** One kind. */"), "{kind_dts}");
}

#[test]
fn route_module_calls_the_runtime_with_the_generated_order() {
  let tmp = route_pkg(
    "routejs_demo",
    r#"use icode::{Decode, Encode};
use hix::{Result, StreamTx};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u32,
}

#[derive(Encode, Decode)]
pub struct MyErr {
  pub code: u32,
}

pub async fn empty() -> Result<()> {
  Ok(())
}

pub async fn calc(a: u32, b: String) -> Result<u32> {
  let _ = b;
  Ok(a)
}

pub async fn one(u: User) -> Result<User> {
  Ok(u)
}

pub async fn fail() -> Result<(), MyErr> {
  Ok(())
}

pub async fn stream(_tx: StreamTx<String>, prompt: String) -> Result<(), MyErr> {
  let _ = prompt;
  Ok(())
}

pub async fn stream_unit(_tx: StreamTx<()>, prompt: String) -> Result<(), MyErr> {
  let _ = prompt;
  Ok(())
}
"#,
  );
  let root = &tmp.path;
  let icode = generate_js(root);

  let func_rs = read(root, "out/rs/func.rs");
  let id = |variant: &str| func_id(&func_rs, variant);
  let text = format!(
    r#"import {{ rec_li }} from './hix/_.js'
import {{ USER_ID, MY_ERR_CODE, empty, calc, one, fail as fail_call, stream, streamUnit }} from './Route.hix/api.js'
import {{ struct, u32, str }} from {enc_path}

const ID = {{ empty: {id_empty}, calc: {id_calc}, one: {id_one}, fail: {id_fail}, stream: {id_stream}, stream_unit: {id_stream_unit} }}
const CalcArgsE = struct([u32, str])
const UserE = struct([u32])
const StreamArgsE = struct([str])
const eq = (a, b) => Buffer.from(a).equals(Buffer.from(b))
const fail = (msg) => {{ throw new Error(msg) }}
const opt_li = [[1, new AbortController().signal]]

if (USER_ID !== 0 || MY_ERR_CODE !== 0) fail('inline constants')
await empty(opt_li)
await calc(1, 'x', opt_li)
await one([7], opt_li)
await fail_call(opt_li)
stream('p', opt_li)
streamUnit('p', opt_li)

const [r0, r1, r2, r3, r4, r5] = rec_li
if (rec_li.length !== 6) fail('call count ' + rec_li.length)
if (r0[0] !== 'req' || r0[1] !== 'route' || r0[2] !== ID.empty) fail('empty route/id')
if (r0[3] !== 0) fail('empty payload')
if (r0[4] !== 0 || r0[5] !== 0 || r0[6] !== opt_li) fail('empty decoders/opts')
if (r1[2] !== ID.calc) fail('calc id')
if (!eq(r1[3], CalcArgsE([1, 'x']))) fail('calc arg bytes')
if (typeof r1[4] !== 'function' || r1[5] !== 0) fail('calc decoders')
if (r1[6] !== opt_li) fail('calc opts')
if (r2[2] !== ID.one) fail('one id')
if (!eq(r2[3], UserE([7]))) fail('one arg bytes')
if (typeof r2[4] !== 'function' || r2[5] !== 0) fail('one decoders')
if (r3[2] !== ID.fail || r3[4] !== 0 || typeof r3[5] !== 'function') fail('fail decoders')
if (r3[3] !== 0) fail('fail payload')
if (r4[0] !== 'stream' || r4[2] !== ID.stream) fail('stream route/id')
if (!eq(r4[3], StreamArgsE(['p']))) fail('stream arg bytes')
if (typeof r4[4] !== 'function' || typeof r4[5] !== 'function') fail('stream decoders')
if (r5[2] !== ID.stream_unit || r5[4] !== 0 || typeof r5[5] !== 'function') fail('stream unit item')
"#,
    enc_path = q(icode.join("encode.js")),
    id_empty = id("RouteEmpty"),
    id_calc = id("RouteCalc"),
    id_one = id("RouteOne"),
    id_fail = id("RouteFail"),
    id_stream = id("RouteStream"),
    id_stream_unit = id("RouteStreamUnit"),
  );
  run_bun(&root.join("js"), text);
}
