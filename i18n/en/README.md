# hix

Define async functions in Rust, and use [higen](https://atomgit.com/net3/hix/tree/main/gen) to generate the server-side dispatcher and the browser-side call module. The browser sends requests over binary PUT; regular calls can be batched, and streaming calls support item-by-item reading and cancellation.

## Module Layout

- [core](https://crates.io/crates/hix) parses requests, executes sub-calls concurrently, and sends response frames in completion order. Calls within the same batch share context and extracted results.
- [cookie](https://crates.io/crates/hix_cookie) provides the device cookie and current-user extractors.
- [captcha](https://crates.io/crates/hix_captcha) provides question retrieval and answer verification.
- [gen](https://atomgit.com/net3/hix/tree/main/gen) scans Rust interfaces, maintains stable function IDs, and generates Rust, JS, and TypeScript declarations.
- [WebC hix](https://webc.site/zh/ui/hix) handles request batching, frame reading, retries, and state callbacks. If you only need to customize the UI, refer to the [TODO example](https://atomgit.com/net3/hix/tree/main/demo).

## Backend Ergonomics

### Convention-Only, Zero-Macro Interface Definition

Following the [hpc](https://github.com/i18n-site/hpc) directory conventions, public submodules under the root are scanned and mapped to route groups; public async functions within a submodule are exposed directly as interfaces, with no need to annotate business functions with procedural macros.

For example, the directory mapping is as follows:

- `pub mod pub_api` in `api/mod.rs` is exposed as the route module `gen::pub_api`
- `pub async fn signin` in `api/auth.rs` is exposed as an interface under that group.

Parameters are automatically classified by type during syntax parsing:

- Framework base types and handles (including &Ctx, SetCookie, SetHeader, and StreamTx) are excluded from the front-end parameter list.
- The current user is declared with `Uid(uid): Uid`; the device ID is declared with `Ext<hix_cookie::DeviceId>`. Both are provided by the server.
- All remaining parameters are mapped to front-end call parameters in declaration order, and the entire payload is transmitted as icode.

Example of a business function:

```rust
use hix::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// Unary call: the second generic parameter can be omitted when no custom error type is needed.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Custom extractor with a strongly-typed business error.
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// SetCookie or SetHeader causes the generator to set FuncMeta::writes_head.
pub async fn signin(
  device: Ext<hix_cookie::DeviceId>,
  _captcha: Ext<hix_captcha::Captcha>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if pwd.len() < 6 {
    // Business errors are automatically converted to strongly-typed error frames via ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Server-side streaming: continuously send items via StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // When the client disconnects, send returns an error; exit immediately and release the upstream task.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Getting the Current User

After mounting `.layer(CookieI::uid(lookup_uid))` on the route, the framework passes the device ID and the referring domain to the async lookup function. The business function destructures `Uid(uid): Uid` in its parameters, and the `uid` inside the function body has type `u64`.

```rust
use hix::Result;
use hix_cookie::{DeviceId, Uid};

async fn lookup_uid(device: DeviceId, host: &str) -> Result<u64> {
  // The application queries and validates the session.
  load_session_uid(device.bin(), host).await
}

pub async fn me(Uid(uid): Uid) -> Result<u64> {
  Ok(uid)
}
```

At most one lookup is performed per batch. `Ok(0)` denotes a guest; by default the business function is skipped and `State::NeedSignin` is returned for that call. For interfaces that allow guests, write `Uid(uid_or_0): Uid`; `0` is received when not signed in. Re-run `higen` after renaming a parameter. To validate login credentials in the request header, see [Device and User Extractors](https://atomgit.com/net3/hix/blob/main/cookie/i18n/zh/README.md#获取当前用户).

### Extractors and Batch-Level Caching

Middleware provides the lookup service to the request via `hio_srv::Ctx::set_shared`. Extractors borrow the service with `Ctx::shared::<T>()` and obtain the batch-shared result with `Ctx::extract::<T>().await`.

When a full user profile is needed, `AuthUser` can reuse `Uid`. When calls in the same batch use both `Uid` and `Ext<AuthUser>`, the session and profile are each looked up once.

```rust
use hix::{Ctx, Extract, Result};
use hix_cookie::Uid;

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Uid(uid) = *ctx.extract::<Uid>().await?;
    load_profile(uid).await
  }
}
```

Dependencies between extractors should remain acyclic. Concurrent calls share both success results and errors. If the initial extraction is cancelled, waiting callers receive `State::Internal`.

### Write-Head Barrier and Concurrent Execution

The generator marks calls that need to write response headers based on `SetCookie` and `SetHeader` parameters. When no write-head calls exist, headers are sent immediately. Otherwise, all calls execute concurrently, response frames are buffered in a bounded queue, and headers are sent after the last write-head call is released. Write-head calls that encounter a full queue or a timeout are released early, so response headers must be set before the first frame is sent.

### Routes, Middleware, and Startup

Routes use chain-based generic composition, allowing regular HTTP routes and grouped batch routes to coexist; all routes and middleware are monomorphized at compile time with no dynamic-dispatch overhead. Layers wrap from inner to outer in registration order; later-registered layers sit on the outside and receive requests first.

```rust
use hio::srv::Server;
use hix_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Public group: mount the device-ID cookie middleware
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Auth group: optionally attach standalone middleware before merging into the main router
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Regular HTTP routes.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Shared outer middleware.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Cross-origin device cookies require explicitly enabling credentials
        .with_credential(true),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

The underlying hio_srv::Server provides explicit entry points Server::on(core, addr) and Server::with_listener(listener); with the h3 feature enabled, with_alt_svc and serve_h3(app, h3_cfg) allow serving HTTP/1.1, HTTP/2, and HTTP/3 on the same port, sharing the same routes, middleware, and shutdown flag.

### Middleware and Request Utilities

Distilled from [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) and [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) into thread-local middleware and extractors. Device cookies are provided by `hix_cookie`, general-purpose HTTP middleware by `hio_srv_mw`, and CAPTCHA credentials by `hix_captcha`:

- CookieI: Uses a single cookie named i, whose value consists of a 16-byte device identifier followed by a fixed four-digit issuance date. If it is missing or malformed, random bytes are generated and issued in base64url encoding, with the attributes `HttpOnly`, `Secure`, `Path=/`, and `SameSite=Lax`, and a maximum age of 400 days.
- Automatic renewal: By default, once 12 days have elapsed since issuance, or if the issuance date is more than one renewal interval ahead of the current date, the device identifier is retained and the issuance date is updated. Requests within the interval do not write a response header. The edge proxy uses the first 22 characters as a stable routing key.
- `CookieDomain::AUTO_TLD` extracts the registrable domain from `X-Forwarded-Host` by default, falling back to the request target or `Host` if it is absent. For example, `api.example.com.cn` uses `example.com.cn`. The proxy must overwrite forwarding headers supplied by the client. You can also use `CookieDomain::fixed` to pin the domain, or `CookieDomain::HOST_ONLY` to restrict it to the current host.
- RealIp: Proxy request headers are not trusted by default. After calling .trusted(), the client's real address is resolved in the following priority order: CF-Connecting-IP, X-Real-IP, and X-Forwarded-For. If no matching request header is present or trust is not enabled, it falls back to the peer connection address.
- `CaptchaToken` reads unverified answer bytes. For automatic validation, install `CaptchaLayer` and declare `Ext<Captcha>` in the handler.
- `Cors` handles cross-origin preflight requests. The CAPTCHA is transmitted in the request body, so no separate request-header configuration is required.
- BodyLimit: Enforces the request-body byte-length limit at the middleware stage and returns 413 Payload Too Large when it is exceeded.
- TraceLog: When the corresponding Info log target is enabled, logs the method, path, status code, peer address, and elapsed time in microseconds for each request.

## Wire Protocol and Status Codes

### Request and Response Frame Structure

The client uses PUT and encodes `CallLi` into an icode binary request body in the following order.

- `id_li` stores call IDs that are nonzero and unique within the batch.
- `func_li` stores the corresponding function IDs.
- `arg_li` stores the icode argument bytes for each call.
- `extra_li: Vec<CallExtra>` stores request extensions and defaults to an empty list. It is independent of the first three equal-length lists.

Each `CallExtra` consists of `kind: u8` and `data: Vec<u8>`. Type IDs range from 1 to 255 and must not be repeated within the same request. Unknown nonzero types are retained in `ctx.extra_li`. Extensions and arguments are subject to shared per-item and total byte limits. When adding an extension, assign it a fixed ID; existing IDs remain unchanged.

```rust
use hix::{CallExtra, CallLi, ExtraKind};

let mut batch = CallLi {
  id_li: vec![1],
  func_li: vec![func_id],
  arg_li: vec![arg],
  ..Default::default()
};
batch.extra_li.push(CallExtra::new(ExtraKind::CaptchaAnswer, answer));
```

The corresponding extension encoding in JS is `vec(struct([u8, bytes]))`. Ordinary calls automatically write an empty list. Custom extensions are passed through `REQ_EXTRA_LI`, with each item taking the form `[type ID, Uint8Array]`. For example, the type IDs below are agreed upon by the client and server.

```js
import { REQ_EXTRA_LI } from './ui/hix/_.js'
import { list } from './ui/Todo.hix/api.js'

const TRACE = 200,
  CONTEXT = 201,
  extra_li = [[TRACE, traceBytes], [CONTEXT, contextBytes]]

await list([[REQ_EXTRA_LI, extra_li]])
```

The legacy three-column request body is incompatible with the new protocol, so the JS client and Rust server must be upgraded together.

The response body directly transmits binary frames. HTTP/1.1 chunks and HTTP/2 and HTTP/3 DATA frames may split or coalesce RPC frames. The client parses them using the length fields below.

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Within the same batch, different call_id values are written back in their actual completion order. A server-side streaming endpoint consecutively emits multiple StreamItem frames for the same call_id, followed by a StreamEnd or error frame. A call_id of 0 indicates a batch-level framing error, such as a decoding failure, count overflow, or size limit violation.

### Status Code Definitions

The underlying representation uses u8 for the status of each call; the framework reserves the following semantics:

- Ok: The unary call succeeded; the payload contains the icode bytes of the return value
- StreamItem: A single streaming data item; the payload contains the icode bytes of that item's type
- StreamEnd: The stream ended normally; the payload is empty
- Err: A business-layer error was returned; the payload contains the icode bytes of the endpoint error type
- Captcha: Human verification is required; the payload contains optional CAPTCHA challenge data
- NeedSignin: Not signed in, or the session has expired
- NoPermission: Insufficient permissions
- RateLimit: Rate limit triggered
- MissFunc: The function ordinal was not found, or the function has been disabled
- ArgsInvalid indicates that the request body or arguments could not be decoded, an extension type was zero or duplicated, the CAPTCHA answer was empty, or multiple calls shared a single answer.
- BatchLimit: The number of calls in a single batch or the payload size exceeds the limit
- Internal: Unexpected internal server error
- MiddlewareErr: Middleware rejected the request or failed during execution

### CAPTCHA Retry Mechanism

The fixed ID of `ExtraKind::CaptchaAnswer` is `1`, corresponding to `EXTRA_CAPTCHA_ANSWER` in JS. The payload consists of nonempty answer bytes. Each submission sends only the original call and retains extensions of other types. Submitting another answer replaces the previous one. Ordinary and streaming requests share this protocol.

When multiple calls separately trigger verification, each call has its own submission function. The server rejects multiple calls in the same batch sharing a CAPTCHA answer.

## Code Generation and Incremental Evolution

### Scanning and Command-Line Arguments

This CLI tool parses arguments through clap_args and scans public modules and functions in the specified source directory:

```sh
webc add hix -o web/ui
bun i
higen src/api --js web/ui
```

- The positional argument specifies the project or API directory, and the generator outputs Rust enums and a dispatcher to the project's `src/gen`.
- `--js` specifies the output directory for the frontend call module and type declarations.
- `--icode-pkg` specifies the package name or path of the codec module, defaulting to `@i18n.site/icode`.
- `--hix-js` specifies the client entry point, with a default value of `./hix/_.js`. Relative paths are resolved starting from the directory specified by `--js`.
- `--bigint-type` specifies type aliases to be encoded and decoded as BigInt. Multiple aliases can be separated by commas or passed repeatedly.

### Incrementally stable generation of enums and parameter structs

Each scan first reads existing generated files and aligns numbering by full function name. New functions are assigned the next sequential number; deleted functions retain their numbers as comment placeholders that are never reused; functions restored under the same name continue to use their original number. This ensures cross-version protocol compatibility during canary releases and hot restarts:

```rust
// Do not edit; generated by higen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

The following rules apply automatically to business function parameters (excluding framework parameters):

- Zero business parameters: an empty payload is sent directly; no struct is generated.
- A single business parameter that is already a custom struct: the struct is reused directly.
- A single scalar, container, or enum input parameter, as well as functions with multiple parameters, automatically produce a hidden input struct in the generated file to carry the icode metadata trailing annotation, making it possible to append optional parameters at the end later without breaking compatibility with older clients.
- If a business function's parameters are &str or &[u8], the generated parameter struct automatically includes a lifetime parameter and borrows data from the request buffer with zero-copy semantics. Consecutive Option parameters at the end are automatically tagged with icode default-value markers.

### Type reachability tracking and validation

Starting from the root interface types exposed by each route, the scanner traces downward through parameters, return values, StreamTx items, and business errors to locate custom structs, enums, and type aliases referenced across modules and workspaces:

- Only types actually reachable through the interfaces are generated; internal private data structures are not exposed to the frontend.
- Generic structs are monomorphized according to the interface's type parameters; type aliases are resolved transparently.
- Field-level skip and const default-value attributes are handled in sync. If a default value contains a complex expression that cannot be evaluated statically, an error is reported during the scanning phase.
- For integer types requiring full 64-bit precision, --bigint-type maps the specified alias to the BigInt codec, avoiding precision loss from double-precision floating-point numbers in browsers.
- If a reachable custom type lacks the icode Encode or Decode derive, the scanning phase reports an error including the exact file path.

### JS output structure and comment passthrough

Following the static compilation style of [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), frontend code generation is implemented in pure Rust with no dependency on the host Node or Bun runtime:

- The `todo` route generates `web/ui/Todo.hix/api.js` and `api.d.ts`. The root route is placed in `Root.hix/`. Calling modules import `req`, `reqCap`, `stream`, and `streamCap` as needed from `../hix/_.js`.
- Structs and tuples are represented as arrays; field indices and enum numbers are exported as numeric constants. Definitions shared across routes are placed in `api.hix/`.
- `api.d.ts` preserves named tuples, enum union types, and function signatures. Rust doc comments are emitted into both the JS and type declaration files.

## Frontend integration

### Installing the UI and backend integration separately

Import the generated `./api.js` in `web/ui/Todo.hix/_.js` and register the request callback with `Todo`. The generator preserves hand-written `_.js` files. At publish time, `Todo` depends only on the UI module, while `Todo.hix` depends on `Todo` and `hix`.

CAPTCHA follows the same convention. Run `webc add Captcha` to supply your own callback. Run `webc add Captcha.hix` to install both the UI and backend integration; see [Captcha.hix](https://webc.site/zh/ui/Captcha.hix) for an initialization example.

### Runtime configuration

Configure the URL, CAPTCHA, and status callback separately at the site entry point. Each module uses its own `set(numeric_constant, value)`. Initialization and generated code should import the same client entry point. The example below uses the demo's own CAPTCHA popup.

```js
import {
  NET_BASE, netSet, SOLVE, captchaSet, STATE_RATE_LIMIT, statusSet
} from './ui/hix/_.js'
import captchaSolve from './captcha/_.js'
import { captchaLoad } from './net.js'

netSet(NET_BASE, '/api')
captchaSet(SOLVE, captchaSolve(captchaLoad))
const off = statusSet(STATE_RATE_LIMIT, () => {
  console.warn('Requests are too frequent')
})
```

In this example, `captchaLoad(signal)` fetches the challenge bytes, and `captchaSolve(captchaLoad)` returns the popup handler function. The client passes in `(challenge, signal, submit)`. The popup calls `await submit(answer)`, returning `true` on success or a new challenge when a retry is needed. Calling `off()` removes the rate-limiting listener.

### Business calls and automatic batching

The code below calls the interface generated by the [To-Do example](https://atomgit.com/net3/hix/tree/main/demo). Optional parameters at the end are a list of numeric-constant-and-value tuples.

```js
import { REQ_SIGNAL } from './ui/hix/_.js'
import { TODO_TITLE, list, progress, who } from './ui/Todo.hix/api.js'

const [items, device] = await Promise.all([list(), who()])
console.log(device)
for (const item of items) console.log(item[TODO_TITLE])

const ac = new AbortController()
for await (const step of progress(10, 100, [[REQ_SIGNAL, ac.signal]])) {
  console.log(step)
  if (step === 5) break
}
```

Batching and direct-send rules:

- Individual calls on the same route are enqueued. The first entry schedules a microtask to batch-flush the queue. When the queue entry count or encoded byte count reaches its limit, the batch is sent immediately.
- Calls with a non-empty extension list, CAPTCHA retries, requests that hit the per-batch byte threshold, and streaming calls are all sent independently.

Certificate caching, connection draining, and hot restart are provided by the underlying [hio](https://atomgit.com/net3/hio).

## Building this workspace

These crates reference the runtime through a combination of `path` dependencies and registry `version` dependencies, so a copy of [hio](https://atomgit.com/net3/hio) must be checked out alongside the current repository. `cargo publish` strips path dependencies while retaining version dependencies, so the local directory layout does not affect published artifacts.

## Local testing

Run `bun i` in the repository root and ensure that the Rust dependencies required for offline builds are cached locally. Adding `tsc` to `PATH` also allows you to check the generated type declarations.

- `./test.sh` runs Rust tests with all features enabled using cargo-nextest.
- `./test.sh -p higen --test generate scan::` runs only the generator's scanning tests. Protocol and device tests can be selected separately with `-p hix --test wire` and `-p hix_cookie --test device`.
- `bun test test/e2e/e2e.test.js` uses the test service's Cargo manifest and lock file in a temporary directory to regenerate the Rust distributor and browser modules, then starts the service to verify. Before the first run, execute `./demo/ui.sh` to install the browser runtime. Before compiling the test service in isolation, first run `cargo run -p higen --bin higen -- test/e2e/e2e_srv -j target/e2e-ui`.
- `./gate.sh --strict` checks formatting, Clippy, browser end-to-end tests, documentation, and Rust tests; no retries on failure.
