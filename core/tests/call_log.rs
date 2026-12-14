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
  ApiErr, ArgBuf, CALL_TARGET, CallLi, Ctx, FrameTx, FuncMeta, LogArg, RpcHandler, RpcService,
  SetCookie, State, decode_frame_li, is_sensitive_name,
};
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
  fn enabled(&self, _meta: &Metadata<'_>) -> bool {
    true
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

fn init_capture(filter: LevelFilter) {
  INIT.get_or_init(|| {
    log::set_logger(&Capture).expect("capture logger installs once");
  });
  log::set_max_level(filter);
  RECORD_LI.with_borrow_mut(Vec::clear);
}

type CallItem = (u32, u32, Vec<u8>);

fn take_log_li() -> Vec<LogEntry> {
  RECORD_LI.with_borrow_mut(take)
}

fn encode_call_li(item_li: &[CallItem]) -> Vec<u8> {
  let mut id_li = Vec::with_capacity(item_li.len());
  let mut func_li = Vec::with_capacity(item_li.len());
  let mut arg_li = Vec::with_capacity(item_li.len());
  for (call_id, func_id, arg) in item_li {
    id_li.push(*call_id);
    func_li.push(*func_id);
    arg_li.push(arg.clone());
  }
  icode::encode(&CallLi {
    id_li,
    func_li,
    arg_li,
  })
}

#[derive(Debug, icode::Encode, icode::Decode)]
struct LoginArg {
  mail: String,
  pwd: String,
  blob: Vec<u8>,
}

fn fmt_login_arg(buf: &mut ArgBuf, v: &LoginArg) {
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
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 4
  }

  fn func_meta(&self, func_id: u32) -> Option<FuncMeta> {
    match func_id {
      1 => Some(FuncMeta {
        name: "auth::login",
        target: "hix::auth",
        file: Some("src/api/auth.rs"),
        line: Some(42),
        is_stream: false,
      }),
      2 => Some(FuncMeta {
        name: "auth::slow",
        target: "hix::auth",
        file: Some("src/api/auth.rs"),
        line: Some(60),
        is_stream: false,
      }),
      3 => Some(FuncMeta {
        name: "chat::stream",
        target: "hix::chat",
        file: Some("src/api/chat.rs"),
        line: Some(15),
        is_stream: true,
      }),
      4 => Some(FuncMeta {
        name: "auth::hang_head",
        target: "hix::auth",
        file: Some("src/api/auth.rs"),
        line: Some(80),
        is_stream: false,
      }),
      5 => Some(FuncMeta {
        name: "chat::hang_stream",
        target: "hix::chat",
        file: Some("src/api/chat.rs"),
        line: Some(30),
        is_stream: true,
      }),
      _ => None,
    }
  }

  async fn call(&self, ctx: Rc<Ctx>, func_id: u32, _call_id: u32, arg: Vec<u8>, tx: FrameTx) {
    match func_id {
      1 => {
        let a0 = match icode::decode::<LoginArg>(&arg) {
          Ok(v) => v,
          Err(err) => {
            if tx.wants_err_log("hix::auth") {
              tx.set_err_log(err.to_string());
            }
            let _ = tx.send_status(State::ArgsInvalid).await;
            return;
          }
        };
        if tx.wants_arg_eager("hix::auth") {
          let mut buf = tx.arg_buf();
          fmt_login_arg(&mut buf, &a0);
          tx.set_arg_log(buf.finish());
        }
        let ok = a0.pwd != "bad";
        if !ok && tx.wants_err_log("hix::auth") {
          tx.set_err_log("BadPassword".to_owned());
        }
        let res: hix::Result<String, String> = if ok {
          Ok(a0.mail)
        } else {
          Err(ApiErr::Biz("BadPassword".to_owned()))
        };
        let _ = tx.reply(res).await;
        if tx.wants_arg_late("hix::auth", !ok)
          && let Ok(a0) = icode::decode::<LoginArg>(&arg)
        {
          let mut buf = tx.arg_buf();
          fmt_login_arg(&mut buf, &a0);
          tx.set_arg_log(buf.finish());
        }
      }
      2 => {
        if let Ok(a0) = icode::decode::<LoginArg>(&arg)
          && tx.wants_arg_eager("hix::auth")
        {
          let mut buf = tx.arg_buf();
          fmt_login_arg(&mut buf, &a0);
          tx.set_arg_log(buf.finish());
        }
        thread::sleep(Duration::from_millis(4));
        let _ = tx.ok(&"done".to_owned()).await;
        if tx.wants_arg_late("hix::auth", false)
          && let Ok(a0) = icode::decode::<LoginArg>(&arg)
        {
          let mut buf = tx.arg_buf();
          fmt_login_arg(&mut buf, &a0);
          tx.set_arg_log(buf.finish());
        }
      }
      3 => {
        if tx.wants_arg_eager("hix::chat") {
          tx.set_arg_log(String::new());
        }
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
  init_capture(LevelFilter::Info);
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    let body = encode_call_li(&[(
      1,
      1,
      icode::encode(&LoginArg {
        mail: "alice@example.com".to_owned(),
        pwd: "secret-password".to_owned(),
        blob: vec![0u8; 4096],
      }),
    )]);
    let resp = send_rpc(&driver, RpcService::new(LogApi), &body).await;
    assert_eq!(resp.status, 200);
    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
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
  init_capture(LevelFilter::Info);
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    // 1. Fast Ok with OnErrorOrSlow omits arguments.
    let ok_body = encode_call_li(&[(
      1,
      1,
      icode::encode(&LoginArg {
        mail: "ok@example.com".to_owned(),
        pwd: "good".to_owned(),
        blob: vec![1, 2],
      }),
    )]);
    let svc = RpcService::new(LogApi)
      .with_log_arg(LogArg::OnErrorOrSlow)
      .with_slow_threshold(Some(Duration::from_millis(3)));
    let _ = send_rpc(&driver, svc, &ok_body).await;
    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Info);
    assert!(
      log_li[0].msg.starts_with("auth::login ok "),
      "fast Ok should omit args: {}",
      log_li[0].msg
    );

    // 2. Business error with OnErrorOrSlow re-decodes and logs arguments.
    let err_body = encode_call_li(&[(
      2,
      1,
      icode::encode(&LoginArg {
        mail: "bad@example.com".to_owned(),
        pwd: "bad".to_owned(),
        blob: vec![1, 2, 3],
      }),
    )]);
    let svc = RpcService::new(LogApi).with_log_arg(LogArg::OnErrorOrSlow);
    let _ = send_rpc(&driver, svc, &err_body).await;
    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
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
    let svc = RpcService::new(LogApi)
      .with_log_arg(LogArg::OnErrorOrSlow)
      .with_slow_threshold(Some(Duration::from_millis(2)));
    let slow_body = encode_call_li(&[(
      3,
      2,
      icode::encode(&LoginArg {
        mail: "slow@example.com".to_owned(),
        pwd: "pw".to_owned(),
        blob: vec![],
      }),
    )]);
    let _ = send_rpc(&driver, svc, &slow_body).await;
    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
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
    let svc = RpcService::new(LogApi).with_log_arg(LogArg::Never);
    let _ = send_rpc(&driver, svc, &err_body).await;
    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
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
  init_capture(LevelFilter::Info);
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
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
    let bad_arg = encode_call_li(&[(1, 1, vec![0xff, 0xff])]);
    let _ = send_rpc(&driver, RpcService::new(LogApi), &bad_arg).await;
    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
    assert_eq!(log_li.len(), 1);
    assert_eq!(log_li[0].level, Level::Warn);
    assert!(
      log_li[0].msg.contains("auth::login args_invalid("),
      "{}",
      log_li[0].msg
    );

    // Unknown func_id -> MissFunc.
    let miss = encode_call_li(&[(1, 999, Vec::new())]);
    let _ = send_rpc(&driver, RpcService::new(LogApi), &miss).await;
    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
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
  init_capture(LevelFilter::Info);
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    let body = encode_call_li(&[(1, 4, Vec::new())]);
    let svc = RpcService::new(LogApi).with_call_timeout(Some(Duration::from_millis(5)));
    let resp = send_rpc(&driver, svc, &body).await;
    assert_eq!(resp.status, 200);
    let frame_li = decode_frame_li(&resp.body).expect("frames");
    assert_eq!(frame_li.len(), 1);
    assert_eq!(frame_li[0].call_id, 1);
    assert_eq!(frame_li[0].state, State::Timeout);

    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
    assert_eq!(log_li.len(), 1, "log_li: {log_li:?}");
    assert_eq!(log_li[0].level, Level::Warn);
    assert_eq!(log_li[0].limit_ms, Some(5));
    assert!(
      log_li[0].msg.starts_with("auth::hang_head timeout "),
      "msg: {}",
      log_li[0].msg
    );
  });
}

#[test]
fn stream_logs_every_frame_in_readable_format_and_respects_toggle() {
  init_capture(LevelFilter::Info);
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    let body = encode_call_li(&[(1, 3, Vec::new())]);
    let resp = send_rpc(&driver, RpcService::new(LogApi), &body).await;
    assert_eq!(resp.status, 200);
    let frame_li = decode_frame_li(&resp.body).expect("frames");
    assert_eq!(frame_li.len(), 4);

    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
    assert_eq!(
      log_li.len(),
      4,
      "expected 3 frames + 1 summary, got: {log_li:?}"
    );
    assert!(
      log_li[0]
        .msg
        .starts_with(r#"chat::stream frame#1 "alpha" +"#),
      "{}",
      log_li[0].msg
    );
    assert!(
      log_li[1]
        .msg
        .starts_with(r#"chat::stream frame#2 "beta" +"#),
      "{}",
      log_li[1].msg
    );
    assert!(
      log_li[2]
        .msg
        .starts_with(r#"chat::stream frame#3 "gamma" +"#),
      "{}",
      log_li[2].msg
    );
    assert_eq!(log_li[0].file.as_deref(), Some("src/api/chat.rs"));
    assert_eq!(log_li[0].line, Some(15));
    assert!(log_li[0].byte.is_some_and(|b| b > 0));

    let end = &log_li[3];
    assert_eq!(end.level, Level::Info);
    assert_eq!(end.item, Some(3));
    assert!(
      end.msg.starts_with("chat::stream() stream_end "),
      "summary: {}",
      end.msg
    );

    // Disabling per-frame logs leaves only the terminal summary.
    let svc = RpcService::new(LogApi).with_log_stream_frame(false);
    let _ = send_rpc(&driver, svc, &body).await;
    for _ in 0..8 {
      yield_now().await;
    }
    let log_li = take_log_li();
    assert_eq!(log_li.len(), 1, "log_li: {log_li:?}");
    assert_eq!(log_li[0].item, Some(3));
    assert!(log_li[0].msg.starts_with("chat::stream() stream_end "));
  });
}

#[test]
fn cancel_on_close_aborts_stalled_stream_and_logs_warn() {
  init_capture(LevelFilter::Info);
  let (driver, _wake) = MockDriver::new(&DriverCfg::new()).expect("driver");
  let exec = Executor::with_driver_clock(Rc::clone(&driver));
  exec.block_on(async move {
    let (listener, addr) = listen(&driver);
    let flag = ShutdownFlag::new();
    let app = Router::new().put("/rpc", RpcService::new(LogApi).with_cancel_on_close(true));
    let srv = Server::with_listener(listener)
      .cfg(SrvCfg::new().with_drain_timeout(Duration::from_millis(50)))
      .with_shutdown_flag(flag.clone());
    let task = spawn_local(async move { srv.serve(app).await });

    let mut client = connect(&driver, addr).await;
    let body = encode_call_li(&[(1, 5, Vec::new())]);
    client.send(&request("PUT", "/rpc", "x", &[], &body)).await;
    let head_bytes = client.recv_head().await;
    assert!(!head_bytes.is_empty());
    sleep(Duration::from_millis(2)).await;
    drop(client);
    for _ in 0..64 {
      if take_log_li().into_iter().any(|e| e.msg.contains("aborted")) {
        flag.set();
        let _ = task.await;
        return;
      }
      sleep(Duration::from_millis(2)).await;
    }
    flag.set();
    let _ = task.await;
    panic!("expected aborted stream log after client close");
  });
}

#[test]
fn arg_buf_truncation_nesting_and_sensitivity() {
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

  assert!(is_sensitive_name("pwd"));
  assert!(is_sensitive_name("user_password"));
  assert!(is_sensitive_name("api_key"));
  assert!(is_sensitive_name("authToken_token"));
  assert!(!is_sensitive_name("title"));
  assert!(!is_sensitive_name("key"));
}
