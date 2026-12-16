# hix

Built on the hio single-core runtime and the streaming batch RPC kernel from [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), running on top of [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

A single PUT request can carry a batch of icode-encoded calls. The server concurrently executes all subcalls on the core that accepted the connection, then writes results into the response stream in completion order using an explicit frame structure; a single call can also continuously push data.

## Core Features

- `CallLi` consists of three equally long lists—`id_li`, `func_li`, and `arg_li`—plus an independent `extra_li: Vec<CallExtra>`. The extension list is empty by default. Each item comprises a non-zero, unique type number and binary data. Extension data counts toward both the per-item and total length limits. Read a specific extension via `ctx.extra(ExtraKind::CaptchaAnswer)`. See [Request Protocol](../../../i18n/zh/README.md) for details.
- WebC clients assign call IDs incrementally starting from 1 within each batch. The server checks for incrementing IDs in a single pass but also accepts out-of-order, non-repeating non-zero IDs. ID 0 is reserved for batch-level errors only.
- Response frames follow the format `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. Parsing does not depend on HTTP chunk boundaries. Variable-length integers use compact LEB128 encoding; values exceeding the integer bit width or containing redundant bytes trigger a protocol error.
- Frame parsing borrows the response buffer directly without copying the payload, so callers can read frames in arrival order. On a decode failure, the caller's cursor does not advance.
- Status codes cover: success, streaming entry, stream end, business error, CAPTCHA, unauthenticated, unauthorized, rate-limited, function not found, invalid input, batch limit exceeded, internal error, and middleware error.
- The error model distinguishes framework status from strongly typed business errors. Business errors are automatically converted via `?`; status codes can be returned bare or carry an encoded payload. Status returned by extractors can also be converted to any business error type.
- Concurrent subcalls within the same batch share the request context. Custom extractors are cached by type: when multiple subcalls extract the same type simultaneously, `from_ctx` runs only once and the remaining calls wait to reuse the result. Failures are shared as well; if an extraction task is canceled, waiting callers receive the error instead of hanging indefinitely.
- `Ctx::attr` reads named attributes, while `Ctx::shared::<T>()` borrows objects injected by middleware through [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv). Device cookies, CAPTCHAs, and trusted client IPs are provided by [hix_cookie](https://crates.io/crates/hix_cookie), [hix_captcha](https://crates.io/crates/hix_captcha), and [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw), respectively.
- The generator marks calls that require writing response headers based on function signatures. If a batch contains no such calls, headers are sent immediately; otherwise, they are sent collectively once all header-writing calls have released. Each call is counted only once. If the queue is full or a call times out, resources are released early to prevent response headers from blocking transmission.
- `CallGuard` releases any pending header-write markers via `Drop` when a call ends, is canceled, or panics, and logs a final-state entry.
- A call is closed once its termination frame is sent; any subsequent duplicate sends are ignored.
- The server-side streaming interface continuously sends entries through `StreamTx`; when a client disconnects and the underlying channel is closed, send operations immediately return an error, allowing business tasks to exit.
- All state uses `Rc`, `Cell`, and `RefCell`; no cross-core locks, atomic operations, or boxed futures are introduced.

## Usage Examples

When generating a dispatcher with [higen](https://crates.io/crates/higen), declare `SetCookie`, `SetHeader`, or `StreamTx<T>` directly in the business function signature. After upgrading `hix` and `higen`, rerun `higen src/api -j web/ui` in your project.

When writing an `RpcHandler` by hand, ordinary calls need only implement `call`. Implement `func_meta` only when you need to write response headers, return a stream, or specify a logging source. In the following `examples/rpc.rs`, function 2 sets a cookie before sending the first frame, and function 3 uses a streaming timeout.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hix::{Ctx, Extract, FrameTx, FuncMeta, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Scheduler demo
struct Api;

impl RpcHandler for Api {
  fn func_meta(&self, func_id: u32) -> &'static FuncMeta {
    match func_id {
      2 => &FuncMeta {
        writes_head: true,
        ..FuncMeta::DEFAULT
      },
      3 => &FuncMeta {
        is_stream: true,
        ..FuncMeta::DEFAULT
      },
      _ => &FuncMeta::DEFAULT,
    }
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Extract the logged-in user only once per batch
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Demonstrate a business error
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Business function: the `?` operator propagates extractor status into `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Echo a UTF-8 parameter
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().put("/rpc", RpcService::new(Api));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

`Extract::from_ctx` returns this crate's `Result` type; `Ctx::extract` returns `StatusErr`. Both conversion paths allow business functions to use `?` to propagate errors directly, whether the function returns `Result<T>` or `Result<T, BizErr>`.

## Interfaces

- `RpcHandler::func_meta` returns `&'static FuncMeta` by function number. The lookup happens once per call and is shared across header-write decisions, timeout selection, and logging. `FuncMeta::DEFAULT` uses the normal call timeout, does not delay response headers, and logs the function number.
- `RpcHandler::call` decodes parameters and sends response frames. It returns `State::MissFunc` for an unknown function number.
- `RpcService`: includes `new`, `with_cfg`, and `with_batch_limit`; implements the `Handler` trait and can be mounted directly on `Router::put`, with additional middleware layers stacked on top.
- `Ctx`: Contains `peer`, `ip`, `attr`, `attr_li`, `shared`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extra`, `extract`.
- `Extract` and `Ext`: The contract for custom extractors, and wrapper types for business functions.
- `SetHeader`: Appends response headers and overrides the status code. `SetCookie`: Appends a cookie.
- `FrameTx`: Contains `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, and `stream_tx`.
- `StreamTx`: Contains a `send` method for sending `StreamItem` frames.
- `State`, `ApiErr`, `StatusErr`, and `Result`: Aliases for status codes, error carriers, extractor status, and results.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, and `decode_frame_li`: Types related to encoding/decoding of response frames, where `FrameRef` borrows the source buffer via zero-copy.
- `CallLi` and `RpcCfg`: Request batches that allow setting limits on call count, length, and original request body size.
