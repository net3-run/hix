//! Bounded readable formatting and `log` emitters for RPC calls and stream frames.

use core::{
  fmt::{Debug, Display, Formatter, Result as FmtResult, Write},
  net::IpAddr,
  str::from_utf8_unchecked,
  time::Duration,
};
use std::{borrow::Cow, rc::Rc};

use hio_srv_mw::DurFmt;
use itoa::Buffer as ItoaBuf;
use log::{
  Level, Record,
  kv::{Error as KvError, Key, Source, Value, VisitSource},
  log_enabled, logger,
};

use crate::state::State;

/// Default log target when a handler does not provide [`FuncMeta`].
pub const CALL_TARGET: &str = "hix::call";
/// Default byte budget of formatted arguments or a single stream item.
pub const DEFAULT_LOG_ARG_MAX: usize = 512;
/// Replacement marker written for sensitive parameter or field values.
pub const REDACTED: &str = "***";
/// Maximum number of container items printed before summarizing the remainder.
const DEFAULT_SEQ_LIMIT: usize = 8;
/// Maximum source bytes of a single string printed before summarizing the remainder.
const DEFAULT_STR_LIMIT: usize = 128;

/// Controls when RPC call arguments are formatted into logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogArg {
  /// Formats arguments whenever the call log level is enabled.
  #[default]
  Always,
  /// Skips argument formatting on fast successful calls; re-decodes and formats
  /// only when the call errors, times out, aborts or exceeds the slow threshold.
  OnErrorOrSlow,
  /// Never formats request arguments.
  Never,
}

/// Static source metadata attached to one RPC function by code generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FuncMeta {
  /// Qualified function name such as `"todo::add"`.
  pub name: &'static str,
  /// Log target such as `"hix::todo"`.
  pub target: &'static str,
  /// Package-relative source file path when known.
  pub file: Option<&'static str>,
  /// 1-based source line number when known.
  pub line: Option<u32>,
  /// Whether the function returns a server stream via `StreamTx`.
  pub is_stream: bool,
}

impl FuncMeta {
  /// Fallback metadata built from a numeric `func_id`.
  pub(crate) fn fallback(is_stream: bool) -> Self {
    Self {
      name: "rpc",
      target: CALL_TARGET,
      file: None,
      line: None,
      is_stream,
    }
  }
}

/// Borrowed string view accepted by [`ArgBuf::str_val`].
pub trait LogStr {
  /// Returns the inner string slice.
  fn as_log_str(&self) -> &str;
}

impl LogStr for str {
  #[inline]
  fn as_log_str(&self) -> &str {
    self
  }
}

impl LogStr for String {
  #[inline]
  fn as_log_str(&self) -> &str {
    self.as_str()
  }
}

impl LogStr for Cow<'_, str> {
  #[inline]
  fn as_log_str(&self) -> &str {
    self.as_ref()
  }
}

impl LogStr for Box<str> {
  #[inline]
  fn as_log_str(&self) -> &str {
    self.as_ref()
  }
}

impl LogStr for Box<String> {
  #[inline]
  fn as_log_str(&self) -> &str {
    self.as_str()
  }
}

impl LogStr for Rc<str> {
  #[inline]
  fn as_log_str(&self) -> &str {
    self.as_ref()
  }
}

impl LogStr for Rc<String> {
  #[inline]
  fn as_log_str(&self) -> &str {
    self.as_str()
  }
}

impl<T: LogStr + ?Sized> LogStr for &T {
  #[inline]
  fn as_log_str(&self) -> &str {
    (**self).as_log_str()
  }
}

/// Borrowed byte slice accepted by [`ArgBuf::byte_val`].
pub trait LogByte {
  /// Returns the inner byte slice.
  fn as_log_byte(&self) -> &[u8];
}

impl LogByte for [u8] {
  #[inline]
  fn as_log_byte(&self) -> &[u8] {
    self
  }
}

impl LogByte for Vec<u8> {
  #[inline]
  fn as_log_byte(&self) -> &[u8] {
    self.as_slice()
  }
}

impl LogByte for Box<[u8]> {
  #[inline]
  fn as_log_byte(&self) -> &[u8] {
    self.as_ref()
  }
}

impl LogByte for Rc<[u8]> {
  #[inline]
  fn as_log_byte(&self) -> &[u8] {
    self.as_ref()
  }
}

impl<T: LogByte + ?Sized> LogByte for &T {
  #[inline]
  fn as_log_byte(&self) -> &[u8] {
    (**self).as_log_byte()
  }
}

/// Bounded UTF-8 formatter for RPC arguments, errors and stream items.
///
/// Once the byte budget `max` is reached, a single `"..."` marker is appended
/// and subsequent writes become no-ops in O(1) time.
pub struct ArgBuf {
  /// Accumulated formatted text.
  buf: String,
  /// Maximum prefix bytes kept before appending `"..."`.
  max: usize,
  /// Whether the budget already overflowed.
  truncated: bool,
}

impl ArgBuf {
  /// Creates an empty formatter with byte budget `max`.
  #[inline]
  pub fn new(max: usize) -> Self {
    Self {
      buf: String::with_capacity(max.min(256)),
      max,
      truncated: false,
    }
  }

  /// Whether the byte budget already overflowed.
  #[inline]
  pub const fn is_truncated(&self) -> bool {
    self.truncated
  }

  /// Finishes and returns the formatted text.
  #[inline]
  pub fn finish(self) -> String {
    self.buf
  }

  /// Starts a comma-separated field or item scope.
  #[inline]
  pub fn scope(&mut self) -> FieldScope<'_> {
    FieldScope {
      buf: self,
      first: true,
    }
  }

  /// Appends raw text, truncating cleanly on a UTF-8 boundary past `max`.
  pub fn raw(&mut self, s: &str) {
    if self.truncated || s.is_empty() {
      return;
    }
    if self.max == 0 {
      self.truncated = true;
      return;
    }
    let avail = self.max.saturating_sub(self.buf.len());
    if s.len() <= avail {
      self.buf.push_str(s);
      return;
    }
    let end = s.floor_char_boundary(avail);
    self.buf.push_str(&s[..end]);
    self.buf.push_str("...");
    self.truncated = true;
  }

  /// Writes the redaction marker [`REDACTED`].
  #[inline]
  pub fn redacted(&mut self) {
    self.raw(REDACTED);
  }

  /// Formats a string value with quotes, escaping and per-string truncation.
  pub fn str_val(&mut self, val: &(impl LogStr + ?Sized)) {
    if self.truncated {
      return;
    }
    let s = val.as_log_str();
    self.raw("\"");
    if self.truncated {
      return;
    }
    let show_len = if s.len() > DEFAULT_STR_LIMIT {
      s.floor_char_boundary(DEFAULT_STR_LIMIT)
    } else {
      s.len()
    };
    let mut start = 0usize;
    for (idx, byte) in s[..show_len].bytes().enumerate() {
      if self.truncated {
        return;
      }
      let esc = match byte {
        b'"' => "\\\"",
        b'\\' => "\\\\",
        b'\n' => "\\n",
        b'\r' => "\\r",
        b'\t' => "\\t",
        0..=0x1f | 0x7f => {
          if idx > start {
            self.raw(&s[start..idx]);
          }
          let mut hex = [b'\\', b'x', 0, 0];
          let hi = byte >> 4;
          let lo = byte & 0x0f;
          hex[2] = if hi < 10 { b'0' + hi } else { b'a' + (hi - 10) };
          hex[3] = if lo < 10 { b'0' + lo } else { b'a' + (lo - 10) };
          // SAFETY: `hex` holds only ASCII bytes (`\`, `x`, and hex digits).
          let esc = unsafe { from_utf8_unchecked(&hex) };
          self.raw(esc);
          start = idx + 1;
          continue;
        }
        _ => continue,
      };
      if idx > start {
        self.raw(&s[start..idx]);
      }
      self.raw(esc);
      start = idx + 1;
    }
    if start < show_len {
      self.raw(&s[start..show_len]);
    }
    if show_len < s.len() {
      let rem = s.len() - show_len;
      let mut num = ItoaBuf::new();
      self.raw("...(+");
      self.raw(num.format(rem));
      self.raw("B)");
    }
    self.raw("\"");
  }

  /// Formats a byte buffer as `<bytes:N>` without dumping raw bytes.
  #[inline]
  pub fn byte_val(&mut self, val: &(impl LogByte + ?Sized)) {
    self.byte_len(val.as_log_byte().len());
  }

  /// Formats a raw byte length as `<bytes:N>`.
  #[inline]
  pub fn byte_len(&mut self, len: usize) {
    if self.truncated {
      return;
    }
    let mut num = ItoaBuf::new();
    self.raw("<bytes:");
    self.raw(num.format(len));
    self.raw(">");
  }

  /// Formats a value using its [`Display`] implementation.
  #[inline]
  pub fn display_val<T: Display + ?Sized>(&mut self, val: &T) {
    if !self.truncated {
      let _ = write!(self, "{val}");
    }
  }

  /// Formats a value using its [`Debug`] implementation.
  #[inline]
  pub fn debug_val<T: Debug + ?Sized>(&mut self, val: &T) {
    if !self.truncated {
      let _ = write!(self, "{val:?}");
    }
  }

  /// Formats an `Option<T>`.
  pub fn opt_val<T>(&mut self, val: Option<T>, f: impl FnOnce(&mut Self, T)) {
    if self.truncated {
      return;
    }
    match val {
      Some(inner) => f(self, inner),
      None => self.raw("None"),
    }
  }

  /// Formats a named struct `Name{field=val, ...}`.
  pub fn struct_val(&mut self, name: &str, f: impl FnOnce(&mut FieldScope<'_>)) {
    if self.truncated {
      return;
    }
    self.raw(name);
    self.raw("{");
    if self.truncated {
      return;
    }
    let mut scope = self.scope();
    f(&mut scope);
    self.raw("}");
  }

  /// Formats a tuple or tuple-struct `Name(v0, v1)`.
  pub fn tuple_val(&mut self, prefix: &str, f: impl FnOnce(&mut FieldScope<'_>)) {
    if self.truncated {
      return;
    }
    self.raw(prefix);
    self.raw("(");
    if self.truncated {
      return;
    }
    let mut scope = self.scope();
    f(&mut scope);
    self.raw(")");
  }

  /// Formats a bounded sequence `[item0, item1, ...(+rem)]`.
  pub fn seq_val<T>(
    &mut self,
    iter: impl ExactSizeIterator<Item = T>,
    mut f: impl FnMut(&mut Self, T),
  ) {
    if self.truncated {
      return;
    }
    let total = iter.len();
    self.raw("[");
    if self.truncated {
      return;
    }
    let mut shown = 0usize;
    {
      let mut scope = self.scope();
      for item in iter.take(DEFAULT_SEQ_LIMIT) {
        shown += 1;
        scope.item(|buf| f(buf, item));
        if scope.buf.is_truncated() {
          break;
        }
      }
    }
    if total > shown && !self.truncated {
      let mut num = ItoaBuf::new();
      self.raw(", ...(+");
      self.raw(num.format(total - shown));
      self.raw(")");
    }
    self.raw("]");
  }

  /// Formats a bounded map `{k0: v0, k1: v1, ...(+rem)}`.
  pub fn map_val<K, V>(
    &mut self,
    iter: impl ExactSizeIterator<Item = (K, V)>,
    mut fk: impl FnMut(&mut Self, K),
    mut fv: impl FnMut(&mut Self, V),
  ) {
    if self.truncated {
      return;
    }
    let total = iter.len();
    self.raw("{");
    if self.truncated {
      return;
    }
    let mut shown = 0usize;
    {
      let mut scope = self.scope();
      for (key, val) in iter.take(DEFAULT_SEQ_LIMIT) {
        shown += 1;
        scope.kv(|buf| fk(buf, key), |buf| fv(buf, val));
        if scope.buf.is_truncated() {
          break;
        }
      }
    }
    if total > shown && !self.truncated {
      let mut num = ItoaBuf::new();
      self.raw(", ...(+");
      self.raw(num.format(total - shown));
      self.raw(")");
    }
    self.raw("}");
  }
}

impl Write for ArgBuf {
  #[inline]
  fn write_str(&mut self, s: &str) -> FmtResult {
    self.raw(s);
    Ok(())
  }
}

/// Scoped comma separator inside [`ArgBuf`].
///
/// Using a dedicated stack scope keeps nested structs, tuples and lists from
/// disturbing outer comma state.
pub struct FieldScope<'a> {
  /// Target buffer.
  buf: &'a mut ArgBuf,
  /// Whether no element was written into this scope yet.
  first: bool,
}

impl FieldScope<'_> {
  /// Writes one unnamed item.
  #[inline]
  pub fn item(&mut self, f: impl FnOnce(&mut ArgBuf)) {
    if self.buf.is_truncated() {
      return;
    }
    if !self.first {
      self.buf.raw(", ");
    }
    self.first = false;
    f(self.buf);
  }

  /// Writes one named field `name=val`.
  #[inline]
  pub fn field(&mut self, name: &str, f: impl FnOnce(&mut ArgBuf)) {
    self.item(|buf| {
      buf.raw(name);
      buf.raw("=");
      f(buf);
    });
  }

  /// Writes one redacted field `name=***`.
  #[inline]
  pub fn redacted(&mut self, name: &str) {
    self.item(|buf| {
      buf.raw(name);
      buf.raw("=");
      buf.redacted();
    });
  }

  /// Writes one map entry `key: val`.
  #[inline]
  pub fn kv(&mut self, fk: impl FnOnce(&mut ArgBuf), fv: impl FnOnce(&mut ArgBuf)) {
    self.item(|buf| {
      fk(buf);
      buf.raw(": ");
      fv(buf);
    });
  }
}

/// Whether a parameter or field name looks sensitive and must be redacted.
pub fn is_sensitive_name(name: &str) -> bool {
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

/// Terminal outcome of one RPC call.
pub(crate) enum CallOutcome<'a> {
  /// Ended with a wire [`State`] and optional detail.
  State {
    state: State,
    detail: Option<&'a dyn Display>,
  },
  /// Cancelled by server-side timeout.
  Timeout(Duration),
  /// Dropped or cancelled before writing a terminal frame.
  Aborted,
}

/// Fields needed to emit a terminal call log record.
pub(crate) struct CallLogRec<'a> {
  /// Static or fallback function metadata.
  pub(crate) meta: FuncMeta,
  /// Numeric function id (used when `meta` is the fallback).
  pub(crate) func_id: u32,
  /// Per-core batch sequence id.
  pub(crate) req_id: u64,
  /// Call id within the batch.
  pub(crate) call_id: u32,
  /// Client IP address.
  pub(crate) ip: IpAddr,
  /// Total elapsed time of the call.
  pub(crate) elapsed: Duration,
  /// Formatted argument string, when enabled and available.
  pub(crate) arg_text: Option<&'a str>,
  /// Terminal call outcome.
  pub(crate) outcome: CallOutcome<'a>,
  /// Encoded response bytes produced for this call.
  pub(crate) byte_cnt: u64,
  /// Streamed items produced by this call.
  pub(crate) item_cnt: u32,
  /// Whether the call exceeded `slow_threshold`.
  pub(crate) slow: bool,
}

/// Fields needed to emit one streaming frame log record.
pub(crate) struct StreamFrameRec<'a> {
  /// Static or fallback function metadata.
  pub(crate) meta: FuncMeta,
  /// Numeric function id.
  pub(crate) func_id: u32,
  /// Per-core batch sequence id.
  pub(crate) req_id: u64,
  /// Call id within the batch.
  pub(crate) call_id: u32,
  /// Client IP address.
  pub(crate) ip: IpAddr,
  /// 1-based item sequence number.
  pub(crate) seq: u32,
  /// Time since the previous frame (or call start for frame 1).
  pub(crate) delta: Duration,
  /// Elapsed time since the call started.
  pub(crate) elapsed: Duration,
  /// Encoded payload length in bytes.
  pub(crate) byte_cnt: usize,
  /// Human-readable item representation.
  pub(crate) val: &'a str,
  /// Whether the client closed the stream before accepting this frame.
  pub(crate) closed: bool,
}

/// Fields needed to emit a batch-level protocol error log record.
pub(crate) struct BatchErrRec<'a> {
  /// Per-core batch sequence id.
  pub(crate) req_id: u64,
  /// Client IP address.
  pub(crate) ip: IpAddr,
  /// Protocol error state sent with `call_id = 0`.
  pub(crate) state: State,
  /// Raw request body byte count.
  pub(crate) byte_cnt: usize,
  /// Error detail when available.
  pub(crate) detail: Option<&'a dyn Display>,
}

/// Stack-only formatter for `<req_id>.<call_id>`.
struct ReqRef(u64, u32);

impl Display for ReqRef {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    write!(f, "{}.{}", self.0, self.1)
  }
}

/// Stack-only formatter for `<name>` or `fn#<func_id>`.
struct FuncRef {
  /// Static function name.
  name: &'static str,
  /// Numeric function id when no static metadata exists.
  func_id: u32,
  /// Whether static metadata was provided.
  known: bool,
}

impl Display for FuncRef {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    if self.known {
      f.write_str(self.name)
    } else {
      write!(f, "fn#{}", self.func_id)
    }
  }
}

/// Stack-allocated structured metadata for terminal RPC logs.
struct CallKv {
  ip: IpAddr,
  req: ReqRef,
  byte_cnt: u64,
  item_cnt: Option<u32>,
  limit_ms: Option<u64>,
  slow: bool,
}

impl Source for CallKv {
  fn visit<'kvs>(&'kvs self, visitor: &mut dyn VisitSource<'kvs>) -> Result<(), KvError> {
    visitor.visit_pair(Key::from_str_static("ip"), Value::from_display(&self.ip))?;
    visitor.visit_pair(Key::from_str_static("req"), Value::from_display(&self.req))?;
    visitor.visit_pair(Key::from_str_static("byte"), Value::from(self.byte_cnt))?;
    if let Some(item_cnt) = self.item_cnt {
      visitor.visit_pair(Key::from_str_static("item"), Value::from(item_cnt))?;
    }
    if let Some(limit_ms) = self.limit_ms {
      visitor.visit_pair(Key::from_str_static("limit_ms"), Value::from(limit_ms))?;
    }
    if self.slow {
      visitor.visit_pair(Key::from_str_static("slow"), Value::from(true))?;
    }
    Ok(())
  }
}

/// Stack-allocated structured metadata for stream frame logs.
struct FrameKv {
  ip: IpAddr,
  req: ReqRef,
  byte_cnt: u64,
}

impl Source for FrameKv {
  fn visit<'kvs>(&'kvs self, visitor: &mut dyn VisitSource<'kvs>) -> Result<(), KvError> {
    visitor.visit_pair(Key::from_str_static("ip"), Value::from_display(&self.ip))?;
    visitor.visit_pair(Key::from_str_static("req"), Value::from_display(&self.req))?;
    visitor.visit_pair(Key::from_str_static("byte"), Value::from(self.byte_cnt))?;
    Ok(())
  }
}

/// Formats the terminal status token and optional detail.
struct OutcomeFmt<'a>(&'a CallOutcome<'a>);

impl Display for OutcomeFmt<'_> {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    match self.0 {
      CallOutcome::State { state, detail } => match (state, detail) {
        (State::Ok, _) => f.write_str("ok"),
        (State::StreamEnd, _) => f.write_str("stream_end"),
        (State::StreamItem, _) => f.write_str("stream_item"),
        (State::Err, Some(detail)) => write!(f, "err={detail}"),
        (State::Err, None) => f.write_str("err"),
        (State::Captcha, _) => f.write_str("captcha"),
        (State::NeedSignin, _) => f.write_str("need_signin"),
        (State::NoPermission, _) => f.write_str("no_permission"),
        (State::RateLimit, _) => f.write_str("rate_limit"),
        (State::Timeout, _) => f.write_str("timeout"),
        (State::MissFunc, _) => f.write_str("miss_func"),
        (State::ArgsInvalid, Some(detail)) => write!(f, "args_invalid({detail})"),
        (State::ArgsInvalid, None) => f.write_str("args_invalid"),
        (State::BatchLimit, _) => f.write_str("batch_limit"),
        (State::Internal, Some(detail)) => write!(f, "internal({detail})"),
        (State::Internal, None) => f.write_str("internal"),
        (State::MiddlewareErr, _) => f.write_str("middleware_err"),
      },
      CallOutcome::Timeout(_) => f.write_str("timeout"),
      CallOutcome::Aborted => f.write_str("aborted"),
    }
  }
}

/// Stack-only formatter for `<func>(<arg>) <outcome> <dur>` or `<func> <outcome> <dur>`.
struct CallSummary<'a> {
  func: &'a FuncRef,
  arg_text: Option<&'a str>,
  outcome: &'a OutcomeFmt<'a>,
  dur: DurFmt,
}

impl Display for CallSummary<'_> {
  fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
    match self.arg_text {
      Some(arg) => write!(f, "{}({arg}) {} {}", self.func, self.outcome, self.dur),
      None => write!(f, "{} {} {}", self.func, self.outcome, self.dur),
    }
  }
}

/// Emits one terminal RPC call log record.
pub(crate) fn emit_call(rec: &CallLogRec<'_>) {
  let level = match &rec.outcome {
    CallOutcome::State { state, .. } => match state {
      State::Ok | State::StreamEnd => {
        if rec.slow {
          Level::Warn
        } else {
          Level::Info
        }
      }
      State::Internal => Level::Error,
      _ => Level::Warn,
    },
    CallOutcome::Timeout(_) | CallOutcome::Aborted => Level::Warn,
  };
  if !log_enabled!(target: rec.meta.target, level) {
    return;
  }
  let limit_ms = match rec.outcome {
    CallOutcome::Timeout(dur) => Some(dur.as_millis().min(u128::from(u64::MAX)) as u64),
    _ => None,
  };
  let kv = CallKv {
    ip: rec.ip,
    req: ReqRef(rec.req_id, rec.call_id),
    byte_cnt: rec.byte_cnt,
    item_cnt: (rec.meta.is_stream || rec.item_cnt > 0).then_some(rec.item_cnt),
    limit_ms,
    slow: rec.slow,
  };
  let func = FuncRef {
    name: rec.meta.name,
    func_id: rec.func_id,
    known: rec.meta.file.is_some() || rec.meta.name != "rpc",
  };
  let outcome = OutcomeFmt(&rec.outcome);
  let summary = CallSummary {
    func: &func,
    arg_text: rec.arg_text,
    outcome: &outcome,
    dur: DurFmt(rec.elapsed),
  };
  logger().log(
    &Record::builder()
      .level(level)
      .target(rec.meta.target)
      .file_static(rec.meta.file)
      .line(rec.meta.line)
      .key_values(&kv)
      .args(format_args!("{summary}"))
      .build(),
  );
}

/// Emits one streaming frame log record.
pub(crate) fn emit_stream_frame(rec: &StreamFrameRec<'_>) {
  let level = if rec.closed { Level::Warn } else { Level::Info };
  if !log_enabled!(target: rec.meta.target, level) {
    return;
  }
  let kv = FrameKv {
    ip: rec.ip,
    req: ReqRef(rec.req_id, rec.call_id),
    byte_cnt: rec.byte_cnt as u64,
  };
  let func = FuncRef {
    name: rec.meta.name,
    func_id: rec.func_id,
    known: rec.meta.file.is_some() || rec.meta.name != "rpc",
  };
  let delta = DurFmt(rec.delta);
  let elapsed = DurFmt(rec.elapsed);
  let closed_tag = if rec.closed { " closed" } else { "" };
  logger().log(
    &Record::builder()
      .level(level)
      .target(rec.meta.target)
      .file_static(rec.meta.file)
      .line(rec.meta.line)
      .key_values(&kv)
      .args(format_args!(
        "{func} frame#{} {}{closed_tag} +{delta} ({elapsed})",
        rec.seq, rec.val
      ))
      .build(),
  );
}

/// Emits one batch-level protocol error log record.
pub(crate) fn emit_batch_err(rec: &BatchErrRec<'_>) {
  if !log_enabled!(target: CALL_TARGET, Level::Warn) {
    return;
  }
  let kv = FrameKv {
    ip: rec.ip,
    req: ReqRef(rec.req_id, 0),
    byte_cnt: rec.byte_cnt as u64,
  };
  let outcome = CallOutcome::State {
    state: rec.state,
    detail: rec.detail,
  };
  let outcome = OutcomeFmt(&outcome);
  logger().log(
    &Record::builder()
      .level(Level::Warn)
      .target(CALL_TARGET)
      .file_static(None)
      .line(None)
      .key_values(&kv)
      .args(format_args!("batch {outcome}"))
      .build(),
  );
}
