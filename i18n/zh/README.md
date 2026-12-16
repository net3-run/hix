# hix

在 Rust 中定义异步函数，用 [higen](https://atomgit.com/net3/hix/tree/main/gen) 生成服务端分发器和浏览器调用模块。浏览器通过二进制 PUT 发送请求，普通调用可合批，流式调用可逐项读取和取消。

## 模块布局

- [core](https://crates.io/crates/hix) 解析请求、并发执行子调用并按完成顺序发送响应帧。同一批调用共用上下文和提取结果。
- [cookie](https://crates.io/crates/hix_cookie) 提供设备 Cookie 和当前用户提取器。
- [captcha](https://crates.io/crates/hix_captcha) 提供取题和答案校验。
- [gen](https://atomgit.com/net3/hix/tree/main/gen) 扫描 Rust 接口，维护稳定的函数编号，生成 Rust、JS 和 TypeScript 声明。
- [WebC hix](https://webc.site/zh/ui/hix) 负责请求合批、读帧、重试和状态回调。只需自定义界面时可参考[待办示例](https://atomgit.com/net3/hix/tree/main/demo)。

## 后端易用性

### 纯约定、零宏接口定义

遵循 [hpc](https://github.com/i18n-site/hpc) 的目录约定，根目录下的公共子模块会被扫描并对应路由组；子模块内的公共 async 函数将直接作为接口暴露，无需对业务函数添加过程宏注解。

例如，目录映射如下：

- api/mod.rs 中的 pub mod pub_api 被暴露为路由模块 gen::pub_api
- api/auth.rs 中的 pub async fn signin 被暴露为该组下的一个接口。

参数在语法解析期间按类型自动分类：

- 框架基础类型与句柄（包括 &Ctx、SetCookie、SetHeader 和 StreamTx）不会包含在前端参数列表中。
- 当前用户用 `Uid(uid): Uid` 声明，设备标识用 `Ext<hix_cookie::DeviceId>` 声明。两者都由服务端提供。
- 所有其余参数均按声明顺序映射到前端调用参数，整个负载作为 icode 传输。

业务函数示例：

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

// 一元调用：无需自定义错误类型时，可省略第二个泛型参数。
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// 自定义提取器与强类型业务错误。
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

// SetCookie 或 SetHeader 会让生成器设置 FuncMeta::writes_head。
pub async fn signin(
  device: Ext<hix_cookie::DeviceId>,
  _captcha: Ext<hix_captcha::Captcha>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if pwd.len() < 6 {
    // 业务错误通过 ? 自动转换为强类型错误帧。
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// 服务器端流式推送：通过 StreamTx 持续发送条目。
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // 当客户端断开连接时，send 会返回错误；立即退出并释放上游任务。
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### 获取当前用户

路由挂载 `.layer(CookieI::uid(lookup_uid))` 后，框架把设备标识和访问域名传给异步查询函数。业务函数在参数中解构 `Uid(uid): Uid`，函数体内的 `uid` 类型为 `u64`。

```rust
use hix::Result;
use hix_cookie::{DeviceId, Uid};

async fn lookup_uid(device: DeviceId, host: &str) -> Result<u64> {
  // 由应用查询并校验会话。
  load_session_uid(device.bin(), host).await
}

pub async fn me(Uid(uid): Uid) -> Result<u64> {
  Ok(uid)
}
```

同一批请求最多查询一次。`Ok(0)` 表示访客，默认跳过业务函数并返回该调用的 `State::NeedSignin`。允许访客的接口写 `Uid(uid_or_0): Uid`，未登录时收到 `0`。修改参数名后请重新运行 `higen`。需要校验请求头中的登录凭据时，参见 [设备与用户提取器](https://atomgit.com/net3/hix/blob/main/cookie/i18n/zh/README.md#获取当前用户)。

### 提取器与批内缓存

中间件通过 `hio_srv::Ctx::set_shared` 为请求提供查询服务。提取器用 `Ctx::shared::<T>()` 借用服务，用 `Ctx::extract::<T>().await` 获取批内共享的结果。

需要完整用户资料时，`AuthUser` 可以复用 `Uid`。同批调用同时使用 `Uid` 和 `Ext<AuthUser>` 时，会话与资料各查一次。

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

提取器之间的依赖应保持无环。并发调用共享成功结果和错误。首次提取被取消时，等待者收到 `State::Internal`。

### 写头屏障与并发执行

生成器根据 `SetCookie` 和 `SetHeader` 参数标记需要写响应头的调用。没有写头调用时立即发头。否则，所有调用并发执行，响应帧暂存到有界队列，最后一个写头调用释放后发头。写头调用遇到队列已满或超时时会提前释放，因此必须在发送第一帧前设置好响应头。

### 路由、中间件与启动

路由采用基于链式的泛型组装，支持普通 HTTP 路由与分组批处理路由共存；所有路由和中间件均在编译时完成单态化，无动态分派开销。各层按注册顺序从内到外包裹；后注册的层位于外侧，先接收到请求。

```rust
use hio::srv::Server;
use hix_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // 公开组：挂载设备标识 Cookie 中间件
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // 认证组：在合并至主路由前，可选地附加独立中间件
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // 常规 HTTP 路由。
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // 共享的外层中间件。
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // 跨域设备 Cookie 需要显式启用凭证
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

底层的 hio_srv::Server 提供了驱动显式入口 Server::on(core, addr) 和 Server::with_listener(listener)；启用 h3 特性后，with_alt_svc 和 serve_h3(app, h3_cfg) 允许在同一端口上同时提供 HTTP/1.1、HTTP/2 和 HTTP/3 服务，并共享相同的路由、中间件和关闭标志。

### 中间件与请求工具

从 [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) 和 [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) 中提炼为线程本地中间件和提取器。设备 Cookie 由 `hix_cookie` 提供，通用 HTTP 中间件由 `hio_srv_mw` 提供，验证码凭证由 `hix_captcha` 提供：

- CookieI：使用单一的 i Cookie，其值由十六字节设备标识符加固定四位签发日期组成；当缺失或格式无效时，生成随机字节并以 base64url 编码下发，属性包含 `HttpOnly`、`Secure`、`Path=/` 和 `SameSite=Lax`，最长有效期四百天。
- 自动续期：默认签发满 12 天或签发日领先当前日期超过一个续期间隔时，保留设备标识并更新签发日；间隔内的请求不写入响应头。边缘代理使用前 22 个字符作为稳定的路由键。
- `CookieDomain::AUTO_TLD` 默认从 `X-Forwarded-Host` 提取可注册域名，缺失时使用请求目标或 `Host`。例如 `api.example.com.cn` 使用 `example.com.cn`。代理须覆盖客户端传入的转发头。也可用 `CookieDomain::fixed` 固定域名，或用 `CookieDomain::HOST_ONLY` 限定到当前主机。
- RealIp：代理请求头默认不受信任；调用 .trusted() 后，按 CF-Connecting-IP、X-Real-IP、X-Forwarded-For 的优先级顺序解析客户端真实地址，若无匹配请求头或未启用信任则回退到对端连接地址。
- `CaptchaToken` 读取未经验证的答案字节。需要自动校验时，挂载 `CaptchaLayer` 并在业务函数中声明 `Ext<Captcha>`。
- `Cors` 处理跨域预检。验证码随请求体传输，无需单独配置请求头。
- BodyLimit：在中间件阶段校验请求体字节长度限制，超出时返回 413 Payload Too Large。
- TraceLog：当对应的 Info 日志目标启用时，记录每次请求的方法、路径、状态码、对端地址及微秒级耗时。

## 线路协议与状态码

### 请求与响应帧结构

客户端使用 PUT，按下列顺序将 `CallLi` 编码成 icode 二进制请求体。

- `id_li` 存放本批次内唯一的非零调用编号。
- `func_li` 存放对应的函数编号。
- `arg_li` 存放各调用的 icode 参数字节。
- `extra_li: Vec<CallExtra>` 存放请求扩展，默认空列表。它独立于前三个等长列表。

每个 `CallExtra` 由 `kind: u8` 和 `data: Vec<u8>` 组成。类型编号从 1 到 255，同一请求内不能重复。未知的非零类型保留在 `ctx.extra_li`，各扩展与参数共用单项和总字节限制。增加扩展时分配固定编号，已有编号保持不变。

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

JS 对应的扩展编码为 `vec(struct([u8, bytes]))`。普通调用自动写入空列表。自定义扩展通过 `REQ_EXTRA_LI` 传入，每一项都是 `[类型编号, Uint8Array]`。例如下面的类型编号由应用双方约定。

```js
import { REQ_EXTRA_LI } from './ui/hix/_.js'
import { list } from './ui/Todo.hix/api.js'

const TRACE = 200,
  CONTEXT = 201,
  extra_li = [[TRACE, traceBytes], [CONTEXT, contextBytes]]

await list([[REQ_EXTRA_LI, extra_li]])
```

旧版三列请求体与新版协议不兼容，需要同时升级 JS 客户端和 Rust 服务端。

响应体直接传输二进制帧。HTTP/1.1 的 chunk 和 HTTP/2、HTTP/3 的 DATA 帧都可能拆开或合并 RPC 帧。客户端按下面的长度字段解析。

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

在同一批次内，不同的 call_id 按实际完成顺序写回；服务器端流式端点会为同一 call_id 连续发出多个 StreamItem 帧，随后接一个 StreamEnd 或错误帧。当 call_id 为 0 时，表示批次级帧结构错误，例如解码失败、计数溢出或大小超出限制。

### 状态码定义

底层表示对单个调用状态使用 u8；框架保留以下语义：

- Ok：一元调用成功；负载为返回值的 icode 字节
- StreamItem：单个流式数据项；负载为该数据项类型的 icode 字节
- StreamEnd：流式传输正常结束；负载为空
- Err：返回业务层错误；负载为端点错误类型的 icode 字节
- Captcha：需要人工验证；负载为可选的验证码挑战数据
- NeedSignin：未登录或会话已过期
- NoPermission：权限不足
- RateLimit：触发速率限制
- MissFunc：未找到函数序数值或该函数已停用
- ArgsInvalid 表示请求体或参数无法解码、扩展类型为零或重复、验证码答案为空，或多个调用共用一份答案。
- BatchLimit：单批次调用次数或负载大小超出限制
- Internal：意外的服务器内部错误
- MiddlewareErr：中间件拒绝或执行失败

### 验证码重试机制

`ExtraKind::CaptchaAnswer` 的固定编号是 `1`，对应 JS 的 `EXTRA_CAPTCHA_ANSWER`。载荷为非空答案字节。每次提交只发送原调用，并保留其他类型的扩展。再次答题会替换上一份答案。普通请求和流式请求共用此协议。

多个调用分别触发验证时，每个调用有独立的提交函数。服务端拒绝同一批次的多个调用共用验证码答案。

## 代码生成与增量演化

### 扫描与命令行参数

该 CLI 工具通过 clap_args 解析参数，并扫描指定源目录下的公开模块和函数：

```sh
webc add hix -o web/ui
bun i
higen src/api --js web/ui
```

- 位置参数指定项目或 API 目录，生成器在项目的 `src/gen` 输出 Rust 枚举和分发器。
- `--js` 指定前端调用模块及类型声明的输出目录。
- `--icode-pkg` 指定编解码模块的包名或路径，默认为 `@i18n.site/icode`。
- `--hix-js` 指定客户端入口，默认值为 `./hix/_.js`。相对路径从 `--js` 指定的目录开始解析。
- `--bigint-type` 指定按 BigInt 编解码的类型别名，可用逗号分隔或重复传入。

### 增量稳定的枚举与参数结构体生成

每次扫描首先读取已有的生成文件，并按函数全名对齐编号；新函数分配下一个顺序编号，已删除函数保留其编号作为注释占位且永不复用，同名恢复的函数继续沿用原始编号，从而在灰度发布和热重启过程中确保跨版本的协议兼容性：

```rust
// 请勿编辑，由 higen 生成

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

对于业务函数参数（不含框架参数），以下规则自动适用：

- 零业务参数：直接发送空载荷；不生成结构体。
- 单个业务参数本身已是自定义结构体：直接复用该结构体。
- 单个标量、容器或枚举输入参数，以及多参数函数，会在生成文件中自动合成一个隐藏输入结构体以承载 icode 元数据尾部注解，便于日后在末尾追加可选参数而不破坏旧客户端兼容性。
- 若业务函数的参数为 &str 或 &[u8]，生成的参数结构体将自动携带生命周期参数，并以零拷贝方式从请求缓冲区借用数据；末尾连续的 Option 参数会自动标注 icode 默认值标记。

### 类型可达性追踪与校验

扫描器从各路由暴露的根接口类型出发，沿参数、返回值、StreamTx 项及业务错误向下追踪，定位跨模块和工作区引用的自定义结构体、枚举和类型别名：

- 仅生成接口实际可达的类型；内部私有数据结构不会暴露给前端。
- 泛型结构体按接口的类型参数进行单态化展开；类型别名则透明解析。
- 字段级的 skip 和 const 默认值属性会同步处理；若默认值包含无法在静态侧求值的复杂表达式，将在扫描阶段报告错误。
- 对于需要完整六十四位精度的整数类型，--bigint-type 将指定别名映射到 BigInt 编解码器，以避免浏览器双精度浮点数带来的精度损失。
- 若某个可达的自定义类型缺少 icode 的 Encode 或 Decode 派生，扫描阶段将报告包含精确文件路径的错误。

### JS 产物结构与注释透传

遵循 [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) 的静态编译风格，前端代码生成以纯 Rust 实现，不依赖宿主 Node 或 Bun 运行时：

- 路由 `todo` 生成 `web/ui/Todo.hix/api.js` 和 `api.d.ts`。根路由放在 `Root.hix/`。调用模块从 `../hix/_.js` 按需导入 `req`、`reqCap`、`stream` 和 `streamCap`。
- 结构体和元组用数组表示，字段索引、枚举编号以数字常量导出。跨路由复用的定义放在 `api.hix/`。
- `api.d.ts` 保留命名元组、枚举联合类型与函数签名。Rust 文档注释同步输出到 JS 和类型声明中。

## 前端接入

### 分开安装界面和后端接入

在 `web/ui/Todo.hix/_.js` 中导入生成的 `./api.js`，将请求回调注册给 `Todo`。生成器保留手写的 `_.js`。发布时，`Todo` 只依赖界面模块，`Todo.hix` 依赖 `Todo` 和 `hix`。

验证码也遵循这个约定。运行 `webc add Captcha` 可以自行提供回调。运行 `webc add Captcha.hix` 会同时安装界面和后端接入，初始化示例见 [Captcha.hix](https://webc.site/zh/ui/Captcha.hix)。

### 运行时配置

在站点入口分别配置网址、验证码和状态回调。各模块使用自己的 `set(数字常量, 值)`。初始化与生成代码应导入同一个客户端入口。以下示例使用 demo 自己的验证码弹窗。

```js
import {
  NET_BASE, netSet, SOLVE, captchaSet, STATE_RATE_LIMIT, statusSet
} from './ui/hix/_.js'
import captchaSolve from './captcha/_.js'
import { captchaLoad } from './net.js'

netSet(NET_BASE, '/api')
captchaSet(SOLVE, captchaSolve(captchaLoad))
const off = statusSet(STATE_RATE_LIMIT, () => {
  console.warn('请求过于频繁')
})
```

示例中，`captchaLoad(signal)` 获取挑战字节，`captchaSolve(captchaLoad)` 返回弹窗处理函数。客户端传入 `(challenge, signal, submit)`。弹窗调用 `await submit(answer)`，成功返回 `true`，需重试时返回新挑战。调用 `off()` 可移除限流监听。

### 业务调用与自动批处理

下面调用[待办事项示例](https://atomgit.com/net3/hix/tree/main/demo)生成的接口。末尾的可选参数是由数字常量与值组成的二元组列表。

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

批处理与直发规则：

- 同一路由上的单次调用会入队，首个条目调度微任务以批量刷新队列；当队列条目数或编码字节数达到上限时，立即发送该批次。
- 带非空扩展列表的调用、验证码重试、达到单批字节阈值的请求和流式调用均独立发送。

证书缓存、连接排空和热重启由底层 [hio](https://atomgit.com/net3/hio) 提供。

## 构建此工作区

这些 crate 通过 `path` 依赖与注册表 `version` 依赖共同引用运行时，因此必须在当前仓库旁侧检出 [hio](https://atomgit.com/net3/hio) 的副本。`cargo publish` 会移除路径依赖而保留版本依赖，因此本地目录结构不影响发布产物。

## 本地测试

在仓库根目录运行 `bun i`，并确保本机已缓存离线构建所需的 Rust 依赖。将 `tsc` 加入 `PATH` 可同时检查生成的类型声明。

- `./test.sh` 用 cargo-nextest 运行启用全部功能的 Rust 测试。
- `./test.sh -p higen --test generate scan::` 只运行生成器的扫描测试。协议和设备测试可分别用 `-p hix --test wire` 和 `-p hix_cookie --test device` 选择。
- `bun test test/e2e/e2e.test.js` 在临时目录中使用测试服务的 Cargo 清单和锁文件，重新生成 Rust 分发器和浏览器模块，再启动服务验证。首次运行前执行 `./demo/ui.sh` 安装浏览器运行时。单独编译测试服务前，先运行 `cargo run -p higen --bin higen -- test/e2e/e2e_srv -j target/e2e-ui`。
- `./gate.sh --strict` 检查格式、Clippy、浏览器端到端测试、文档和 Rust 测试，失败时不重试。
