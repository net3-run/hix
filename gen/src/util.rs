//! Naming, path and text helpers shared by both emitters.

use std::{
  fmt::Write as _,
  fs::{self, File},
  io::{ErrorKind, Read, Write},
  path::Path,
};

use crate::err::{GenErr, GenResult};

/// First line of every generated file.
pub const HEADER: &str = "// DON'T EDIT , GEN BY higen";

/// Words that cannot be a JavaScript binding name.
const RESERVED_LI: &[&str] = &[
  "arguments",
  "async",
  "await",
  "break",
  "case",
  "catch",
  "class",
  "const",
  "continue",
  "debugger",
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

/// TypeScript contextual keywords that cannot be a `type` alias name.
const TS_TYPE_KEYWORD_LI: &[&str] = &[
  "any",
  "bigint",
  "boolean",
  "intrinsic",
  "never",
  "number",
  "object",
  "string",
  "symbol",
  "type",
  "undefined",
  "unknown",
];

/// Strips the `r#` prefix of a raw identifier.
pub fn unraw(name: &str) -> &str {
  name.strip_prefix("r#").unwrap_or(name)
}

/// Converts a snake or kebab name to camelCase.
pub fn camel(name: &str) -> String {
  let name = unraw(name);
  let mut out = String::with_capacity(name.len());
  let mut upper = false;
  let mut seen_alnum = false;
  for ch in name.chars() {
    if ch.is_ascii_alphanumeric() {
      if upper && seen_alnum {
        out.push(ch.to_ascii_uppercase());
      } else {
        out.push(ch);
      }
      upper = false;
      seen_alnum = true;
    } else if !seen_alnum && ch == '_' {
      out.push('_');
    } else {
      upper = true;
    }
  }
  js_ident(&out)
}

/// Converts a snake or kebab name to PascalCase.
pub fn pascal(name: &str) -> String {
  let name = unraw(name);
  let mut out = String::new();
  let mut upper = true;
  for ch in name.chars() {
    if ch.is_ascii_alphanumeric() {
      if upper {
        out.push(ch.to_ascii_uppercase());
        upper = false;
      } else {
        out.push(ch);
      }
    } else {
      upper = true;
    }
  }
  if out.is_empty() {
    out.push('F');
  }
  if out.starts_with(|c: char| c.is_ascii_digit()) {
    out.insert(0, 'F');
  }
  out
}

/// Joins a type name and member name into a flat `UPPER_SNAKE_CASE` constant.
pub fn upper_snake(type_name: &str, member_name: &str) -> String {
  let left = upper_snake_part(type_name);
  let right = upper_snake_part(member_name);
  let mut out = match (left.is_empty(), right.is_empty()) {
    (false, false) => format!("{left}_{right}"),
    (false, true) => left,
    (true, false) => right,
    (true, true) => "K".to_owned(),
  };
  if out.starts_with(|c: char| c.is_ascii_digit()) {
    out.insert_str(0, "K_");
  }
  out
}

/// Converts a single identifier into `UPPER_SNAKE_CASE`.
fn upper_snake_part(text: &str) -> String {
  let mut iter = unraw(text).chars().peekable();
  let mut prev = None::<char>;
  let mut out = String::with_capacity(text.len());
  let mut sep = false;
  while let Some(ch) = iter.next() {
    if !ch.is_ascii_alphanumeric() {
      if !out.is_empty() {
        sep = true;
      }
      prev = Some(ch);
      continue;
    }
    let next_lower = iter.peek().is_some_and(char::is_ascii_lowercase);
    let prev_alnum = prev.is_some_and(|p| p.is_ascii_alphanumeric());
    let prev_lower_or_digit = prev.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit());
    let prev_upper = prev.is_some_and(|p| p.is_ascii_uppercase());
    if ch.is_ascii_uppercase()
      && prev_alnum
      && !out.is_empty()
      && (prev_lower_or_digit || (prev_upper && next_lower))
    {
      sep = true;
    }
    if sep && !out.is_empty() && !out.ends_with('_') {
      out.push('_');
    }
    sep = false;
    out.push(ch.to_ascii_uppercase());
    prev = Some(ch);
  }
  out
}

/// Makes a valid non-reserved TypeScript type alias identifier.
pub fn ts_ident(name: &str) -> String {
  let mut out = js_ident(name);
  if TS_TYPE_KEYWORD_LI.contains(&out.as_str()) {
    out.insert_str(0, "type_");
  }
  out
}

/// Makes a valid non-reserved JavaScript identifier.
pub fn js_ident(name: &str) -> String {
  let name = unraw(name);
  let mut out: String = name
    .chars()
    .map(|ch| {
      if ch.is_ascii_alphanumeric() || ch == '_' || ch == '$' {
        ch
      } else {
        '_'
      }
    })
    .collect();
  if out.is_empty() {
    out.push_str("arg");
  }
  if out.starts_with(|c: char| c.is_ascii_digit()) {
    out.insert(0, '_');
  }
  if RESERVED_LI.contains(&out.as_str()) {
    out.insert_str(0, "arg_");
  }
  out
}

/// Escapes one string as a single-quoted JavaScript literal.
pub fn js_str(text: &str) -> String {
  let mut out = String::with_capacity(text.len() + 2);
  out.push('\'');
  for ch in text.chars() {
    match ch {
      '\'' => out.push_str("\\'"),
      '\\' => out.push_str("\\\\"),
      '\n' => out.push_str("\\n"),
      '\r' => out.push_str("\\r"),
      '\t' => out.push_str("\\t"),
      ch if ch.is_control() => out.push_str(&format!("\\u{{{:x}}}", ch as u32)),
      ch => out.push(ch),
    }
  }
  out.push('\'');
  out
}

/// Collects trimmed, comment-safe lines from a Rust doc string.
fn clean_doc_line_li(doc: &str) -> Vec<String> {
  doc
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty())
    .map(|line| line.replace("*/", "*\\/"))
    .collect()
}

/// Renders Rust doc comments as a JSDoc block, or the empty string.
pub fn js_doc(doc: &str, indent: &str) -> String {
  let line_li = clean_doc_line_li(doc);
  if line_li.is_empty() {
    return String::new();
  }
  if line_li.len() == 1 {
    return format!("{indent}/** {} */\n", line_li[0]);
  }
  let mut out = format!("{indent}/**\n");
  for line in line_li {
    let _ = writeln!(out, "{indent} * {line}");
  }
  let _ = writeln!(out, "{indent} */");
  out
}

/// Renders an inline JSDoc block used inside a tuple or object.
pub fn js_doc_inline(doc: &str) -> String {
  let line_li = clean_doc_line_li(doc);
  if line_li.is_empty() {
    return String::new();
  }
  format!("/** {} */ ", line_li.join(" "))
}

/// Computes a POSIX relative import path from `from_dir_li` to `file` under `to_dir_li`.
pub fn rel_import<'a>(
  from_dir_li: &[String],
  to_dir_li: impl IntoIterator<Item = &'a str>,
  file: &str,
) -> String {
  let mut to_iter = to_dir_li.into_iter();
  let mut common = 0usize;
  let mut first_diff = None;
  for (from, to) in from_dir_li.iter().zip(&mut to_iter) {
    if from == to {
      common += 1;
    } else {
      first_diff = Some(to);
      break;
    }
  }
  let mut out = String::new();
  let up = from_dir_li.len() - common;
  if up == 0 {
    out.push_str("./");
  } else {
    for _ in 0..up {
      out.push_str("../");
    }
  }
  if let Some(seg) = first_diff {
    out.push_str(seg);
    out.push('/');
  }
  for seg in to_iter {
    out.push_str(seg);
    out.push('/');
  }
  out.push_str(file);
  out
}

/// Writes one generated file, creating its parent directory.
pub fn write_out(path: &Path, text: &str) -> GenResult<()> {
  if let Some(dir) = path.parent() {
    fs::create_dir_all(dir).map_err(|e| GenErr::path(dir, e))?;
  }
  let mut file = File::create(path).map_err(|e| GenErr::path(path, e))?;
  file
    .write_all(text.as_bytes())
    .map_err(|e| GenErr::path(path, e))?;
  Ok(())
}

/// Whether `path` exists as a file whose first line is [`HEADER`].
pub fn is_generated_file(path: &Path) -> GenResult<bool> {
  let mut file = match File::open(path) {
    Ok(file) => file,
    Err(err) if err.kind() == ErrorKind::NotFound => return Ok(false),
    Err(err) => return Err(GenErr::path(path, err)),
  };
  let mut buf = [0u8; HEADER.len() + 2];
  let mut filled = 0;
  while filled < buf.len() {
    match file.read(&mut buf[filled..]) {
      Ok(0) => break,
      Ok(n) => filled += n,
      Err(err) => return Err(GenErr::path(path, err)),
    }
  }
  let head = &buf[..filled];
  let first = head.split(|&b| b == b'\n').next().unwrap_or(head);
  let trimmed = first.strip_suffix(b"\r").unwrap_or(first);
  Ok(trimmed == HEADER.as_bytes())
}

/// Replaces characters that cannot appear in a file name.
pub fn file_seg(text: &str) -> String {
  let out: String = text
    .chars()
    .map(|ch| {
      if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
        ch
      } else {
        '_'
      }
    })
    .collect();
  if out.is_empty() { "_".to_owned() } else { out }
}

/// Stable short hash of a text.
pub fn short_hash(text: &str) -> String {
  format!("{:08x}", ihash::hash32(text.as_bytes()))
}
