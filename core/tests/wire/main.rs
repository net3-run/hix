//! Core integration tests.

use core::fmt::Debug;

use hix::{FrameTx, State, decode_frame_li};
use icode::{Decode, decode};

mod extract;
mod extract_cancel;
mod frame;
mod h2_rpc;
mod h3_rpc;
mod rpc;
mod scaffold;

async fn send_text_stream(tx: FrameTx) {
  let stream = tx.stream_tx::<String>();
  for item in ["a", "b", "c"] {
    if stream.send(&item.to_owned()).await.is_err() {
      return;
    }
  }
  let _ = tx.reply_stream::<()>(Ok(())).await;
}

/// Stream items must arrive in order, followed by one empty terminal frame.
fn assert_stream<'a, T: Decode<'a> + Debug + PartialEq>(body: &'a [u8], id: u32, expected: &[T]) {
  let frame_li = decode_frame_li(body).expect("stream frames");
  assert_eq!(frame_li.len(), expected.len() + 1);
  let (end, item_li) = frame_li.split_last().expect("terminal frame");
  for (frame, value) in item_li.iter().zip(expected) {
    assert_eq!(frame.call_id, id);
    assert_eq!(frame.state, State::StreamItem);
    assert_eq!(decode::<T>(frame.payload).expect("stream payload"), *value);
  }
  assert_eq!(end.call_id, id);
  assert_eq!(end.state, State::StreamEnd);
  assert!(end.payload.is_empty());
}
