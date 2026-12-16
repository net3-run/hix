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

fn api_request(field_li: &[(&str, &str)]) -> Resp {
  request(CookieI::new(), "api.a.com", field_li)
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
  let first = api_request(&[]);
  assert_eq!(first.status, 200);
  let (id, day, attr) = device_cookie(&first);
  for expected in [
    "Max-Age=34560000",
    "Secure",
    "Path=/",
    "SameSite=Lax",
    "HttpOnly",
  ] {
    assert!(
      attr.split(';').any(|item| item == expected),
      "missing {expected}: {attr}"
    );
  }
  assert!(attr.contains("Domain=a.com;"), "{attr}");
  assert!(!attr.contains("Partitioned"), "{attr}");
  assert_eq!(report(&first), format!("{id}:1:0"));

  // RFC 6265 allows quotes. A malformed duplicate must not hide a later valid id.
  let plain = format!("i={id}{day}");
  let quoted = format!("i=\"{id}{day}\"");
  let live = [("Cookie", plain.as_str())];
  let duplicate = [("Cookie", "i=AAAA"), ("Cookie", quoted.as_str())];
  for field_li in [&live[..], &duplicate[1..], &duplicate] {
    let resp = api_request(field_li);
    assert!(
      resp.header("set-cookie").is_none(),
      "reissued: {field_li:?}"
    );
    assert_eq!(report(&resp), format!("{id}:0:0"), "{field_li:?}");
  }
}

#[test]
fn cookie_renews_stale_or_future_day() {
  let first = api_request(&[]);
  let (id, _, first_attr) = device_cookie(&first);

  for day in ["AAAA", "____"] {
    let old = format!("{id}{day}");
    let resp = api_request(&[("Cookie", &format!("i={old}"))]);
    let (renewed, new_day, attr) = device_cookie(&resp);
    assert_eq!(attr, first_attr, "same scope on renewal");
    assert_eq!(renewed, id, "id changed: {old}");
    assert_ne!(new_day, day, "day was not rewritten");
    assert_eq!(report(&resp), format!("{id}:0:1"), "{old}");
  }
}

#[test]
fn cookie_reissues_malformed_id() {
  // A two-byte character straddles the id/day split in an otherwise full value.
  let non_ascii = format!("{}éAAA", "A".repeat(21));
  let id = "AQIDBAUGBwgJCgsMDQ4PEA";
  for bad in [id, &format!("{id}!!!!"), &non_ascii] {
    let resp = api_request(&[("Cookie", &format!("i={bad}"))]);
    let (id, ..) = device_cookie(&resp);
    assert_eq!(report(&resp), format!("{id}:1:0"), "{bad}");
  }
}

#[test]
fn cookie_name_validation() {
  let cfg = CookieI::new().with_name("sid").expect("valid name");
  let resp = request(cfg, "api.a.com", &[]);
  assert!(
    resp
      .header("set-cookie")
      .expect("cookie")
      .starts_with("sid=")
  );
  for name in ["bad name", ""] {
    assert!(
      matches!(CookieI::new().with_name(name), Err(CookieErr::BadName)),
      "{name:?}"
    );
  }
}

#[test]
fn cookie_domain_policy() {
  // Automatic scope respects multi-label and private suffixes.
  for (host, domain) in [
    ("example.com:8443", "example.com"),
    ("api.example.com.cn", "example.com.cn"),
    ("API.Example.CO.UK.:443", "example.co.uk"),
    ("a.user.github.io", "user.github.io"),
  ] {
    let resp = request(CookieI::new(), host, &[]);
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
    "CO.UK",
    "github.io",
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

  for domain in [
    "CO.UK",
    "github.io",
    "localhost",
    "sub.localhost",
    "bad..name",
    "127.0.0.1",
  ] {
    assert_eq!(
      CookieDomain::fixed(domain),
      Err(CookieErr::BadDomain),
      "{domain}"
    );
  }
}

#[test]
fn cookie_uses_external_host_and_ignores_origin() {
  let origin = ("Origin", "https://ui.example.org");
  let proxy = ("X-Forwarded-Host", "Api.Example.COM.CN.:8443");
  let host = "backend.example.net";
  for (field_li, expected) in [
    (&[origin, proxy][..], "example.com.cn"),
    (&[origin][..], "example.net"),
  ] {
    let resp = request(CookieI::new(), host, field_li);
    let (_, _, attr) = device_cookie(&resp);
    assert!(attr.contains(&format!("Domain={expected};")), "{attr}");
  }
  let fixed = CookieDomain::fixed("Shop.Example.NET").expect("domain");
  let resp = request(
    CookieI::new().with_domain(fixed),
    "api.shop.example.net",
    &[],
  );
  assert!(device_cookie(&resp).2.contains("Domain=shop.example.net;"));
  let resp = request(
    CookieI::new().with_domain(CookieDomain::HOST_ONLY),
    host,
    &[proxy],
  );
  assert!(!device_cookie(&resp).2.contains("Domain="));
}

#[test]
fn ambiguous_or_invalid_forwarded_host_stays_host_only() {
  let key = "X-Forwarded-Host";
  for field_li in [
    &[(key, "api.example.com"), (key, "other.example.org")][..],
    &[(key, "api.example.com, other.example.org")],
    &[(key, "api.example.com:65536")],
    &[(key, "https://api.example.com")],
    &[(key, "127.0.0.1:443")],
    &[(key, "api.example.com; Domain=other.org")],
  ] {
    let resp = request(CookieI::new(), "backend.example.net", field_li);
    let (_, _, attr) = device_cookie(&resp);
    assert!(!attr.contains("Domain="), "{field_li:?} {attr}");
  }
}

#[test]
fn default_api_cookie_shares_parent_on_issue_and_renewal() {
  let field_li = [
    ("Origin", "https://a.com"),
    ("X-Forwarded-Host", "api.a.com"),
  ];
  let resp = request(CookieI::default(), "origin.example.net", &field_li);
  let (id, day, attr) = device_cookie(&resp);
  assert!(attr.contains("Domain=a.com;"), "{attr}");
  let cookie = format!("i={id}{day}");
  let resp = request(
    CookieI::new().with_renew_sec(0),
    "xxx.a.com",
    &[("Cookie", &cookie)],
  );
  let (renewed, _, new_attr) = device_cookie(&resp);
  assert_eq!(id, renewed);
  assert_eq!(attr, new_attr);
}
