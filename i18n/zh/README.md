# hix

基于 [hio](https://atomgit.com/net3/hio) 线程局部异步运行时与 [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) 二进制列式编码的 RPC 与 HTTP 服务框架。

在 Rust 中编写普通异步函数，无需维护 IDL，也无需标注过程宏。构建期静态扫描源码并直出服务端挂载代码与按组件目录组织的浏览器模块，前端以小驼峰异步函数、命名元组与原生异步生成器直接调用后端能力。

## 核心卖点

- 零宏即契约：Rust 保持 `snake_case` 文件或文件夹模块划分路由，模块内公开异步函数自动生成路由并转换为前端小驼峰接口，无需手写胶水代码。
- 目录与组件库对齐：每个路由直接输出 `<Comp>/api.js` 与 `<Comp>/api.d.ts`（如 `src/api/user_auth.rs` 输出 `UserAuth/api.js`），可直接生成到前端组件仓库（如 [webc](https://atomgit.com/webc) 的 `ui/`）目录下，与手写组件脚本共存。
- 按复用范围自动下沉：仅被单个路由使用的类型、常量与编解码器全部就地内联在当前路由的 `api.js` 中；只有跨路由复用的类型与纯函数组合子才自动下沉至共享目录（默认 `api/`），不生成重导出转发文件。
- 适配打包器摇树：顶部声明合并、只读数字索引常量与所有工厂调用、`.bind`、默认构造均标注 `/*#__PURE__*/` 与 `/*#__NO_SIDE_EFFECTS__*/`，搭配 `@i18n.site/icode` 与 `hix/net.js` 减少打包体积，并且安全清理已删除接口的过期生成文件而不误删手写文件。
- 一行挂载与号段兼容：生成的 `r#gen::mount` 与 `r#gen::mount_with` 自动注册所有路由；函数编号持久化追加且永不复用，配合尾部可选 `Option` 默认值兼容灰度升级。
- 微任务合批与写头屏障：同一事件循环内发往同路由的兼容调用自动合并为单次 PUT 发送，服务端并发执行后显式长度分帧流式写回；同批含写入 Cookie 或响应头调用时自动暂缓刷头并统一释放，避免部分响应已发送导致丢头。
- 原生人机验证与流式取消：声明 `Ext<hix_captcha::Captcha>` 提取器即生成主动触发弹窗的 `reqCap` / `streamCap`，校验失败原位下发新挑战，取消弹窗即时终止对应请求而不打断同批其他调用；服务端流式推送通过 `StreamTx` 感知前端 `AbortSignal` 中断。
- 线程局部零锁与内置可观测：单核独占事件循环消除跨核锁争用；运行期自动记录调用耗时、慢调用告警、敏感字段脱敏入参与逐帧流日志。

## 一步一步接入开发

下文结合仓库中的 [示例项目](https://atomgit.com/net3/hix/tree/main/demo)，从接口定义、代码生成、路由挂载到前端接入逐步演示完整流程。

### 第一步：体验示例项目

确认已检出同级依赖并安装 Rust 与 Bun，在示例目录构建并启动服务：

```sh
cd demo
./build.sh
PORT=8080 cargo run
```

浏览器打开终端输出地址即可验证自动合批、会话 Cookie 写入、点选验证码重试与可中断流式推送，服务端终端同步输出调用耗时与逐帧流日志。

### 第二步：编写 Rust 接口模块

按约定在 `src/api/` 下编写路由模块，支持单文件模块或含公开子模块的文件夹模块（同路由内各子模块公开异步函数合并到同一路由并检查小驼峰重名冲突）：

```rust
// src/api/mod.rs —— 公开模块对应路由路径
// 单文件路由：/todo -> Todo/api.js
pub mod todo;
// 文件夹路由：src/api/user_auth/mod.rs 及其公开子模块合并为 /user_auth -> UserAuth/api.js
pub mod user_auth;
```

模块内直接定义数据结构、业务错误枚举与公开异步函数，例如 `src/api/todo.rs`：

```rust
use std::time::Duration;

use hio_exec::sleep;
use hix::{Ext, Result, SetCookie, StreamTx};

// 衍生 Encode 与 Decode 后，生成对应编解码与 TypeScript 命名元组
#[derive(Clone, Debug, icode::Encode, icode::Decode)]
pub struct Todo {
  pub id: u32,
  pub title: String,
  pub done: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, icode::Encode, icode::Decode)]
pub enum TodoErr {
  EmptyTitle,
  NotFound,
}

// 一元调用：省略自定义错误类型
pub async fn list() -> Result<Vec<Todo>> {
  todo!()
}

// 蛇形命名在前端自动转为小驼峰 clearAll
pub async fn clear_all(_cap: Ext<hix_captcha::Captcha>) -> Result<u32, TodoErr> {
  // 声明 Captcha 提取器后，前端自动生成带验证码预请求与原位重试的 reqCap
  todo!()
}

// 带类型化业务错误
pub async fn add(title: String) -> Result<Todo, TodoErr> {
  if title.trim().is_empty() {
    return Err(TodoErr::EmptyTitle.into());
  }
  todo!()
}

// 提取器不进入前端参数列表，由中间件从请求上下文注入
pub async fn who(
  device: Ext<hix_cookie::DeviceId>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<String> {
  Ok(format!("{}|{}", device.as_b64(), ip.get()))
}

// 写响应头：包含 SetCookie 或 SetHeader 时自动启用写头屏障
pub async fn login(cookie: SetCookie, name: String) -> Result<String> {
  cookie.set_max("sid", &name);
  Ok(format!("hello, {name}"))
}

// 服务端流式推送：通过 StreamTx 持续发送条目，前端中断时 send 返回错误
pub async fn progress(tx: StreamTx<u32>, steps: u32, ms: u32) -> Result<()> {
  for idx in 0..steps {
    if tx.send(&idx).await.is_err() {
      break;
    }
    sleep(Duration::from_millis(u64::from(ms))).await;
  }
  Ok(())
}
```

参数分类规则：

- 框架句柄：`&Ctx`、`SetCookie`、`SetHeader`、`Ext` 与 `StreamTx` 由服务端上下文解析或注入，不进入前端函数签名。
- 业务入参：其余参数按声明顺序组成请求载荷，以 `icode` 二进制编码传输。

### 第三步：生成前后端代码

安装代码生成器 `higen`：

```sh
cargo install higen
```

基本用法只需指定前端输出目录，`higen` 会自动定位当前目录或向上查找最近的 `Cargo.toml`，确定同级 `src/api`（接口源码）与 `src/gen`（生成 Rust 代码）：

```sh
# 在 crate 目录内运行，自动定位 Cargo.toml 对应的 src/api 与 src/gen
higen -j web/gen

# 从上级目录指定目标项目，或直接输出到前端组件仓库（例如 ../webc/ui）
higen server -j ../webc/ui
```

CLI 参数说明：

- 位置参数 `dir`：目标 crate 目录、子目录或接口源码目录，默认为 `.`；生成器会自动向上寻找最近的 `Cargo.toml`，并固定将服务端产物输出到同包 `src/gen`。
- `-j` / `--js`：必填，前端组件路由目录与声明文件输出目录，推荐直接指向前端 `ui/` 或 `web/gen/`。
- `-s` / `--shared`：跨多条路由复用的共享模块子目录名，位于 `--js` 之下，默认为 `api`。
- `--icode-pkg`：前端 `@i18n.site/icode` 包名或源码路径，提供 `encode.js`、`decode.js` 与 `hix/*` 运行时，默认为 `@i18n.site/icode`。
- `--bigint-type`：映射为浏览器 `BigInt` 编解码的类型别名，支持逗号分隔或重复传入。

生成目录结构（以 `src/api/todo.rs` 为例）：

- `src/gen/mod.rs`：导出 `pub mod func;`、各路由子模块以及自动挂载函数 `mount` 与 `mount_with`。
- `src/gen/func.rs`：增量持久化 `Func` 枚举与已删除变体的注释占位，编号永不复用。
- `src/gen/<route>.rs`：实现 `RpcHandler` 的分发器、入参包装结构、敏感参数脱敏与流日志格式化器。
- `<js>/Todo/api.js`：对应 `/todo` 路由的前端调用模块（根路由输出到 `<js>/api.js`），单路由独享的索引常量、类型编解码器以合并 `const` + `/*#__PURE__*/` 就地内联，函数名转为小驼峰。
- `<js>/Todo/api.d.ts`：路由函数的 TypeScript 签名声明（流式函数返回 `AsyncGenerator`）以及单路由内联类型声明。
- `<js>/api/`：仅在类型或纯净组合子被两个及以上路由共享时生成，包含公共 `_e.js` / `_d.js` 以及各共享类型的常量、`.d.ts` 与定向编解码 `<Type>E.js` / `<Type>D.js`。
- 安全清理过期产物：每次重新生成时，仅当多余 `.rs`、`<Comp>/api.js`、`<Comp>/api.d.ts` 或 `<shared>/` 内旧文件首行包含 `// DON'T EDIT , GEN BY higen` 时才会自动删除，手写组件文件如 `_.js`、`_.styl` 或自定义辅助脚本始终保留。

生成后的单路由模块合并常量并标注纯函数注释：

```js
// web/gen/Todo/api.js —— 单路由独享类型直接内联并标注 /*#__PURE__*/
import req, { reqCap } from '@i18n.site/icode/hix/req.js'
import { bool, enu, str, struct, u32, vec } from '@i18n.site/icode/decode.js'
import { str as strE, struct as structE } from '@i18n.site/icode/encode.js'

const
  R = 'todo',
  TodoD = /*#__PURE__*/ struct([
    /* 0 id */ u32,
    /* 1 title */ str,
    /* 2 done */ bool
  ]),
  TodoErrD = /*#__PURE__*/ enu(2),
  _0 = /*#__PURE__*/ structE([
    /* 0 title */ strE
  ]),
  _1 = /*#__PURE__*/ vec(TodoD)

export const
  TODO_ID = 0,
  TODO_TITLE = 1,
  TODO_DONE = 2,
  TODO_ERR_EMPTY_TITLE = 0,
  add = (title, opt_li) => req(R, 1, _0([title]), TodoD, TodoErrD, opt_li),
  clearAll = /*#__PURE__*/ reqCap.bind(0, R, 2, 0, u32, TodoErrD),
  list = /*#__PURE__*/ req.bind(0, R, 3, 0, _1, 0)
```

```ts
// web/gen/Todo/api.d.ts —— TypeScript 命名元组与索引字面量类型
export type Todo = [id: number, title: string, done: boolean]
export declare const TODO_ID: 0
export declare const TODO_TITLE: 1
export declare const TODO_DONE: 2
```

### 第四步：服务端挂载与启动

在 `src/main.rs` 中引入生成的 `src/gen/mod.rs`，调用 `r#gen::mount_with` 即可自动挂载所有生成路由并统一注入配置：

```rust
use core::time::Duration;

use hio::rt::{Runtime, current_net_core};
use hio_srv::{Response, Router, Server};
use hio_srv_mw::{RealIp, TraceLog};
use hix::RpcCfg;
use hix_captcha::CaptchaLayer;
use hix_cookie::CookieI;
use rusty_alloc_api::RustyAlloc;

// 可选：接入全局内存分配器
#[global_allocator]
static ALLOC: RustyAlloc = RustyAlloc;

#[path = "gen/mod.rs"]
mod r#gen;

fn main() -> hio::IoResult<()> {
  // 初始化全局结构化日志输出
  log_init::init();

  let rt = Runtime::new()?;
  rt.block_on(async move {
    let rpc_cfg = RpcCfg {
      call_timeout: Some(Duration::from_secs(30)),
      slow_threshold: Some(Duration::from_secs(1)),
      ..RpcCfg::default()
    };

    // 通过 mount_with 一次挂载所有生成路由；若使用默认 RpcCfg 可直接调用 r#gen::mount(router)
    let app = r#gen::mount_with(
      Router::new().get("/", || async { Response::ok("ok") }),
      rpc_cfg,
    )
    // 注入实现 captcha_verify::Store 的存储，提供 POST /captcha 取图与 Ext<Captcha> 核验
    .layer(CaptchaLayer::new(captcha_verify::Captcha::new(store)))
    // 挂载设备 Cookie、请求日志与代理真实地址提取中间件
    .layer(CookieI::new())
    .layer(TraceLog::new())
    .layer(RealIp::new().trusted());

    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

跨域名或公网部署时，可在外层叠加 `Cors`（需开启凭据放行并允许 `hix_captcha::CAPTCHA_HEADER` 请求头）与 `BodyLimit` 中间件，并通过 `.with_tls` 或 `serve_h3` 启用 HTTPS 与 HTTP/3。

### 第五步：配置前端网络与验证码

浏览器应用统一从 `@i18n.site/icode/hix/net.js` 导入配置与共享传输函数，无需修改原生 `globalThis.fetch`：

```js
import {
  NET_BASE,
  NET_FETCH,
  ON_CAPTCHA,
  ON_STATUS,
  net,
  set
} from '@i18n.site/icode/hix/net.js'
import { STATE_NEED_SIGNIN, STATE_TIMEOUT } from '@i18n.site/icode/hix/state.js'

// 可选：设置路由前缀或网关基地址
set(NET_BASE, '/api')

// 可选：替换或包装所有 RPC 与页面请求的传输函数，不影响原生 globalThis.fetch
set(NET_FETCH, (url, init) => {
  console.debug('发起请求', init?.method, url)
  return fetch(url, init)
})

// 注册验证码处理器：通过 submit(token) 原位提交点选答案并返回校验结果（true 表示通过，Uint8Array 为新挑战）
set(ON_CAPTCHA, async (challenge, signal, submit) => {
  await openCaptchaDialog(challenge, signal, submit)
})

// 监听登录态失效、超时等框架状态，返回解绑函数
const off_signin = set(ON_STATUS, STATE_NEED_SIGNIN, () => {
  location.href = '/login'
})
set(ON_STATUS, STATE_TIMEOUT, () => {
  console.warn('请求超时')
})

// 页面普通请求
await net('/health')
off_signin()
```

页面中发起普通 HTTP 请求时也可以直接调用同一个 `net`，从而与 RPC 请求共享基地址、超时钩子与传输包装器。

### 第六步：调用生成接口与打包

组件或页面直接从 `<Comp>/api.js` 导入接口函数与平铺索引常量，运行时自动完成二进制编码、微任务合批与帧解码：

```js
import { ERR_PAYLOAD, ERR_STATE, statusOf } from '@i18n.site/icode/hix/err.js'
import { REQ_HEADER, REQ_SIGNAL } from '@i18n.site/icode/hix/opt.js'
import {
  TODO_DONE,
  TODO_ERR_EMPTY_TITLE,
  TODO_ID,
  TODO_TITLE,
  add,
  list,
  progress
} from './gen/Todo/api.js'

// 同一微任务内发往同路由的多次调用自动合并为单次 PUT 发送
const [added, all] = await Promise.all([
  add('整理文档'),
  list(),
])

// 使用解构或平铺数字索引常量读取结构体字段
const [id, title, done] = added
console.log(id, title, done, all.map((x) => x[TODO_TITLE]))
console.log(added[TODO_ID], added[TODO_DONE])

// 业务错误与框架状态分别判断
try {
  await add('  ')
} catch (err) {
  if (err === TODO_ERR_EMPTY_TITLE) {
    console.log('标题不能为空')
  } else {
    const info = statusOf(err)
    if (info) {
      console.log('框架状态拒绝:', info[ERR_STATE], info[ERR_PAYLOAD])
    }
  }
}

// 流式调用返回原生 AsyncGenerator，支持传入中断信号或附加请求头
const ac = new AbortController()
for await (const val of progress(6, 100, [
  [REQ_SIGNAL, ac.signal],
  [REQ_HEADER, [['x-trace', 'demo']]],
])) {
  console.log('进度:', val)
}
```

最后使用 Rspack、Bun、esbuild 或 Vite 打包页面脚本：所有工厂调用与只读导出均已带有纯函数注释，未引用到的接口、类型解码器与字段常量会被完整摇树剔除。

## 进阶机制

### 提取器与同批次缓存

同一批并发调用共享请求上下文 `Ctx`。自定义类型实现 `Extract` 后，在同一次批处理请求中按类型标识缓存于线程局部上下文中，避免多个并发子调用重复查询数据库或鉴权信息：

```rust
use hix::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hix_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // 以框架状态码直接拒绝当前子调用
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### 写头屏障与合批规则

HTTP 响应头必须在首个响应体分块之前刷出，因此包含 `SetCookie` 或 `SetHeader` 参数的接口会在编译期被 `RpcHandler::writes_head` 标记为写头调用：

- 批次不含写头调用时，外层中间件写头后立即刷出 HTTP 响应头，子调用并发执行并按完成顺序写回帧。
- 批次包含写头调用时，全部子调用仍同时并发启动，但服务端暂缓刷出响应头并缓存先完成的普通响应帧；直到最后一个写头调用完成或退出后合并响应头并立即发出，随后排空缓存恢复直通流式输出。

前端运行时根据路由与归一化请求头分桶排队：

- 首个条目入队时调度 `queueMicrotask`，同轮事件循环内的兼容调用不额外增加延迟。
- 队列达到数量或字节上限（可通过 `set(NET_BATCH_LEN, ...)` / `set(NET_BATCH_BYTE, ...)` 调整）时立即提前发出。
- 单条超出字节上限的调用、流式调用、声明 `Ext<hix_captcha::Captcha>` / `Ext<hix_captcha::CaptchaToken>` 的主动验证调用（生成 `reqCap` / `streamCap`）以及携带验证码凭证头重试的调用自动绕过队列单独发送，避免互相阻塞或误取消。

### 线协议与状态码

请求方法固定为 PUT，请求体为单个 `icode` 编码的调用列表 `[id_li, func_li, arg_li]`；服务端返回 HTTP 200，在 chunked 或 DATA 流内使用显式长度分帧，解析不依赖传输切包边界：

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

当 `call_id` 为零时表示整批解码失败或批处理超限；其余为对应调用帧或流式分帧。状态字节与前端常量对应关系如下：

- `Ok` / `STATE_OK`：一元调用成功，载荷为返回值字节。
- `StreamItem` / `STATE_STREAM_ITEM`：流式单条推送，载荷为条目字节。
- `StreamEnd` / `STATE_STREAM_END`：流式正常结束。
- `Err` / `STATE_ERR`：业务错误，载荷由接口错误解码器还原后原样抛出。
- `Captcha` / `STATE_CAPTCHA`：触发人机验证，载荷为挑战数据。
- `NeedSignin` / `STATE_NEED_SIGNIN`：未登录或登录态失效。
- `NoPermission` / `STATE_NO_PERMISSION`：权限不足。
- `RateLimit` / `STATE_RATE_LIMIT`：触发限流。
- `Timeout` / `STATE_TIMEOUT`：调用或流式推送超时。
- `MissFunc` / `STATE_MISS_FUNC`：函数编号不存在或已下线。
- `ArgsInvalid` / `STATE_ARGS_INVALID`：请求体、入参或验证码请求头解码失败。
- `BatchLimit` / `STATE_BATCH_LIMIT`：单批调用数量或请求体积超限。
- `Internal` / `STATE_INTERNAL`：服务端内部未预期错误或非 2xx HTTP 状态。
- `MiddlewareErr` / `STATE_MIDDLEWARE_ERR`：中间件拒绝。

### 类型扫描与增量兼容

扫描器从各路由接口的入参、成功值、流条目与业务错误出发，递归追踪工作区路径依赖并单态化泛型结构：

- 入参包装：无业务参数发空载荷；单结构体参数直接解码；单标量、容器、枚举或多参数自动生成带 icode 默认尾注的隐藏包装结构体，并保留 `&str` 借用。
- 向后兼容：尾部连续 `Option` 参数自动标记默认值，旧客户端省略尾部新参数时服务端按 `None` 解码；`Func` 枚举从历史 `func.rs` 读取已有编号与删除占位注释，绝不复用旧号。
- 属性与精度：支持字段级 `#[icode(skip)]`、裸 `#[icode(default)]` 与字面量默认值，并通过 `--bigint-type` 避免双精度浮点丢失大整数精度。
- 类型限制：`HashMap` 与 `HashSet` 需替换为 `BTreeMap` 与 `BTreeSet`；不支持递归图、`&mut`、非 `'_` 显式生命周期及条件编译属性修饰的接口字段。

### 可观测性与中间件

运行时通过标准 `log` 接口自动记录调用耗时、结果状态与结构化上下文：

- 请求与调用日志：`RpcService` 自动记录方法名、源文件位置、执行耗时、超时事件、慢调用告警以及脱敏后的可读入参（自动识别口令、密钥、Cookie 与令牌等敏感名），不透明类型回退为只打印类型名。
- 逐帧流日志：流式调用通过 `FrameTx::stream_tx_fmt` 为每帧记录可读内容与帧间隔时长。
- 内置中间件：`CookieI` 签发并按签发日自动续期 `Partitioned` 设备 Cookie；`RealIp` 在显式启用 `.trusted()` 后解析代理真实 IP；`CaptchaLayer` 结合用户注入的 `Store` 提供 `POST /captcha` 取图端点与 `Ext<Captcha>` 点选自动核验；`CaptchaToken` 解码 `c` 请求头中的无填充 base64url 凭证；`TraceLog` 记录请求完整生命周期；`Cors` 与 `BodyLimit` 提供跨域放行与包体防护。

### 多协议、动态证书与热重启

基于底层事件循环与内核设施提供生产级接入与升级能力：

- 多协议共端口：按需启用 TLS、HTTP/2 与 QUIC、HTTP/3，通过 `serve` 与 `serve_h3` 共享同一路由表、中间件链与停机标志。
- 无锁动态证书缓存：`CertStore` 按单核共享运行，按 SNI 并发合并冷加载请求并支持 S3-FIFO / LRU 淘汰与过期指纹校验，同一缓存分别生成 TCP 与 QUIC 服务端配置。
- 停机排空与零丢包重启：通过 `ShutdownFlag` 或 `with_ctrl_c` 发送 `GOAWAY` 并排空在途请求；Linux 下配合 `eBPF` `SO_REUSEPORT` 迁移、`DcidRoute` QUIC 路由与 `systemd` 通知实现零中断升级，macOS 与无特权环境自动退化为套接字交接排空。

## 模块划分

- [core](https://atomgit.com/net3/hix/tree/main/core)：`hix` 流式批处理内核、状态码、请求上下文、同批提取器缓存、写头屏障与 `StreamTx`。
- [cookie](https://atomgit.com/net3/hix/tree/main/cookie)：`hix_cookie` 单设备 Cookie 中间件 `CookieI` 与 `DeviceId` 提取器。
- [captcha](https://atomgit.com/net3/hix/tree/main/captcha)：`hix_captcha` 内置 `POST /captcha` 中间件 `CaptchaLayer`、自动点选核验提取器 `Captcha` 与底层 `CaptchaToken`。
- [gen](https://atomgit.com/net3/hix/tree/main/gen)：零宏 Rust 语法扫描器与全栈代码生成命令行工具 `higen`。
- [@i18n.site/icode](https://atomgit.com/i18n-site/rs/tree/main/icode.js)：前端 `icode` 编解码及 `hix/*` 模块化浏览器运行时（共享 `net.js` 中心、微任务合批、流分帧原生异步生成器与验证码取消重连）。
- [demo](https://atomgit.com/net3/hix/tree/main/demo)：前后端一体化示例工程，并在 `test/e2e/` 下提供前端端到端测试。

## 构建本仓库

各 crate 对运行时 `hio` 的依赖同时保留了本地 `path` 与版本号，本地开发时需将 [hio](https://atomgit.com/net3/hio) 检出在约定位置；执行发布打包时会自动去除本地路径依赖。
