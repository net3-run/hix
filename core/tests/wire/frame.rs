//! Wire-frame codec: roundtrip, zero-copy payloads and malformed input.

use hix::{Frame, FrameErr, FrameReader, FrameRef, State, decode_frame_li};

/// Encodes `frame_li` back to back.
fn encode(frame_li: &[Frame]) -> Vec<u8> {
  let mut out = Vec::new();
  for frame in frame_li {
    frame.encode_into(&mut out);
  }
  out
}

#[test]
fn roundtrip_keeps_frame_order() {
  let frame_li = [
    Frame::new(0, State::Ok, vec![1, 2, 3]),
    Frame::new(7, State::StreamItem, vec![9; 200]),
    Frame::new(3, State::StreamEnd, Vec::new()),
    Frame::new(4, State::Err, b"bad".to_vec()),
  ];
  let raw = encode(&frame_li);
  let parsed = decode_frame_li(&raw).expect("frames");
  assert_eq!(parsed.len(), frame_li.len());
  for (got, want) in parsed.iter().zip(&frame_li) {
    assert_eq!(got.call_id, want.call_id);
    assert_eq!(got.state, want.state);
    assert_eq!(got.payload, want.payload.as_slice());
  }
}

#[test]
fn payload_is_a_slice_of_the_source_buffer() {
  let raw = encode(&[Frame::new(1, State::Ok, (0..=255).collect())]);
  let parsed = decode_frame_li(&raw).expect("frames");
  let payload = parsed[0].payload;
  // The payload must borrow the source buffer instead of copying it.
  assert_eq!(payload.as_ptr(), raw[raw.len() - payload.len()..].as_ptr());
}

#[test]
fn malformed_frame_reports_once() {
  let mut truncated = encode(&[Frame::new(1, State::Ok, vec![1, 2, 3])]);
  truncated.pop();
  for (raw, err) in [
    (truncated.as_slice(), FrameErr::Truncated),
    (&[0x01, 0x00], FrameErr::Truncated),
    (&[0x00, 0x09, 0x00], FrameErr::BadState(9)),
    // The first id exceeds u32; the second overflows the u64 accumulator.
    (&[0xff, 0xff, 0xff, 0xff, 0xff, 0x7f], FrameErr::Overflow),
    (&[0x80; 10], FrameErr::Overflow),
    (&[0x80, 0x00], FrameErr::NonCanonical),
    (&[0x81, 0x00], FrameErr::NonCanonical),
  ] {
    assert_eq!(decode_frame_li(raw), Err(err), "{raw:x?}");
    let mut reader = FrameReader::new(raw);
    assert_eq!(reader.next(), Some(Err(err)), "{raw:x?}");
    assert!(reader.next().is_none(), "{raw:x?}");
  }
}

#[test]
fn truncated_tail_keeps_the_last_complete_offset() {
  let mut raw = Frame::new(5, State::Ok, b"abc".to_vec()).into_vec();
  let end = raw.len();
  Frame::new(6, State::StreamItem, vec![1, 2]).encode_into(&mut raw);
  raw.pop();
  let mut reader = FrameReader::new(&raw);
  let first = reader.next().expect("first").expect("complete");
  assert_eq!(first.payload, b"abc");
  assert_eq!(reader.pos(), end);
  assert_eq!(reader.next(), Some(Err(FrameErr::Truncated)));
  assert_eq!(reader.pos(), end);
  assert!(reader.next().is_none());

  raw.push(2);
  let mut pos = end;
  let second = FrameRef::decode(&raw, &mut pos).expect("retry after more bytes arrive");
  assert_eq!(second.call_id, 6);
  assert_eq!(second.payload, [1, 2]);
  assert_eq!(pos, raw.len());
}
