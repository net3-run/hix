//! End-to-end batch RPC behaviour over a real HTTP/1.1 server.

use core::{
  cell::{Cell, RefCell},
  future::pending,
  str::from_utf8,
  time::Duration,
};
use std::rc::Rc;

use hio_exec::{Executor, spawn_local, yield_now};
use hio_http_base::vocab::StatusCode;
use hio_mock::MockDriver;
use hio_signal::ShutdownFlag;
use hio_srv::{Router, Server, SrvCfg};
use hio_tcp::TcpStream;
use hio_test_http::{ClientConn, Resp, connect, listen, request};
use hio_trait::{DriverCfg, SignalKind};
use hix::{
  CallExtra, CallLi, Ctx, DEFAULT_BATCH_LIMIT, Ext, ExtraKind, Extract, FrameTx, FuncMeta, Result,
  RpcCfg, RpcHandler, RpcService, SetCookie, SetHeader, State, decode_frame_li,
};
use hix_test::{assert_in_order, assert_unary, rpc_req, sole_frame};

use super::{assert_stream, send_text_stream};

/// Scheduler turns a slow call yields before it answers.
const SLOW_TURN_CNT: usize = 64;

const USER: &[(&str, &str)] = &[("X-User", "alice")];
type Client = ClientConn<TcpStream<MockDriver>>;

/// Keep the connection alive for the whole scenario, then verify a clean shutdown.
fn with_rpc(svc: RpcService<Api>, run: impl AsyncFnOnce(Client)) {
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    let (listener, addr) = listen(&driver);
    let app = Router::new().put("/rpc", svc);
    let srv = Server::with_listener(listener)
      .cfg(SrvCfg::new().with_drain_timeout(Duration::from_millis(50)))
      .with_shutdown_flag(ShutdownFlag::new());
    let task = spawn_local(async move { srv.serve(app).await });
    run(connect(&driver, addr).await).await;
    driver.inject_signal(SignalKind::Terminate);
    task.await.expect("server task").expect("serve");
  });
}

async fn batch(client: &mut Client, func_li: &[u32]) -> Resp {
  client.send(&rpc_req("x", USER, func_li)).await;
  client.recv_response().await
}

/// Business error decoded from an `Err` frame.
#[derive(Debug, PartialEq, Eq, icode::Encode, icode::Decode)]
enum BizErr {
  /// Wrong password.
  BadPassword,
  /// Account locked.
  Locked,
}

/// Extractor used by the deduplication test.
struct AuthUser {
  /// User name from the request head.
  name: String,
}

thread_local! {
  /// Number of times `AuthUser::from_ctx` ran on this thread.
  static EXTRACT_CNT: Cell<u32> = const { Cell::new(0) };
  /// Addresses of the `Rc` shared by every call of the last batch.
  static EXTRACT_PTR: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> hix::Result<Self> {
    EXTRACT_CNT.with(|cnt| cnt.set(cnt.get() + 1));
    // Let the sibling calls reach the same slot before this one finishes.
    for _ in 0..8 {
      yield_now().await;
    }
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

/// Test dispatcher of every function id used below.
#[derive(Default)]
struct Api {
  /// Number of metadata lookups during batch dispatch.
  lookup_cnt: Rc<Cell<usize>>,
  /// Calls running right now.
  active: Rc<Cell<usize>>,
  /// Highest number of calls that ran at the same time.
  max_active: Rc<Cell<usize>>,
  /// Whether an endless stream observed the closed connection.
  stream_closed: Rc<Cell<bool>>,
  /// Frames the regression stream already handed to the writer.
  stream_sent: Rc<Cell<usize>>,
}

impl Api {
  /// Records one running call.
  fn enter(&self) {
    let now = self.active.get() + 1;
    self.active.set(now);
    if now > self.max_active.get() {
      self.max_active.set(now);
    }
  }

  /// Records one finished call.
  fn leave(&self) {
    self.active.set(self.active.get() - 1);
  }
}

/// Business call that returns through `?`.
fn biz_flow(fail: bool) -> Result<(), BizErr> {
  if fail {
    Err(BizErr::BadPassword)?;
  }
  Ok(())
}

/// Status call built through `From<State>`.
fn status_flow() -> Result<(), ()> {
  Err(State::NeedSignin.into())
}

/// Status call carrying an encoded challenge.
fn captcha_flow(challenge: &u64) -> Result<(), ()> {
  Err(State::Captcha.with(challenge))
}

/// Business call that forwards an extractor failure through `?`.
async fn profile_flow(ctx: &Ctx, locked: bool) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if locked {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

impl RpcHandler for Api {
  fn func_meta(&self, func_id: u32) -> &'static FuncMeta {
    self.lookup_cnt.update(|n| n + 1);
    match func_id {
      12 | 18 | 19 | 24 => &FuncMeta {
        writes_head: true,
        ..FuncMeta::DEFAULT
      },
      13 | 14 | 17 => &FuncMeta {
        is_stream: true,
        ..FuncMeta::DEFAULT
      },
      _ => &FuncMeta::DEFAULT,
    }
  }

  async fn call(&self, ctx: Rc<Ctx>, func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match func_id {
      1 => {
        self.enter();
        for _ in 0..SLOW_TURN_CNT {
          yield_now().await;
        }
        self.leave();
        let _ = tx.ok(&"slow").await;
      }
      2 => {
        self.enter();
        yield_now().await;
        self.leave();
        let _ = tx.ok(&"fast").await;
      }
      10 => {
        let _ = tx.reply(biz_flow(true)).await;
      }
      11 => {
        let _ = tx.reply(status_flow()).await;
      }
      12 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        // Wait until the sibling stream stops advancing, which means the
        // writer stalled and the channel is full. The head must still leave.
        let mut last = 0;
        let mut idle = 0;
        while idle < 32 {
          let now = self.stream_sent.get();
          if now == last {
            idle += 1;
          } else {
            last = now;
            idle = 0;
          }
          yield_now().await;
        }
        let _ = tx.ok(&"head").await;
      }
      13 => send_text_stream(tx).await,
      14 => {
        let stream = tx.stream_tx::<Vec<u8>>();
        let payload = vec![b'z'; 4096];
        for _ in 0..200_000 {
          if stream.send(&payload).await.is_err() {
            self.stream_closed.set(true);
            return;
          }
        }
      }
      15 => match ctx.extract::<AuthUser>().await {
        Ok(user) => {
          EXTRACT_PTR.with(|ptr_li| ptr_li.borrow_mut().push(Rc::as_ptr(&user) as usize));
          let user = Ext(user);
          let _ = tx.ok(&user.name).await;
        }
        Err(err) => {
          let _ = tx.send_state(err.0, err.1).await;
        }
      },
      16 => {
        let _ = tx.reply(captcha_flow(&42)).await;
      }
      17 => {
        let stream = tx.stream_tx::<Vec<u8>>();
        let payload = vec![b's'; 4096];
        for _ in 0..400 {
          if stream.send(&payload).await.is_err() {
            return;
          }
          self.stream_sent.set(self.stream_sent.get() + 1);
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      18 => {
        // Drop the only sender while the head is still deferred, then never
        // finish: the barrier must release through `Drop`, not completion.
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "early");
        drop(tx);
        pending::<()>().await;
      }
      19 => {
        SetHeader::new(Rc::clone(&ctx)).set("x-demo", "1");
        SetHeader::new(Rc::clone(&ctx)).status(StatusCode::CREATED);
        let _ = tx.ok(&"created").await;
      }
      24 => {
        SetHeader::new(Rc::clone(&ctx)).status(StatusCode::NO_CONTENT);
        let _ = tx.ok(&()).await;
      }
      20 | 21 => {
        let _ = tx.reply(profile_flow(&ctx, func_id == 21).await).await;
      }
      22 | 23 => {
        let owner_ctx = Rc::clone(&ctx);
        let owner = spawn_local(async move {
          let _ = owner_ctx.extract::<AuthUser>().await;
        });
        // The owner increments the counter before its first yield.
        while EXTRACT_CNT.with(|cnt| cnt.get()) == 0 {
          yield_now().await;
        }
        if func_id == 22 {
          // Cancelling the owner must fail the shared slot.
          owner.abort();
        } else {
          // Cancelling a waiter must still let the owner fill the slot.
          let waiter_ctx = Rc::clone(&ctx);
          let waiter = spawn_local(async move {
            let _ = waiter_ctx.extract::<AuthUser>().await;
          });
          for _ in 0..2 {
            yield_now().await;
          }
          waiter.abort();
          let _ = owner.await;
        }
        match ctx.extract::<AuthUser>().await {
          Ok(user) => {
            let _ = tx.ok(&user.name).await;
          }
          Err(err) => {
            let _ = tx.send_state(err.0, err.1).await;
          }
        }
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

#[test]
fn concurrent_call_complete_out_of_order() {
  let api = Api::default();
  let max_active = Rc::clone(&api.max_active);
  with_rpc(RpcService::new(api), async |mut client| {
    let resp = batch(&mut client, &[1, 2]).await;
    assert_eq!(resp.status, 200);
    let frame_li = decode_frame_li(&resp.body).expect("frames");
    assert_in_order(&frame_li, &[(2, "fast"), (1, "slow")]);
    assert_eq!(max_active.get(), 2, "both calls started concurrently");
  });
}

#[test]
fn large_unordered_batch_keeps_ids_and_late_header() {
  const CNT: usize = DEFAULT_BATCH_LIMIT + 1;
  let mut batch = CallLi {
    id_li: (1..=CNT as u32).rev().collect(),
    func_li: vec![2; CNT],
    arg_li: vec![Vec::new(); CNT],
    ..CallLi::default()
  };
  // The only writer is beyond the default batch limit.
  batch.func_li[CNT - 1] = 19;
  batch.id_li[0] = u32::MAX;
  let api = Api::default();
  let lookup_cnt = Rc::clone(&api.lookup_cnt);
  let svc = RpcService::new(api).with_cfg(RpcCfg {
    batch_limit: CNT,
    ..RpcCfg::default()
  });
  with_rpc(svc, async |mut client| {
    let body = icode::encode(&batch);
    client.send(&request("PUT", "/rpc", "x", USER, &body)).await;
    let resp = client.recv_response().await;
    assert_eq!(resp.status, 201);
    let mut expected = vec![(1, "created")];
    expected.extend((2..CNT as u32).map(|id| (id, "fast")));
    expected.push((u32::MAX, "fast"));
    assert_unary(&resp.body, &expected);
    assert_eq!(lookup_cnt.get(), CNT);
  });

  let cfg = RpcCfg {
    batch_limit: CNT,
    ..RpcCfg::default()
  };
  batch.id_li[CNT - 1] = u32::MAX;
  assert_eq!(batch.check(&cfg), Err(State::ArgsInvalid));
  batch.id_li[CNT - 1] = 0;
  assert_eq!(batch.check(&cfg), Err(State::ArgsInvalid));
}

#[test]
fn write_head_barrier_releases_cookie_once() {
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    // One fast call without a head write and two slow calls that set cookies.
    // The fast frame must wait for the last head writer, and both cookies must
    // reach the wire exactly once.
    let resp = batch(&mut client, &[2, 12, 12]).await;
    assert_eq!(resp.status, 200);
    let cookie_li = resp
      .field_li
      .iter()
      .filter(|(name, _)| name.eq_ignore_ascii_case("set-cookie"))
      .collect::<Vec<_>>();
    assert_eq!(cookie_li.len(), 2, "both late cookies reached the head");
    for (_, cookie) in cookie_li {
      assert!(cookie.contains("sid=token"), "cookie value: {cookie}");
    }
    let mut frame_li = decode_frame_li(&resp.body).expect("frames");
    // Only the two head writers may complete in either order.
    let (_, writers) = frame_li.split_first_mut().expect("buffered fast frame");
    writers.sort_unstable_by_key(|frame| frame.call_id);
    assert_in_order(&frame_li, &[(1, "fast"), (2, "head"), (3, "head")]);
  });
}

#[test]
fn stream_cannot_deadlock_the_head_barrier() {
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    // The streaming call fills the deferred buffer before the slow head writer
    // answers; the head must still be released without waiting for channel
    // room, or the whole connection would deadlock.
    let resp = batch(&mut client, &[17, 12]).await;
    assert_eq!(resp.status, 200);
    assert!(
      resp
        .header("set-cookie")
        .is_some_and(|cookie| cookie.contains("sid=token")),
      "head writer released its cookie"
    );
    let frame_li = decode_frame_li(&resp.body).expect("frames");
    // The head writer can finish anywhere, but the stream must end exactly once.
    assert_eq!(frame_li.len(), 402);
    let mut stream = frame_li.iter().filter(|frame| frame.call_id == 1);
    let end = stream.next_back().expect("terminal frame");
    assert_eq!(end.state, State::StreamEnd);
    assert!(end.payload.is_empty());
    assert_eq!(
      stream
        .filter(|frame| frame.state == State::StreamItem)
        .count(),
      400
    );
    assert!(
      frame_li
        .iter()
        .any(|frame| frame.call_id == 2 && frame.state == State::Ok)
    );
  });
}

#[test]
fn stream_item_end_with_stream_end() {
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    let resp = batch(&mut client, &[13]).await;
    assert_stream(&resp.body, 1, &["a", "b", "c"].map(String::from));
  });
}

#[test]
fn client_disconnect_stops_the_stream() {
  let api = Api::default();
  let stream_closed = Rc::clone(&api.stream_closed);
  with_rpc(RpcService::new(api), async |mut client| {
    client.send(&rpc_req("x", USER, &[14])).await;
    let _ = client.recv_head().await;
    drop(client);

    for _ in 0..200_000 {
      if stream_closed.get() {
        break;
      }
      yield_now().await;
    }
    assert!(stream_closed.get(), "producer saw the closed connection");
  });
}

#[test]
fn extractor_runs_once_per_batch() {
  EXTRACT_CNT.with(|cnt| cnt.set(0));
  EXTRACT_PTR.with(|ptr_li| ptr_li.borrow_mut().clear());
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    let resp = batch(&mut client, &[15, 15, 15]).await;
    assert_unary(&resp.body, &[(1, "alice"), (2, "alice"), (3, "alice")]);
    assert_eq!(
      EXTRACT_CNT.with(|cnt| cnt.get()),
      1,
      "from_ctx ran once for the batch"
    );
    let ptr_li = EXTRACT_PTR.take();
    assert_eq!(ptr_li.len(), 3);
    assert!(
      ptr_li.windows(2).all(|pair| pair[0] == pair[1]),
      "every call reused the same extracted value"
    );
  });
}

#[test]
fn business_and_protocol_err_roundtrip() {
  with_rpc(
    RpcService::new(Api::default()).with_cfg(RpcCfg {
      batch_limit: 2,
      ..RpcCfg::default()
    }),
    async |mut client| {
      // Business error travels as an `Err` frame with the typed payload.
      let resp = batch(&mut client, &[10]).await;
      let frame = sole_frame(&resp);
      assert_eq!(frame.state, State::Err);
      assert_eq!(
        icode::decode::<BizErr>(frame.payload).expect("biz error"),
        BizErr::BadPassword
      );

      // Status errors carry no payload; captcha carries its challenge.
      let resp = batch(&mut client, &[11]).await;
      let frame = sole_frame(&resp);
      assert_eq!(frame.state, State::NeedSignin);
      assert!(frame.payload.is_empty());

      let resp = batch(&mut client, &[16]).await;
      let frame = sole_frame(&resp);
      assert_eq!(frame.state, State::Captcha);
      assert_eq!(icode::decode::<u64>(frame.payload).expect("challenge"), 42);

      // Unknown function id.
      let resp = batch(&mut client, &[999]).await;
      let frame = sole_frame(&resp);
      assert_eq!(frame.state, State::MissFunc);

      // Malformed request body.
      client
        .send(&request("PUT", "/rpc", "x", USER, &[0xff; 3]))
        .await;
      let resp = client.recv_response().await;
      let frame = sole_frame(&resp);
      assert_eq!(frame.state, State::ArgsInvalid);

      // Too many calls for the configured limit.
      let resp = batch(&mut client, &[2, 2, 2]).await;
      let frame = sole_frame(&resp);
      assert_eq!(frame.state, State::BatchLimit);
    },
  );
}

#[test]
fn extra_wire_tag_is_a_byte() {
  let extra = CallExtra::new(ExtraKind::CaptchaAnswer, vec![0, 255]);
  // JS: vec(struct([u8, bytes]))([[1, Uint8Array.of(0, 255)]]).
  let wire = [1, 1, 2, 0, 255, 10, 4, 2];
  let decoded: Vec<CallExtra> = icode::decode(&wire).expect("JS extension list");
  assert_eq!(decoded, [extra]);
  assert_eq!(icode::encode(&decoded), wire);
}

#[test]
fn extra_tag_and_budget() {
  let batch = |extra_li| CallLi {
    id_li: vec![1, 2],
    func_li: vec![2, 2],
    arg_li: vec![vec![42], Vec::new()],
    extra_li,
  };
  let cfg = RpcCfg {
    max_arg_len: 4,
    max_body_len: 5,
    ..RpcCfg::default()
  };
  let opaque = |kind, len| CallExtra {
    kind,
    data: vec![0; len],
  };
  let check = |li| batch(li).check(&cfg);
  assert_eq!(check(vec![opaque(0, 1)]), Err(State::ArgsInvalid));
  assert_eq!(
    check(vec![opaque(255, 1), opaque(255, 1)]),
    Err(State::ArgsInvalid)
  );
  assert_eq!(check(vec![opaque(64, 0), opaque(255, 4)]), Ok(()));
  assert_eq!(
    check(vec![opaque(64, 1), opaque(255, 4)]),
    Err(State::BatchLimit)
  );
  assert_eq!(check(vec![opaque(64, 5)]), Err(State::BatchLimit));
  let all = batch((2..=u8::MAX).map(|kind| opaque(kind, 0)).collect());
  assert_eq!(all.check(&cfg), Ok(()));
  assert!(icode::encode(&all).len() <= cfg.max_raw_len());
}

#[test]
fn batch_limit_is_enforced() {
  async fn send(client: &mut Client, batch: CallLi) -> Resp {
    let body = icode::encode(&batch);
    client.send(&request("PUT", "/rpc", "x", USER, &body)).await;
    client.recv_response().await
  }

  let cfg = RpcCfg {
    batch_limit: 4,
    max_arg_len: 4,
    max_body_len: 5,
    ..RpcCfg::default()
  };
  with_rpc(
    RpcService::new(Api::default()).with_cfg(cfg),
    async |mut client| {
      for (case, id_li, func_li, arg_li, state) in [
        (
          "oversized argument",
          vec![1],
          vec![2],
          vec![vec![0; 5]],
          State::BatchLimit,
        ),
        (
          "oversized total",
          vec![1, 2],
          vec![2, 2],
          vec![vec![0; 3]; 2],
          State::BatchLimit,
        ),
        (
          "mismatched columns",
          vec![1],
          vec![2, 2],
          vec![Vec::new()],
          State::ArgsInvalid,
        ),
        ("empty batch", vec![], vec![], vec![], State::ArgsInvalid),
        (
          "duplicate id",
          vec![7, 7],
          vec![2, 2],
          vec![Vec::new(); 2],
          State::ArgsInvalid,
        ),
        (
          "reserved id",
          vec![0],
          vec![2],
          vec![Vec::new()],
          State::ArgsInvalid,
        ),
      ] {
        let resp = send(
          &mut client,
          CallLi {
            id_li,
            func_li,
            arg_li,
            ..CallLi::default()
          },
        )
        .await;
        let frame = sole_frame(&resp);
        assert_eq!(frame.call_id, 0, "{case}");
        assert_eq!(frame.state, state, "{case}");
      }

      for (id_li, arg_len, answer_len, state) in [
        (vec![1], 0, 0, State::ArgsInvalid),
        (vec![1, 2], 0, 1, State::ArgsInvalid),
        (vec![1], 0, 5, State::BatchLimit),
        (vec![1], 2, 4, State::BatchLimit),
        (vec![1], 1, 4, State::Ok),
      ] {
        let resp = send(
          &mut client,
          CallLi {
            func_li: vec![2; id_li.len()],
            arg_li: vec![vec![0; arg_len]; id_li.len()],
            id_li,
            extra_li: vec![CallExtra::new(
              ExtraKind::CaptchaAnswer,
              vec![0xff; answer_len],
            )],
          },
        )
        .await;
        assert_eq!(sole_frame(&resp).state, state);
      }

      // Both limits are inclusive. Calls may finish in either order.
      let resp = send(
        &mut client,
        CallLi {
          id_li: vec![1, 2],
          func_li: vec![2, 2],
          arg_li: vec![vec![0; 4], vec![0; 1]],
          ..CallLi::default()
        },
      )
      .await;
      assert_unary(&resp.body, &[(1, "fast"), (2, "fast")]);
    },
  );
}

#[test]
fn extractor_error_is_reused_per_batch() {
  EXTRACT_CNT.with(|cnt| cnt.set(0));
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    client.send(&rpc_req("x", &[], &[15, 15, 15])).await;
    let resp = client.recv_response().await;
    let mut frame_li = decode_frame_li(&resp.body).expect("frames");
    assert_eq!(frame_li.len(), 3);
    frame_li.sort_unstable_by_key(|frame| frame.call_id);
    for (frame, id) in frame_li.iter().zip(1..=3) {
      assert_eq!(frame.call_id, id);
      assert_eq!(frame.state, State::NeedSignin);
      assert!(frame.payload.is_empty());
    }
    assert_eq!(
      EXTRACT_CNT.with(|cnt| cnt.get()),
      1,
      "a failed extraction is shared instead of retried"
    );
  });
}

#[test]
fn extractor_failure_flows_through_question_mark() {
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    // A `Result<R, BizErr>` business function forwards the extractor status.
    client.send(&rpc_req("x", &[], &[20])).await;
    let resp = client.recv_response().await;
    let frame = sole_frame(&resp);
    assert_eq!(frame.state, State::NeedSignin);

    let resp = batch(&mut client, &[20]).await;
    assert_unary(&resp.body, &[(1, "alice")]);

    // A business error still travels as an `Err` frame.
    let resp = batch(&mut client, &[21]).await;
    let frame = sole_frame(&resp);
    assert_eq!(frame.state, State::Err);
    assert_eq!(
      icode::decode::<BizErr>(frame.payload).expect("biz error"),
      BizErr::Locked
    );
  });
}

#[test]
fn cancelled_extractor_owner_fails_the_slot() {
  EXTRACT_CNT.with(|cnt| cnt.set(0));
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    let resp = batch(&mut client, &[22]).await;
    let frame = sole_frame(&resp);
    assert_eq!(frame.state, State::Internal);
    assert_eq!(
      EXTRACT_CNT.with(|cnt| cnt.get()),
      1,
      "the waiter reused the owner's failed slot"
    );
  });
}

#[test]
fn cancelled_extractor_waiter_does_not_break_the_slot() {
  EXTRACT_CNT.with(|cnt| cnt.set(0));
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    let resp = batch(&mut client, &[23]).await;
    assert_unary(&resp.body, &[(1, "alice")]);
    assert_eq!(
      EXTRACT_CNT.with(|cnt| cnt.get()),
      1,
      "the cancelled waiter did not start a second extraction"
    );
  });
}

#[test]
fn set_header_and_status_reach_the_wire() {
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    let resp = batch(&mut client, &[19]).await;
    assert_eq!(resp.status, 201);
    assert_eq!(resp.header("x-demo"), Some("1"));
    assert_unary(&resp.body, &[(1, "created")]);
  });
}

#[test]
fn bodyless_status_keeps_the_connection_aligned() {
  with_rpc(RpcService::new(Api::default()), async |mut client| {
    let resp = batch(&mut client, &[24]).await;
    assert_eq!(resp.status, 204);
    assert!(resp.body.is_empty(), "204 carries no body");

    // A bodyless status must not swallow the next response on this connection.
    let resp = batch(&mut client, &[2]).await;
    assert_eq!(resp.status, 200);
    assert_unary(&resp.body, &[(1, "fast")]);
  });
}

#[test]
fn dropped_write_head_task_releases_the_barrier() {
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    let (listener, addr) = listen(&driver);
    let flag = ShutdownFlag::new();
    let app = Router::new().put("/rpc", RpcService::new(Api::default()));
    let srv = Server::with_listener(listener)
      .cfg(SrvCfg::new().with_drain_timeout(Duration::from_millis(50)))
      .with_shutdown_flag(flag);
    let task = spawn_local(async move { srv.serve(app).await });

    let mut client = connect(&driver, addr).await;
    // The head writer drops its sender and then never finishes. The response
    // head must still leave, which only `Drop` can do here.
    client.send(&rpc_req("x", USER, &[18])).await;
    let head = client.recv_head().await;
    let head = from_utf8(head).expect("head is UTF-8");
    assert!(
      head.lines().any(
        |line| line.to_ascii_lowercase().starts_with("set-cookie:") && line.contains("sid=early")
      ),
      "head reached the wire: {head}"
    );

    drop(client);
    driver.inject_signal(SignalKind::Terminate);
    // The cancelled call task keeps no sender once the executor drops it.
    drop(task);
  });
}
