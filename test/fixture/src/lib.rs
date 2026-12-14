//! Shared `hix` batch RPC helpers over the shared `hio_test_http` wire client.

use hio_test_http::{Resp, request};
use hix::{CallLi, FrameRef, decode_frame_li};

/// Encodes one batch of empty arguments.
pub fn encode_batch(func_li: &[u32]) -> Vec<u8> {
  let id_li = (1..=func_li.len() as u32).collect();
  icode::encode(&CallLi {
    id_li,
    func_li: func_li.to_vec(),
    arg_li: func_li.iter().map(|_| Vec::new()).collect(),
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
