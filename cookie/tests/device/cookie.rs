//! End-to-end behaviour of the device cookie middleware and extractor.

use std::rc::Rc;

use hio_http_base::b64;
use hio_srv::Router;
use hio_test_http::{Resp, run_once};
use hix::{Ctx, FrameTx, RpcHandler, RpcService, State};
use hix_cookie::{CookieDomain, CookieErr, CookieI, DeviceId};
use hix_test::{rpc_req, sole_frame};

/// Test dispatcher: reports the resolved device id and its flags.
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(dev) => {
        let text = format!(
          "{}:{}:{}",
          dev.as_b64(),
          u8::from(dev.is_new()),
          u8::from(dev.is_renew())
        );
        let _ = tx.ok(&text).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn request(cfg: CookieI, host: &str, field_li: &[(&str, &str)]) -> Resp {
  let app = Router::new().put("/rpc", RpcService::new(Api)).layer(cfg);
  run_once(app, &rpc_req(host, field_li, &[1]))
}

fn host_only(field_li: &[(&str, &str)]) -> Resp {
  request(
    CookieI::new().with_domain(CookieDomain::HOST_ONLY),
    "example.com",
    field_li,
  )
}

/// Decode the only Set-Cookie field into its id, issue day and attributes.
fn device_cookie(resp: &Resp) -> (&str, &str, &str) {
  let mut field = resp
    .field_li
    .iter()
    .filter(|(key, _)| key.eq_ignore_ascii_case("set-cookie"));
  let (_, line) = field.next().expect("device cookie");
  assert!(field.next().is_none(), "one device cookie");
  let (value, attr) = line
    .strip_prefix("i=")
    .expect("device cookie name")
    .split_once(';')
    .expect("device cookie attributes");
  let (id, day) = value.split_at_checked(22).expect("id prefix");
  assert_eq!(day.len(), 4, "22 id and 4 day characters: {value}");
  b64::decode_exact::<16>(id).expect("base64url id");
  b64::decode_exact::<3>(day).expect("base64url day");
  (id, day, attr)
}

fn report(resp: &Resp) -> String {
  let frame = sole_frame(resp);
  assert_eq!(frame.state, State::Ok);
  icode::decode(frame.payload).expect("device report")
}

#[test]
fn cookie_issues_once_and_reuses() {
  let first = host_only(&[]);
  assert_eq!(first.status, 200);
  let (id, day, attr) = device_cookie(&first);
  for expected in [
    "Max-Age=34560000",
    "Secure",
    "Path=/",
    "Partitioned",
    "HttpOnly",
  ] {
    assert!(
      attr.split(';').any(|item| item == expected),
      "missing {expected}: {attr}"
    );
  }
  assert!(!attr.contains("Domain="), "host-only cookie");
  assert_eq!(report(&first), format!("{id}:1:0"));

  // RFC 6265 allows quotes. A malformed duplicate must not hide a later valid id.
  let plain = format!("i={id}{day}");
  let quoted = format!("i=\"{id}{day}\"");
  let live = [("Cookie", plain.as_str())];
  let duplicate = [("Cookie", "i=AAAA"), ("Cookie", quoted.as_str())];
  for field_li in [&live[..], &duplicate[1..], &duplicate] {
    let resp = host_only(field_li);
    assert!(
      resp.header("set-cookie").is_none(),
      "reissued: {field_li:?}"
    );
    assert_eq!(report(&resp), format!("{id}:0:0"), "{field_li:?}");
  }
}

#[test]
fn cookie_renews_stale_future_or_missing_day() {
  let first = host_only(&[]);
  let (id, ..) = device_cookie(&first);

  // Day zero, the largest future day, and a bare id all need a fresh day.
  for day in ["AAAA", "____", ""] {
    let old = format!("{id}{day}");
    let resp = host_only(&[("Cookie", &format!("i={old}"))]);
    let (renewed, new_day, _) = device_cookie(&resp);
    assert_eq!(renewed, id, "id changed: {old}");
    assert_ne!(new_day, day, "day was not rewritten");
    assert_eq!(report(&resp), format!("{id}:0:1"), "{old}");
  }
}

#[test]
fn cookie_reissues_malformed_id() {
  // A two-byte character straddles the id/day split in an otherwise full value.
  let non_ascii = format!("{}éAAA", "A".repeat(21));
  assert_eq!(non_ascii.len(), 26);
  for bad in ["AAAA", &non_ascii] {
    let resp = host_only(&[("Cookie", &format!("i={bad}"))]);
    let (id, ..) = device_cookie(&resp);
    assert_eq!(report(&resp), format!("{id}:1:0"), "{bad}");
  }
}

#[test]
fn cookie_name_validation() {
  assert!(CookieI::new().with_name("sid").is_ok());
  for name in ["bad name", ""] {
    assert!(
      matches!(CookieI::new().with_name(name), Err(CookieErr::BadName)),
      "{name:?}"
    );
  }
}

#[test]
fn cookie_domain_policy() {
  // Auto keeps two labels and removes the port. Fixed lowercases the domain.
  let fixed = CookieDomain::fixed("Example.ORG").expect("valid domain");
  for (cfg, host, domain) in [
    (CookieI::new(), "a.example.com", "example.com"),
    (CookieI::new(), "example.com:8443", "example.com"),
    (
      CookieI::new().with_domain(fixed),
      "a.example.com",
      "example.org",
    ),
  ] {
    let resp = request(cfg, host, &[]);
    let (_, _, attr) = device_cookie(&resp);
    assert!(
      attr.contains(&format!("Domain={domain};")),
      "host {host}: {attr}"
    );
  }

  // Invalid hosts, IP addresses and hosts without a registrable domain.
  for host in [
    "localhost",
    "sub.localhost",
    "127.0.0.1:8080",
    "[::1]:8080",
    "single",
    "foo.127.0.0.1",
    "a.b; Domain=evil.com",
    "bad;evil.example.com",
  ] {
    let resp = request(CookieI::new(), host, &[]);
    let (_, _, attr) = device_cookie(&resp);
    assert!(!attr.contains("Domain="), "host {host}: {attr}");
  }

  let cfg = CookieI::new().with_domain(CookieDomain::HOST_ONLY);
  let resp = request(cfg, "a.example.com", &[]);
  let (_, _, attr) = device_cookie(&resp);
  assert!(!attr.contains("Domain="), "host-only cookie: {attr}");
}

#[test]
fn tld_level_one_is_rejected_not_widened() {
  for level in [0, 1] {
    assert!(
      matches!(
        CookieI::new().with_tld_level(level),
        Err(CookieErr::BadTldLevel)
      ),
      "level {level}"
    );
  }
  let cfg = CookieI::new().with_tld_level(2).expect("level 2 is legal");
  let resp = request(cfg, "a.example.com", &[]);
  let (_, _, attr) = device_cookie(&resp);
  assert!(
    attr.contains("Domain=example.com;"),
    "level 2 still emits the parent domain: {attr}"
  );
}
