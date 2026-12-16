//! End-to-end tests for structured RPC call logs, per-frame stream logs and timeouts.

use core::{cell::RefCell, future::pending, mem::take, time::Duration};
use std::{rc::Rc, sync::OnceLock, thread};

use hio_exec::{Executor, sleep, spawn_local, yield_now};
use hio_mock::MockDriver;
use hio_signal::ShutdownFlag;
use hio_srv::{Router, Server, SrvCfg};
use hio_srv_mw::RealIp;
use hio_test_http::{connect, listen, request};
use hio_trait::DriverCfg;
use hix::{
  ApiErr, ArgBuf, CALL_TARGET, Ctx, FrameTx, FuncMeta, LogArg, RpcCfg, RpcHandler, RpcService,
  SetCookie, State, decode_frame_li,
};
use hix_test::{encode_batch, encode_call, sole_frame};
use log::{Level, LevelFilter, Log, Metadata, Record, kv::Key};

/// Captured log record fields on the calling thread.
#[derive(Debug, Clone)]
struct LogEntry {
  level: Level,
  target: String,
  file: Option<String>,
  line: Option<u32>,
  msg: String,
  ip: Option<String>,
  req: Option<String>,
  byte: Option<u64>,
  item: Option<u64>,
  limit_ms: Option<u64>,
  slow: Option<bool>,
}

thread_local! {
  static RECORD_LI: RefCell<Vec<LogEntry>> = const { RefCell::new(Vec::new()) };
}

static INIT: OnceLock<()> = OnceLock::new();

struct Capture;

impl Log for Capture {
  fn enabled(&self, meta: &Metadata<'_>) -> bool {
    meta.target() != "hix::internal" || meta.level() == Level::Error
  }

  fn log(&self, record: &Record<'_>) {
    let kvs = record.key_values();
    let get_str = |k: &str| kvs.get(Key::from_str(k)).map(|v| v.to_string());
    let entry = LogEntry {
      level: record.level(),
      target: record.target().to_owned(),
      file: record.file().map(str::to_owned),
      line: record.line(),
      msg: record.args().to_string(),
      ip: get_str("ip"),
      req: get_str("req"),
      byte: kvs.get(Key::from_str("byte")).and_then(|v| v.to_u64()),
      item: kvs.get(Key::from_str("item")).and_then(|v| v.to_u64()),
      limit_ms: kvs.get(Key::from_str("limit_ms")).and_then(|v| v.to_u64()),
      slow: kvs.get(Key::from_str("slow")).and_then(|v| v.to_bool()),
    };
    RECORD_LI.with_borrow_mut(|li| li.push(entry));
  }

  fn flush(&self) {}
}

fn with_capture(run: impl AsyncFnOnce(Rc<MockDriver>)) {
  INIT.get_or_init(|| {
    log::set_logger(&Capture).expect("capture logger installs once");
  });
  log::set_max_level(LevelFilter::Info);
  RECORD_LI.with_borrow_mut(Vec::clear);
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(run(driver));
}

fn take_log_li() -> Vec<LogEntry> {
  RECORD_LI.with_borrow_mut(take)
}

async fn settled_log_li() -> Vec<LogEntry> {
  for _ in 0..8 {
    yield_now().await;
  }
  take_log_li()
}

#[derive(Debug, icode::Encode, icode::Decode)]
struct LoginArg {
  mail: String,
  pwd: String,
  blob: Vec<u8>,
}

fn log_login(buf: &mut ArgBuf, v: &LoginArg) {
  let mut s = buf.scope();
  s.field("mail", |b| b.str_val(&v.mail));
  s.redacted("pwd");
  s.field("blob", |b| b.byte_val(&v.blob));
}

fn fmt_str_item(buf: &mut ArgBuf, v: &String) {
  buf.str_val(v);
}

struct LogApi;

impl RpcHandler for LogApi {
  fn func_meta(&self, func_id: u32) -> &'static FuncMeta {
    match func_id {
      1 => &FuncMeta {
        name: Some("auth::login"),
        target: "hix::auth",
        file: Some("src/api/auth.rs"),
        line: Some(42),
        ..FuncMeta::DEFAULT
      },
      2 => &FuncMeta {
        name: Some("auth::slow"),
        target: "hix::auth",
        file: Some("src/api/auth.rs"),
        line: Some(60),
        ..FuncMeta::DEFAULT
      },
      3 => &FuncMeta {
        name: Some("chat::stream"),
        target: "hix::chat",
        file: Some("src/api/chat.rs"),
        line: Some(15),
        is_stream: true,
        ..FuncMeta::DEFAULT
      },
      4 => &FuncMeta {
        name: Some("auth::hang_head"),
        target: "hix::auth",
        file: Some("src/api/auth.rs"),
        line: Some(80),
        writes_head: true,
        ..FuncMeta::DEFAULT
      },
      5 => &FuncMeta {
        name: Some("chat::hang_stream"),
        target: "hix::chat",
        file: Some("src/api/chat.rs"),
        line: Some(30),
        is_stream: true,
        ..FuncMeta::DEFAULT
      },
      6 => &FuncMeta {
        target: "hix::internal",
        ..FuncMeta::DEFAULT
      },
      _ => &FuncMeta::DEFAULT,
    }
  }

  async fn call(&self, ctx: Rc<Ctx>, func_id: u32, _call_id: u32, arg: Vec<u8>, tx: FrameTx) {
    match func_id {
      1 => {
        let a0 = match icode::decode::<LoginArg>(&arg) {
          Ok(v) => v,
          Err(err) => {
            tx.log_err(State::ArgsInvalid, |b| b.display_val(&err));
            let _ = tx.send_status(State::ArgsInvalid).await;
            return;
          }
        };
        tx.log_arg(|b| log_login(b, &a0));
        let ok = a0.pwd != "bad";
        if !ok {
          tx.log_err(State::Err, |b| b.raw("BadPassword"));
        }
        let res: hix::Result<String, String> = if ok {
          Ok(a0.mail)
        } else {
          Err(ApiErr::Biz("BadPassword".to_owned()))
        };
        let _ = tx.reply(res).await;
        tx.log_arg_late(|b| {
          let a0 = icode::decode::<LoginArg>(&arg).expect("validated login");
          log_login(b, &a0);
        });
      }
      2 => {
        let a0 = icode::decode::<LoginArg>(&arg).expect("login");
        tx.log_arg(|b| log_login(b, &a0));
        thread::sleep(Duration::from_millis(4));
        let _ = tx.ok(&"done").await;
        tx.log_arg_late(|b| log_login(b, &a0));
      }
      3 => {
        let stream = tx.stream_tx_fmt::<String>(fmt_str_item);
        for item in ["alpha", "beta", "gamma"] {
          if stream.send(&item.to_owned()).await.is_err() {
            return;
          }
          sleep(Duration::from_millis(2)).await;
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _cookie = SetCookie::new(Rc::clone(&ctx));
        pending::<()>().await;
      }
      5 => {
        let stream = tx.stream_tx_fmt::<String>(fmt_str_item);
        for idx in 0..10_000 {
          if stream.send(&format!("chunk-{idx}")).await.is_err() {
            return;
          }
          sleep(Duration::from_millis(1)).await;
        }
      }
      6 => {
        tx.log_arg(|_| panic!("Info is disabled"));
        tx.log_err(State::Internal, |b| b.raw("unavailable"));
        let _ = tx.send_status(State::Internal).await;
        tx.log_arg_late(|b| b.byte_len(arg.len()));
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

async fn send_rpc(
  driver: &Rc<MockDriver>,
  svc: RpcService<LogApi>,
  body: &[u8],
) -> hio_test_http::Resp {
  let (listener, addr) = listen(driver);
  let flag = ShutdownFlag::new();
  let app = Router::new()
    .put("/rpc", svc)
    .layer(RealIp::new().trusted());
  let srv = Server::with_listener(listener)
    .cfg(SrvCfg::new().with_drain_timeout(Duration::from_millis(50)))
    .with_shutdown_flag(flag.clone());
  let task = spawn_local(async move { srv.serve(app).await });
  let mut client = connect(driver, addr).await;
  let req = request("PUT", "/rpc", "x", &[("x-real-ip", "198.51.100.7")], body);
  client.send(&req).await;
  let resp = client.recv_response().await;
  flag.set();
  drop(client);
  let _ = task.await;
  resp
}

#[test]
fn unary_call_logs_name_args_redaction_and_real_ip() {
  with_capture(async |driver| {
    let body = encode_call(
      1,
      1,
      icode::encode(&LoginArg {
        mail: "alice@example.com".to_owned(),
        pwd: "secret-password".to_owned(),
        blob: vec![0u8; 4096],
      }),
    );
    let resp = send_rpc(&driver, RpcService::new(LogApi), &body).await;
    assert_eq!(resp.status, 200);
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1, "log_li: {log_li:?}");
    let entry = &log_li[0];
    assert_eq!(entry.level, Level::Info);
    assert_eq!(entry.target, "hix::auth");
    assert_eq!(entry.file.as_deref(), Some("src/api/auth.rs"));
    assert_eq!(entry.line, Some(42));
    assert_eq!(entry.ip.as_deref(), Some("198.51.100.7"));
    assert!(entry.req.as_deref().is_some_and(|r| r.ends_with(".1")));
    assert!(
      entry
        .msg
        .starts_with(r#"auth::login(mail="alice@example.com", pwd=***, blob=<bytes:4096>) ok "#),
      "msg: {}",
      entry.msg
    );
  });
}

#[test]
fn on_error_or_slow_and_never_policies_behave_as_configured() {
  with_capture(async |driver| {
    // 1. Fast Ok with OnErrorOrSlow omits arguments.
    let ok_body = encode_call(
      1,
      1,
      icode::encode(&LoginArg {
        mail: "ok@example.com".to_owned(),
        pwd: "good".to_owned(),
        blob: vec![1, 2],
      }),
    );
    let svc = RpcService::new(LogApi).with_cfg(RpcCfg {
      log_arg: LogArg::OnErrorOrSlow,
      slow_threshold: Some(Duration::from_millis(3)),
      ..RpcCfg::default()
    });
    let _ = send_rpc(&driver, svc, &ok_body).await;
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Info);
    assert!(
      log_li[0].msg.starts_with("auth::login ok "),
      "fast Ok should omit args: {}",
      log_li[0].msg
    );

    // 2. Business error with OnErrorOrSlow re-decodes and logs arguments.
    let err_body = encode_call(
      2,
      1,
      icode::encode(&LoginArg {
        mail: "bad@example.com".to_owned(),
        pwd: "bad".to_owned(),
        blob: vec![1, 2, 3],
      }),
    );
    let svc = RpcService::new(LogApi).with_cfg(RpcCfg {
      log_arg: LogArg::OnErrorOrSlow,
      ..RpcCfg::default()
    });
    let _ = send_rpc(&driver, svc, &err_body).await;
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Warn);
    assert!(
      log_li[0].msg.starts_with(
        r#"auth::login(mail="bad@example.com", pwd=***, blob=<bytes:3>) err=BadPassword "#
      ),
      "err log: {}",
      log_li[0].msg
    );

    // 3. Slow Ok with OnErrorOrSlow upgrades to Warn and logs arguments.
    let svc = RpcService::new(LogApi).with_cfg(RpcCfg {
      log_arg: LogArg::OnErrorOrSlow,
      slow_threshold: Some(Duration::from_millis(2)),
      ..RpcCfg::default()
    });
    let slow_body = encode_call(
      3,
      2,
      icode::encode(&LoginArg {
        mail: "slow@example.com".to_owned(),
        pwd: "pw".to_owned(),
        blob: vec![],
      }),
    );
    let _ = send_rpc(&driver, svc, &slow_body).await;
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Warn);
    assert_eq!(log_li[0].slow, Some(true));
    assert!(
      log_li[0]
        .msg
        .starts_with(r#"auth::slow(mail="slow@example.com", pwd=***, blob=<bytes:0>) ok "#),
      "slow log: {}",
      log_li[0].msg
    );

    // 4. Never policy skips arguments even on error.
    let svc = RpcService::new(LogApi).with_cfg(RpcCfg {
      log_arg: LogArg::Never,
      ..RpcCfg::default()
    });
    let _ = send_rpc(&driver, svc, &err_body).await;
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Warn);
    assert!(
      log_li[0].msg.starts_with("auth::login err=BadPassword "),
      "never log: {}",
      log_li[0].msg
    );
  });
}

#[test]
fn decode_miss_func_and_batch_errors_are_logged() {
  with_capture(async |driver| {
    // Empty body -> batch error.
    let _ = send_rpc(&driver, RpcService::new(LogApi), &[]).await;
    let log_li = take_log_li();
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Warn);
    assert_eq!(log_li[0].target, CALL_TARGET);
    assert!(log_li[0].req.as_deref().is_some_and(|r| r.ends_with(".0")));
    assert!(
      log_li[0].msg.contains("batch args_invalid(empty body)"),
      "{}",
      log_li[0].msg
    );

    // Bad arg bytes -> ArgsInvalid.
    let bad_arg = encode_call(1, 1, vec![0xff, 0xff]);
    let svc = RpcService::new(LogApi).with_cfg(RpcCfg {
      log_arg_max: 4,
      ..RpcCfg::default()
    });
    let _ = send_rpc(&driver, svc, &bad_arg).await;
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Warn);
    assert!(
      log_li[0].msg.contains("auth::login args_invalid(") && log_li[0].msg.contains("...)"),
      "{}",
      log_li[0].msg
    );

    // Error-only filters must keep the lazy arguments and internal error detail.
    let internal = encode_call(1, 6, vec![1, 2]);
    let _ = send_rpc(&driver, RpcService::new(LogApi), &internal).await;
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Error);
    assert!(
      log_li[0]
        .msg
        .starts_with("fn#6(<bytes:2>) internal(unavailable) "),
      "{log_li:?}"
    );

    // Unknown func_id -> MissFunc.
    let miss = encode_batch(&[999]);
    let _ = send_rpc(&driver, RpcService::new(LogApi), &miss).await;
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Warn);
    assert!(
      log_li[0].msg.starts_with("fn#999 miss_func "),
      "{}",
      log_li[0].msg
    );
  });
}

#[test]
fn unary_timeout_releases_head_barrier_and_logs_warn() {
  with_capture(async |driver| {
    let body = encode_batch(&[4]);
    for cancel in [false, true] {
      let svc = RpcService::new(LogApi).with_cfg(RpcCfg {
        call_timeout: Some(Duration::from_millis(5)),
        cancel_on_close: cancel,
        ..RpcCfg::default()
      });
      let resp = send_rpc(&driver, svc, &body).await;
      assert_eq!(resp.status, 200);
      let frame = sole_frame(&resp);
      assert_eq!(frame.call_id, 1);
      assert_eq!(frame.state, State::Timeout);

      let log_li = settled_log_li().await;
      assert_eq!(log_li.len(), 1, "log_li: {log_li:?}");
      assert_eq!(log_li[0].level, Level::Warn);
      assert_eq!(log_li[0].limit_ms, Some(5));
      assert!(
        log_li[0].msg.starts_with("auth::hang_head timeout "),
        "msg: {}",
        log_li[0].msg
      );
    }
  });
}

#[test]
fn stream_logs_every_frame_in_readable_format_and_respects_toggle() {
  with_capture(async |driver| {
    let body = encode_batch(&[3]);
    let resp = send_rpc(&driver, RpcService::new(LogApi), &body).await;
    assert_eq!(resp.status, 200);
    let frame_li = decode_frame_li(&resp.body).expect("frames");
    assert_eq!(frame_li.len(), 4);

    let log_li = settled_log_li().await;
    assert_eq!(
      log_li.len(),
      4,
      "expected 3 frames + 1 summary, got: {log_li:?}"
    );
    for (entry, prefix) in log_li.iter().zip([
      r#"chat::stream frame#1 "alpha" +"#,
      r#"chat::stream frame#2 "beta" +"#,
      r#"chat::stream frame#3 "gamma" +"#,
    ]) {
      assert!(entry.msg.starts_with(prefix), "{}", entry.msg);
    }
    assert_eq!(log_li[0].file.as_deref(), Some("src/api/chat.rs"));
    assert_eq!(log_li[0].line, Some(15));
    assert!(log_li[0].byte.is_some_and(|b| b > 0));

    let end = &log_li[3];
    assert_eq!(end.level, Level::Info);
    assert_eq!(end.item, Some(3));
    assert!(
      end.msg.starts_with("chat::stream stream_end "),
      "summary: {}",
      end.msg
    );

    // Disabling per-frame logs leaves only the terminal summary.
    let svc = RpcService::new(LogApi).with_cfg(RpcCfg {
      log_stream_frame: false,
      ..RpcCfg::default()
    });
    let _ = send_rpc(&driver, svc, &body).await;
    let log_li = settled_log_li().await;
    assert_eq!(log_li.len(), 1, "log_li: {log_li:?}");
    assert_eq!(log_li[0].item, Some(3));
    assert!(log_li[0].msg.starts_with("chat::stream stream_end "));
  });
}

#[test]
fn cancel_on_close_aborts_stalled_stream_and_logs_warn() {
  with_capture(async |driver| {
    let (listener, addr) = listen(&driver);
    let flag = ShutdownFlag::new();
    // Closing first must cancel the timeout and produce just one terminal log.
    let svc = RpcService::new(LogApi).with_cfg(RpcCfg {
      cancel_on_close: true,
      stream_timeout: Some(Duration::from_secs(1)),
      log_stream_frame: false,
      ..RpcCfg::default()
    });
    let app = Router::new().put("/rpc", svc);
    let srv = Server::with_listener(listener)
      .cfg(SrvCfg::new().with_drain_timeout(Duration::from_millis(50)))
      .with_shutdown_flag(flag.clone());
    let task = spawn_local(async move { srv.serve(app).await });

    let mut client = connect(&driver, addr).await;
    let body = encode_batch(&[5]);
    client.send(&request("PUT", "/rpc", "x", &[], &body)).await;
    let head_bytes = client.recv_head().await;
    assert!(!head_bytes.is_empty());
    sleep(Duration::from_millis(2)).await;
    drop(client);
    let mut log_li = Vec::new();
    for _ in 0..64 {
      log_li = take_log_li();
      if !log_li.is_empty() {
        break;
      }
      sleep(Duration::from_millis(2)).await;
    }
    flag.set();
    let _ = task.await;
    log_li.extend(settled_log_li().await);
    assert_eq!(log_li.len(), 1, "{log_li:?}");
    assert_eq!(log_li[0].level, Level::Warn);
    assert!(log_li[0].msg.contains("aborted"), "{log_li:?}");
  });
}

#[test]
fn nested_argument_truncation() {
  let mut buf = ArgBuf::new(64);
  buf.struct_val("Outer", |f| {
    f.field("a", |b| {
      b.struct_val("Inner", |f2| {
        f2.field("x", |b2| b2.display_val(&1));
        f2.field("y", |b2| b2.display_val(&2));
      });
    });
    f.field("text", |b| b.str_val(&"a".repeat(200)));
  });
  let rendered = buf.finish();
  assert!(
    rendered.starts_with("Outer{a=Inner{x=1, y=2}, text=\"aaa"),
    "{rendered}"
  );
  assert!(rendered.ends_with("..."), "{rendered}");
}
