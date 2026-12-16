//! Explicit response frame codec: `[uvarint call_id][u8 state][uvarint len][payload]`.

use hio_buf::LocalBuf;

use crate::{error::FrameErr, state::State};

/// Upper bound of the fixed frame header: call id, state byte and a payload
/// length varint.
const FRAME_HEAD_CAP: usize = 16;

/// One owned response frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
  /// Call the frame belongs to.
  pub call_id: u32,
  /// Frame status.
  pub state: State,
  /// Encoded payload.
  pub payload: Vec<u8>,
}

impl Frame {
  /// Builds one frame.
  #[inline]
  pub const fn new(call_id: u32, state: State, payload: Vec<u8>) -> Self {
    Self {
      call_id,
      state,
      payload,
    }
  }

  /// Appends the wire encoding to `out`.
  pub fn encode_into(&self, out: &mut Vec<u8>) {
    let mut head = [0; FRAME_HEAD_CAP];
    let len = encode_head(&mut head, self.call_id, self.state, self.payload.len());
    out.reserve(len + self.payload.len());
    out.extend_from_slice(&head[..len]);
    out.extend_from_slice(&self.payload);
  }

  /// Encodes the frame into a new buffer.
  #[must_use]
  pub fn into_vec(self) -> Vec<u8> {
    let mut out = Vec::new();
    self.encode_into(&mut out);
    out
  }
}

/// Encodes the header once, then selects inline or heap storage by actual length.
pub(crate) fn frame_buf(call_id: u32, state: State, payload: &[u8]) -> LocalBuf {
  const { assert!(LocalBuf::INLINE_CAP >= FRAME_HEAD_CAP) };
  let mut buf = [0; LocalBuf::INLINE_CAP];
  let pos = encode_head(&mut buf, call_id, state, payload.len());
  let len = pos + payload.len();
  if len <= buf.len() {
    buf[pos..len].copy_from_slice(payload);
    return LocalBuf::copy_from_slice(&buf[..len]);
  }
  let mut out = Vec::with_capacity(len);
  out.extend_from_slice(&buf[..pos]);
  out.extend_from_slice(payload);
  LocalBuf::from_vec(out)
}

#[inline]
fn encode_head(out: &mut [u8], call_id: u32, state: State, payload_len: usize) -> usize {
  let mut pos = put_uvarint_into(out, u64::from(call_id));
  out[pos] = state.as_u8();
  pos += 1;
  pos + put_uvarint_into(&mut out[pos..], payload_len as u64)
}

/// One zero-copy response frame borrowed from a read buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameRef<'a> {
  /// Call the frame belongs to.
  pub call_id: u32,
  /// Frame status.
  pub state: State,
  /// Payload slice inside the source buffer.
  pub payload: &'a [u8],
}

impl<'a> FrameRef<'a> {
  /// Decodes one frame at `pos`, advancing it past the frame.
  ///
  /// The cursor only moves after the whole frame decoded, so a failed call
  /// leaves the caller's offset untouched.
  ///
  /// # Errors
  ///
  /// Returns [`FrameErr`] when the buffer ends inside the frame, a varint
  /// overflows or is not minimal, or the state byte is unknown.
  pub fn decode(raw: &'a [u8], pos: &mut usize) -> Result<Self, FrameErr> {
    let mut cur = *pos;
    let call_id = get_u32(raw, &mut cur)?;
    let state_byte = *raw.get(cur).ok_or(FrameErr::Truncated)?;
    cur += 1;
    let state = State::from_u8(state_byte).ok_or(FrameErr::BadState(state_byte))?;
    let len = usize::try_from(get_uvarint(raw, &mut cur)?).map_err(|_| FrameErr::Overflow)?;
    let end = cur.checked_add(len).ok_or(FrameErr::Truncated)?;
    let payload = raw.get(cur..end).ok_or(FrameErr::Truncated)?;
    *pos = end;
    Ok(Self {
      call_id,
      state,
      payload,
    })
  }
}

/// Iterator over the frames of one response body.
///
/// The iterator stops after the first error, so a truncated tail is reported
/// exactly once.
pub struct FrameReader<'a> {
  /// Source bytes.
  raw: &'a [u8],
  /// Next unread offset.
  pos: usize,
  /// Whether an error already ended the stream.
  done: bool,
}

impl<'a> FrameReader<'a> {
  /// Starts at the beginning of `raw`.
  #[inline]
  pub const fn new(raw: &'a [u8]) -> Self {
    Self {
      raw,
      pos: 0,
      done: false,
    }
  }

  /// Current read offset.
  #[inline]
  pub const fn pos(&self) -> usize {
    self.pos
  }
}

impl<'a> Iterator for FrameReader<'a> {
  type Item = Result<FrameRef<'a>, FrameErr>;

  fn next(&mut self) -> Option<Self::Item> {
    if self.done || self.pos >= self.raw.len() {
      return None;
    }
    match FrameRef::decode(self.raw, &mut self.pos) {
      Ok(frame) => Some(Ok(frame)),
      Err(err) => {
        self.done = true;
        Some(Err(err))
      }
    }
  }
}

/// Decodes every frame of one response body.
///
/// # Errors
///
/// Returns the first [`FrameErr`] encountered.
pub fn decode_frame_li(raw: &[u8]) -> Result<Vec<FrameRef<'_>>, FrameErr> {
  FrameReader::new(raw).collect()
}

/// Writes one compact LEB128 value into the frame header.
#[inline]
fn put_uvarint_into(out: &mut [u8], mut val: u64) -> usize {
  let mut pos = 0;
  while val >= 0x80 {
    out[pos] = (val as u8 & 0x7f) | 0x80;
    pos += 1;
    val >>= 7;
  }
  out[pos] = val as u8;
  pos + 1
}

/// Reads one LEB128 value.
///
/// A trailing zero byte is rejected: the compact encoding of every value ends
/// with a non-zero byte unless the value is zero and the encoding is one byte
/// long. Without this check a peer could pad an id or a length arbitrarily.
#[inline]
fn get_uvarint(raw: &[u8], pos: &mut usize) -> Result<u64, FrameErr> {
  let mut val = 0u64;
  let mut shift = 0u32;
  loop {
    let byte = *raw.get(*pos).ok_or(FrameErr::Truncated)?;
    *pos += 1;
    if shift > 0 && byte == 0 {
      return Err(FrameErr::NonCanonical);
    }
    let low = u64::from(byte & 0x7f);
    if shift == 63 && low > 1 {
      return Err(FrameErr::Overflow);
    }
    val |= low << shift;
    if byte & 0x80 == 0 {
      return Ok(val);
    }
    shift += 7;
    if shift >= 64 {
      return Err(FrameErr::Overflow);
    }
  }
}

/// Reads one LEB128 value that must fit a `u32`.
#[inline]
fn get_u32(raw: &[u8], pos: &mut usize) -> Result<u32, FrameErr> {
  u32::try_from(get_uvarint(raw, pos)?).map_err(|_| FrameErr::Overflow)
}
