[![crates.io](https://img.shields.io/crates/v/hix_cookie.svg)](https://crates.io/crates/hix_cookie) [![docs.rs](https://img.shields.io/docsrs/hix_cookie)](https://docs.rs/crate/hix_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hix/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hix/blob/main/cookie/i18n/zh/README.md)

# hix_cookie

A device Cookie middleware for [hix](https://atomgit.com/net3/hix/tree/main/core). Business functions obtain the device identifier via `Ext<DeviceId>` and the current user ID via `Uid(uid): Uid`.

Even without a login session, a device receives a stable random identity. The middleware resolves this identity before routing, re-issues it when the issue date exceeds the renewal interval, and writes the result into request attributes for extractors to read.

## Core Features

- The value of `i` is always 26 characters. The first 22 are the device identifier and the last 4 are the issue date, each encoded in unpadded base64url. Edge proxies can use the first 22 characters for fixed routing.
- When the cookie is missing, has an incorrect length, or any field fails to decode, a new device identifier is generated. Among cookies with the same name, the first value in valid format is used.
- Validity is 400 days. By default, renewal occurs every 12 days. When the cookie has expired or the issue date is more than one renewal interval ahead of the current date, the identifier is retained and the issue date is updated. No `Set-Cookie` is written for all other requests.
- `DeviceId` implements `hix::Extract`, reading the identifier and flags via `Ctx::attr`; when the middleware is not mounted, a new identity is generated and any client-supplied cookie is not trusted.

## Usage

The examples below correspond to `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hix_cookie::{CookieI, DeviceId};
use hix::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Demo scheduler
struct Api;

impl RpcHandler for Api {
  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new());
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

The generated scheduler passes the value to business functions via `Ext<DeviceId>`; `Ext` dereferences to the extractor:

```rust
use hix::{Ext, Result};

pub async fn who(device: Ext<hix_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Device Cookie Scope

`CookieDomain::AUTO_TLD` defaults to resolving the registrable domain via [xtld](https://crates.io/crates/xtld). For example, `api.example.com.cn:8443` issues `Domain=example.com.cn`. The `Domain` attribute is omitted for IPs, single-label hostnames, `localhost` and its subdomains, public suffixes, and invalid hostnames.

In auto mode, a single `X-Forwarded-Host` value is preferred. When absent, the host from the request target or the `Host` header is used. If forwarding headers are duplicated, contain commas, or are malformed, the scope falls back to the current host only. The `Origin` of a cross-site request may belong to a different site and is excluded from the calculation.

- To restrict to the current host only, use `with_domain(CookieDomain::HOST_ONLY)`.
- To fix a shared scope, use `with_domain(CookieDomain::fixed("example.com")?)`.

## Standalone API Subdomain

When a page at `https://a.com` requests `https://api.a.com`, the two are [same-site cross-origin](https://web.dev/articles/same-site-same-origin). Even if `api.a.com` CNAME-resolves to a CDN, the browser still uses the hostname in the request URL. Under default configuration, both `api.a.com` and `xxx.a.com` issue the device cookie for `a.com`. The browser sends the same `i` to the parent domain and its subdomains.

```http
Set-Cookie: i=<device-identifier-and-issue-date>;Max-Age=34560000;Domain=a.com;Secure;Path=/;HttpOnly;SameSite=Lax
```

Configure cross-origin requests in the application for the allowed page origins.

```rust
use hio_srv_mw::{Cors, CorsOrigin};
use hix_cookie::CookieI;

let app = app
  .layer(CookieI::new())
  .layer(
    Cors::new()
      .with_origin(CorsOrigin::Fixed(vec!["https://a.com".to_owned()]))
      .with_credential(true),
  );
```

Both the initial and subsequent frontend requests must [enable credentials](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS). For example, when sending an encoded RPC request body, use

```js
await fetch("https://api.a.com/rpc", {
  method: "PUT",
  credentials: "include",
  body
})
```

The CDN provisions a certificate for `api.a.com` and preserves `Host: api.a.com` on origin requests. It passes through `Origin`, preflight request headers, `Cookie`, and `Set-Cookie` in responses, and allows `OPTIONS` and `PUT`. Shared caching is disabled for login and personalization endpoints.

In the Nginx virtual host that only accepts trusted CDN origin requests and has verified the hostname, override externally supplied forwarding headers. The configuration below assumes the local service listens on port 8080.

```nginx
location /rpc {
  proxy_set_header Host $host;
  proxy_set_header X-Forwarded-Host $host;
  proxy_cache off;
  proxy_pass http://127.0.0.1:8080;
}
```

If the CDN rewrites the origin hostname, restore `api.a.com` from a trusted domain mapping before setting these two headers. Multi-tenant services should validate allowed page origins against the bound API domain.

Services on all subdomains receive the device identifier. After a successful login, the application should issue an additional session cookie scoped to the API host only, authenticating via a server-generated random session identifier.

```http
Set-Cookie: __Host-session=<session-id>; Path=/; Secure; HttpOnly; SameSite=Lax
```

## Obtaining the Current User

Mount `CookieI::uid(lookup_uid)` on the route to use both the device identifier and the current user. Simply replace any existing `CookieI::new()` call. Domain policy and other configuration can still chain after it.

`examples/uid.rs` demonstrates the lookup with a single mock record. When integrating with real business logic, query for a valid session using the device identifier and the accessing domain.

```rust
use hix::Result;
use hix_cookie::{DeviceId, Uid};

async fn lookup_uid(device: DeviceId, host: &str) -> Result<u64> {
  Ok(if host == "example.com" && device.bin() == &[7; 16] {
    42
  } else {
    0
  })
}

pub async fn me(Uid(uid): Uid) -> Result<u64> {
  Ok(uid)
}

pub async fn preview(Uid(uid_or_0): Uid) -> Result<u64> {
  Ok(uid_or_0)
}
```

`lookup_uid` returns `Ok(0)` for a guest and a non-zero value for a logged-in user. The generator determines whether guests are permitted based on the binding name of the `Uid` parameter.

- `Uid(uid): Uid` requires authentication. When a guest calls `me`, the framework skips the function body and returns `State::NeedSignin` for that call. A normal batched RPC request still returns HTTP 200, and other calls in the same batch execute as usual.
- `Uid(uid_or_0): Uid` permits guests. When a guest calls `preview`, the function body receives `0`. After login, both functions receive the real user ID.
- Only the exact name `uid_or_0` permits guests. After renaming, re-run `higen`; otherwise the scheduler will still enforce the original authentication requirement.

After parameter destructuring, `uid` is already a `u64`. If you hold `uid: Uid` elsewhere, you can call `uid.to_le_bytes()` directly or pass `&uid` to a function that accepts `&u64`. When returning `u64` by value, write `Ok(uid.into())` or `Ok(*uid)`.

When using the generated scheduler, mount the middleware at service startup.

```rust
use hio_srv::Router;
use hix_cookie::CookieI;

let app = r#gen::mount(Router::new()).layer(CookieI::uid(lookup_uid));
```

- `device.bin()` returns the raw device identifier. On first visit, `device.is_new()` is `true`.
- The `host` retains the full subdomain, is lowercased, and has the port and trailing dot removed. For example, `Shop.Example.com:8443` is passed as `shop.example.com`. The Cookie's `Domain` configuration does not affect this value.
- User queries use only the request target or `Host`, ignoring `X-Forwarded-Host`. IPv6 addresses are converted to their standard abbreviated form, with square brackets removed.
- The query is performed only when extracting `Uid`. Concurrent calls within the same batch share results; the next batch re-queries. The client does not need to pass a user ID.
- Errors and payloads returned by the query function are passed through as-is, even if the parameter is named `uid_or_0`. Only `Ok(0)` indicates a visitor.
- When no query function is registered, extracting `Uid` returns `State::Internal`. A missing hostname, invalid format, or an explicit port outside the range 1 to 65535 returns `State::ArgsInvalid`.

For nested routes, the innermost `CookieI` determines the device identifier and query function. Using `CookieI::new()` in an inner layer clears the outer layer's user query configuration.

Both the device cookie and the access domain come from the client. The application should validate allowed domains and independent login credentials. When request headers need to be read, use `CookieI::uid_head(lookup_uid)`; the query function's third parameter is `&hio_srv::RequestHead`.

## Interface

- `CookieI`: `new`, `uid`, `uid_head`, `with_name`, `with_domain`, and `with_renew_sec`; implements `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, and `fixed`; if a fixed domain is invalid or is a public suffix, `CookieErr::BadDomain` is returned.
- `CookieErr::BadName` indicates that the cookie name is invalid.
- `DeviceId`: `bin`, `as_b64`, `is_new`, and `is_renew`; implements `Extract`.
- `DEVICE_ID_LEN`: the byte length of the raw identifier.
