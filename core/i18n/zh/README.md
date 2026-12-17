# hix

基于 hio 单核运行时与来自 [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) 的流式批量 RPC 内核构建，运行于 [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) 之上。

单个 PUT 请求可承载一批 icode 编码的调用。服务器在接受连接的核上并发执行所有子调用，并按完成顺序将结果写入显式帧结构的响应流；单个调用亦可持续推送数据。

升级帧格式时，请同步更新服务端的 `icode`、浏览器端的 [@i18n.site/icode](https://www.npmjs.com/package/@i18n.site/icode) 和代码生成器 [higen](https://crates.io/crates/higen)，重新生成两端代码。新旧帧格式不能混用。需要滚动升级时，请用不同的 RPC 路径区分协议版本。

## 核心特性

- `CallLi` 由三个等长列表 `id_li`、`func_li`、`arg_li` 和独立的 `extra_li: Vec<CallExtra>` 组成。扩展列表默认为空。每项由非零且唯一的类型编号和二进制数据组成。扩展数据计入单项与总长度限制。通过 `ctx.extra(ExtraKind::CaptchaAnswer)` 读取指定扩展。详见[请求协议](https://atomgit.com/net3/hix/blob/main/i18n/zh/README.md)。
- WebC 客户端在每批中从 1 开始递增分配调用 ID。服务端用一次遍历检查递增 ID，也接受乱序且互不重复的非零 ID。0 只用于批次级错误。
- 响应帧格式为 `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`。解析不依赖 HTTP 分块边界。变长整数采用紧凑 LEB128 编码，超出整数位宽或含冗余字节会触发协议错误。
- 帧解析直接借用响应缓冲区，无需复制有效载荷，调用方可按到达顺序读取帧。解码失败时调用方的游标不前移。
- 状态码涵盖：成功、流式入口、流结束、业务错误、验证码、未认证、未授权、限流、函数未找到、输入无效、批处理超限、内部错误及中间件错误。
- 错误模型将框架状态与强类型业务错误加以区分。业务错误可通过 `?` 自动转换；状态码既可裸返回，也可携带编码后的有效载荷。提取器返回的状态亦可转换为任意业务错误类型。
- 同一批次内的并发子调用共享请求上下文。自定义提取器按类型缓存：当多个子调用同时提取相同类型时，`from_ctx` 仅运行一次，其余调用则等待复用结果。失败情况同样共享；若提取任务被取消，等待者将收到错误，而不会无限期挂起。
- `Ctx::attr` 读取具名属性，`Ctx::shared::<T>()` 借用中间件通过 [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) 注入的对象。设备 Cookie、验证码和可信客户端 IP 分别由 [hix_cookie](https://crates.io/crates/hix_cookie)、[hix_captcha](https://crates.io/crates/hix_captcha) 和 [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) 提供。
- 生成器按函数签名标记需要写响应头的调用。批次没有此类调用时立即发头，否则等所有写头调用释放后统一发送。每个调用只计一次。队列已满或调用超时时会提前释放，避免响应头阻塞发送。
- `CallGuard` 在调用结束、取消或 panic 时通过 `Drop` 释放仍待处理的写头标记，并记录一次终态日志。
- 发送终态帧后，重复的终态帧会被忽略。仍持有 `StreamTx` 的生产者再次发送数据时会收到 `StreamClosed`，应立即退出。
- 服务器端流式接口通过 `StreamTx` 持续发送条目；当客户端断开连接并关闭底层通道时，发送操作会立即返回错误，从而允许业务任务退出。
- 所有状态均使用 `Rc`、`Cell` 和 `RefCell`；未引入跨核心锁、原子操作或装箱的 future。

## 使用示例

用 [higen](https://crates.io/crates/higen) 生成分发器时，直接在业务函数签名中声明 `SetCookie`、`SetHeader` 或 `StreamTx<T>`。升级 `hix` 和 `higen` 后，在业务项目里重新运行 `higen src/api -j web/ui`。

手写 `RpcHandler` 时，普通调用只需实现 `call`。需要写响应头、返回流或指定日志来源时，再实现 `func_meta`。下面的 `examples/rpc.rs` 中，函数 2 在发送第一帧前设置 Cookie，函数 3 使用流式超时。

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hix::{Ctx, Extract, FrameTx, FuncMeta, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// 演示调度器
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

// 每个批次仅提取一次已登录用户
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

// 展示业务错误
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// 业务函数：`?` 操作符可将提取器状态传播到 `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// 回显 UTF-8 参数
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

`Extract::from_ctx` 返回该 crate 的 `Result` 类型；`Ctx::extract` 返回 `StatusErr`。这两种转换方式都允许业务函数使用 `?` 操作符直接传播错误，无论其返回的是 `Result<T>` 还是 `Result<T, BizErr>`。

## 服务配置

批次限制、超时、断开连接时的取消行为和日志策略都由 `RpcCfg` 设置。未设置超时时间时，调用可以一直运行。

```rust
use std::time::Duration;
use hix::{LogArg, RpcCfg};

let cfg = RpcCfg {
  batch_limit: 32,
  call_timeout: Some(Duration::from_secs(10)),
  stream_timeout: Some(Duration::from_secs(120)),
  cancel_on_close: true,
  log_arg: LogArg::OnErrorOrSlow,
  slow_threshold: Some(Duration::from_millis(500)),
  log_stream_frame: false,
  ..RpcCfg::default()
};
```

`LogArg::OnErrorOrSlow` 在业务函数返回错误或耗时超出阈值后格式化参数。超时或取消可能打断业务函数，此时没有延迟格式化的参数。要禁用参数日志，使用 `LogArg::Never`。错误详情和流条目单独记录，受 `log_arg_max` 限制。

## 接口

- `RpcHandler::func_meta` 按函数编号返回 `&'static FuncMeta`。每个调用只查一次，写头判断、超时选择和日志共用这份信息。`FuncMeta::DEFAULT` 使用普通调用超时，不延迟响应头，日志显示函数编号。
- `RpcHandler::call` 解码参数并发送响应帧。遇到未知函数编号时返回 `State::MissFunc`。
- 用 `RpcService::new(handler).with_cfg(cfg)` 配置手写服务，通过 `Router::put` 挂载。生成的路由使用 `mount_with(router, cfg)`。
- `Ctx`：包含 `peer`、`ip`、`attr`、`attr_li`、`shared`、`method`、`method_str`、`version`、`path`、`target`、`query`、`head`、`header`、`body`、`extra`、`extract`。
- `Extract` 和 `Ext`：自定义提取器的契约，以及业务函数的包装类型。
- `SetHeader`：追加响应头并覆盖状态码。`SetCookie`：追加 Cookie。
- `FrameTx`：包含 `send_state`、`send_status`、`ok`、`reply`、`reply_stream`、`stream_tx`。
- `StreamTx`：包含 `send` 方法，用于发送 `StreamItem` 帧。
- `State`、`ApiErr`、`StatusErr`、`Result`：状态码、错误载体、提取器状态及结果别名。
- `Frame`、`FrameRef`、`FrameReader`、`FrameErr` 和 `decode_frame_li`：响应帧的编码/解码相关类型，其中 `FrameRef` 通过零拷贝方式借用源缓冲区。
- `CallLi` 和 `RpcCfg`：请求批次，可对调用次数、长度及原始请求体大小设置限制。
