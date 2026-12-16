//! Shared `hix` batch RPC helpers over the shared `hio_test_http` wire client.

use core::fmt::Debug;

use hio_test_http::{Resp, request};
use hix::{CallLi, FrameRef, State, decode_frame_li};
use icode::{Decode, decode};

/// Encodes one batch of empty arguments.
pub fn encode_batch(func_li: &[u32]) -> Vec<u8> {
  let id_li = (1..=func_li.len() as u32).collect();
  icode::encode(&CallLi {
    id_li,
    func_li: func_li.to_vec(),
    arg_li: vec![Vec::new(); func_li.len()],
    ..CallLi::default()
  })
}

/// Encodes one call with an explicit id and argument.
pub fn encode_call(id: u32, func: u32, arg: Vec<u8>) -> Vec<u8> {
  icode::encode(&CallLi {
    id_li: vec![id],
    func_li: vec![func],
    arg_li: vec![arg],
    ..CallLi::default()
  })
}

/// Builds one `PUT /rpc` request for `func_li`.
pub fn rpc_req(host: &str, field_li: &[(&str, &str)], func_li: &[u32]) -> Vec<u8> {
  request("PUT", "/rpc", host, field_li, &encode_batch(func_li))
}

/// Decodes the only frame of a response.
pub fn sole_frame<'a>(resp: &'a Resp) -> FrameRef<'a> {
  let frame_li = decode_frame_li(&resp.body).expect("frames");
  assert_eq!(frame_li.len(), 1, "one call, one frame");
  frame_li[0]
}

/// Compare unary replies by call id, independent of completion order.
#[track_caller]
pub fn assert_unary<'a, T: Decode<'a> + Debug + PartialEq>(body: &'a [u8], expected: &[(u32, T)]) {
  let mut frame_li = decode_frame_li(body).expect("unary frames");
  frame_li.sort_unstable_by_key(|frame| frame.call_id);
  assert_in_order(&frame_li, expected);
}

/// Check the exact order when the test controls which call completes first.
#[track_caller]
pub fn assert_in_order<'a, T: Decode<'a> + Debug + PartialEq>(
  frame_li: &[FrameRef<'a>],
  expected: &[(u32, T)],
) {
  assert_eq!(frame_li.len(), expected.len());
  for (frame, (id, value)) in frame_li.iter().zip(expected) {
    assert_eq!(frame.call_id, *id);
    assert_eq!(frame.state, State::Ok);
    assert_eq!(decode::<T>(frame.payload).expect("unary payload"), *value);
  }
}
