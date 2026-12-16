//! Batched request body and its limits.

use core::time::Duration;

use crate::{
  log_fmt::{DEFAULT_LOG_ARG_MAX, LogArg},
  state::State,
};

/// Per-call allowance of the encoded batch metadata.
const RAW_CALL_META_LEN: usize = 16;
/// Fixed allowance of the encoded batch metadata.
const RAW_BATCH_META_LEN: usize = 64;
/// Each nonzero kind has a tag byte, a length byte and at most one escaped u64 length.
const RAW_EXTRA_META_LEN: usize = u8::MAX as usize * (2 + size_of::<u64>());

/// Default maximum number of calls in one batch.
pub const DEFAULT_BATCH_LIMIT: usize = 64;
/// Default maximum byte length of one encoded argument or extension payload.
pub const DEFAULT_MAX_ARG_LEN: usize = 1024 * 1024;
/// Default maximum total byte length of arguments and extension payloads.
pub const DEFAULT_MAX_BODY_LEN: usize = 16 * 1024 * 1024;

/// Assigned extension tags. The wire stores an explicit byte even for a single known kind.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraKind {
  /// Binary CAPTCHA answer for a single call.
  CaptchaAnswer = 1,
}

/// A batch extension. Unknown nonzero tags are forwarded as opaque data.
#[derive(Debug, Clone, PartialEq, Eq, icode::Encode, icode::Decode)]
pub struct CallExtra {
  /// Nonzero wire tag, unique within the batch.
  pub kind: u8,
  /// Payload encoded according to the extension kind.
  pub data: Vec<u8>,
}

impl CallExtra {
  /// Creates an extension with an assigned wire tag.
  pub const fn new(kind: ExtraKind, data: Vec<u8>) -> Self {
    Self {
      kind: kind as u8,
      data,
    }
  }
}

/// One batched `PUT` request body.
///
/// The three lists are parallel: index `i` pairs `id_li[i]`, `func_li[i]` and
/// `arg_li[i]`.
#[derive(Debug, Default, Clone, PartialEq, Eq, icode::Encode, icode::Decode)]
pub struct CallLi {
  /// Non-zero call ids of the batch, in request order.
  pub id_li: Vec<u32>,
  /// Function id of each call.
  pub func_li: Vec<u32>,
  /// Encoded argument of each call.
  pub arg_li: Vec<Vec<u8>>,
  /// Optional batch extensions. Ordinary requests leave this list empty.
  pub extra_li: Vec<CallExtra>,
}

/// Limits and runtime observability settings applied to one RPC service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RpcCfg {
  /// Maximum number of calls in one batch.
  pub batch_limit: usize,
  /// Maximum byte length of one encoded argument or extension payload.
  pub max_arg_len: usize,
  /// Maximum total byte length of the encoded arguments and extension payloads.
  pub max_body_len: usize,
  /// Execution timeout of a single unary call, or `None` for unbounded.
  pub call_timeout: Option<Duration>,
  /// Execution timeout of a server-streaming call, or `None` for unbounded.
  pub stream_timeout: Option<Duration>,
  /// Threshold past which successful calls upgrade to `Warn`.
  pub slow_threshold: Option<Duration>,
  /// Policy controlling when call arguments are formatted into logs.
  pub log_arg: LogArg,
  /// Maximum UTF-8 bytes kept for formatted call arguments or stream items.
  pub log_arg_max: usize,
  /// Whether each emitted stream frame writes an individual log record.
  pub log_stream_frame: bool,
  /// Whether closing the client connection cancels active sub-call futures.
  pub cancel_on_close: bool,
}

impl Default for RpcCfg {
  #[inline]
  fn default() -> Self {
    Self {
      batch_limit: DEFAULT_BATCH_LIMIT,
      max_arg_len: DEFAULT_MAX_ARG_LEN,
      max_body_len: DEFAULT_MAX_BODY_LEN,
      call_timeout: None,
      stream_timeout: None,
      slow_threshold: None,
      log_arg: LogArg::Always,
      log_arg_max: DEFAULT_LOG_ARG_MAX,
      log_stream_frame: true,
      cancel_on_close: false,
    }
  }
}

impl RpcCfg {
  /// Upper bound of one encoded batch body, metadata included.
  ///
  /// A dispatcher rejects a larger body before decoding it, so a hostile
  /// payload cannot force the columnar decoder to allocate first. The margin
  /// covers the parallel list and extension metadata.
  #[inline]
  pub const fn max_raw_len(&self) -> usize {
    self
      .max_body_len
      .saturating_add(self.batch_limit.saturating_mul(RAW_CALL_META_LEN))
      .saturating_add(RAW_BATCH_META_LEN + RAW_EXTRA_META_LEN)
  }
}

impl CallLi {
  /// Validates the batch against `cfg`.
  ///
  /// # Errors
  ///
  /// Returns [`State::ArgsInvalid`] when the parallel lists disagree in length,
  /// the batch is empty, an id or extension tag is zero or duplicated, or a
  /// CAPTCHA answer is empty or attached to multiple calls. Returns
  /// [`State::BatchLimit`] when a count or byte limit is exceeded.
  ///
  /// Call id zero is reserved for a batch-level protocol error frame, so a
  /// request may not use it for a call.
  pub fn check(&self, cfg: &RpcCfg) -> Result<(), State> {
    let cnt = self.id_li.len();
    if cnt == 0 || self.func_li.len() != cnt || self.arg_li.len() != cnt {
      return Err(State::ArgsInvalid);
    }
    if cnt > cfg.batch_limit {
      return Err(State::BatchLimit);
    }
    if !id_li_ok(&self.id_li) {
      return Err(State::ArgsInvalid);
    }
    let mut left = cfg.max_body_len;
    let mut account = |len: usize| {
      if len > cfg.max_arg_len || len > left {
        return Err(State::BatchLimit);
      }
      left -= len;
      Ok(())
    };
    if !self.extra_li.is_empty() {
      // One bit per u8 tag. Pre-mark zero as reserved.
      let mut seen = [1u64, 0, 0, 0];
      for extra in &self.extra_li {
        let kind = usize::from(extra.kind);
        let word = &mut seen[kind / 64];
        let bit = 1u64 << (kind % 64);
        if *word & bit != 0 {
          return Err(State::ArgsInvalid);
        }
        *word |= bit;
        if extra.kind == ExtraKind::CaptchaAnswer as u8 && (cnt != 1 || extra.data.is_empty()) {
          return Err(State::ArgsInvalid);
        }
        account(extra.data.len())?;
      }
    }
    self.arg_li.iter().try_for_each(|arg| account(arg.len()))
  }
}

/// Whether every call id is distinct and non-zero.
///
/// The default batch fits in one stack array, so checking does not touch the
/// heap. Sorting costs O(n log n) and replaces a hash set of the same size;
/// zero sorts first, so its absence is one comparison on the head.
fn id_li_ok(id_li: &[u32]) -> bool {
  if let [id] = id_li {
    return *id != 0;
  }
  let mut buf = [0u32; DEFAULT_BATCH_LIMIT];
  let mut heap;
  let id_li: &mut [u32] = if id_li.len() <= DEFAULT_BATCH_LIMIT {
    let buf = &mut buf[..id_li.len()];
    buf.copy_from_slice(id_li);
    buf
  } else {
    heap = id_li.to_vec();
    &mut heap[..]
  };
  id_li.sort_unstable();
  id_li.first().is_some_and(|&id| id != 0) && id_li.windows(2).all(|pair| pair[0] != pair[1])
}
