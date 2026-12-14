# hix 示例工程

一个可直接运行的端到端最小项目：在 Rust 中编写公开异步函数，构建时自动生成服务端分发器与前端模块，浏览器页面通过生成的模块发起调用，体验微任务自动合批、流式推送、验证码独立重试与调用日志。

`Cargo.toml` 设置了 `publish = false`，并用空 `[workspace]` 将示例工程独立出来，使其以真实下游消费方的形态依赖各 crate。

## 运行

```sh
./build.sh          # 生成服务端与前端代码、打包页面脚本并编译服务
PORT=8080 cargo run # 启动后打开终端输出地址
```

构建脚本依次完成下列工序：

- 生成分发器与前端模块：执行 `higen -j web/gen`，自动定位最近的 `Cargo.toml`，扫描 `src/api` 并在 `src/gen` 产出增量函数枚举、路由分发器与自动挂载函数 `mount_with`，同时在 `web/gen/Todo/api.js` 与 `web/gen/Todo/api.d.ts` 输出单路由内联的调用模块、索引常量、纯函数编解码与声明文件。
- 打包浏览器脚本：执行 `bun build web/app.js --outfile web/dist/app.js --target browser --minify`，将页面逻辑、生成模块与 `@i18n.site/icode` 按需摇树打包为单文件 ESM 产物。
- 编译可执行文件：`src/main.rs` 初始化 `log_init` 并配置 `RustyAlloc` 全局分配器，通过 `r#gen::mount_with` 一次性挂载所有生成路由，同时用 `include_str!` 内嵌网页与打包脚本，运行时单进程同源服务，无需额外静态资源服务器。

`src/gen/`、`web/gen/` 与 `web/dist/` 均已加入 `.gitignore`。

## 目录

```text
package.json       声明 @i18n.site/icode 前端运行时依赖
src/api/mod.rs     路由分组定义
src/api/todo.rs    演示特性的异步接口与模型
src/main.rs        服务入口、路由自动挂载与中间件配置
src/gen/           生成的 Func 枚举、路由分发器与 mount/mount_with 入口
web/net.js         通过 set(NET_FETCH, ...) 统计 PUT 次数的传输包装
web/captcha.js     通过 set(ON_CAPTCHA, ...) 注册点击弹窗并在弹窗内完成提交重试
web/app.js         页面交互逻辑与状态渲染
web/gen/           生成的 Todo/api.js 与 Todo/api.d.ts（多路由共享时自动下沉至 api/）
web/index.html     页面骨架
test.js            驱动服务进程与生成模块的端到端测试
```

## 生成代码概览

服务端生成增量函数枚举 `src/gen/func.rs` 与挂载入口 `src/gen/mod.rs`，每个公开异步函数分配永不复用的编号，主程序直接调用 `r#gen::mount` 或 `r#gen::mount_with` 注册路由。

前端单路由仅由当前路由使用的类型与编解码器直接内联在 `web/gen/Todo/api.js` 与 `web/gen/Todo/api.d.ts` 中，仅在跨路由复用时才下沉到 `web/gen/api/`：

```js
// web/gen/Todo/api.js —— 按需导入 req / reqCap，单路由内联纯编解码与索引常量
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
  // 结构字段与业务错误按索引常量导出，便于前端按需摇树内联
  TODO_ID = 0,
  TODO_TITLE = 1,
  TODO_DONE = 2,
  TODO_ERR_EMPTY_TITLE = 0,
  add = (title, opt_li) => req(R, 1, _0([title]), TodoD, TodoErrD, opt_li),
  clear = /*#__PURE__*/ reqCap.bind(0, R, 2, 0, u32, TodoErrD),
  list = /*#__PURE__*/ req.bind(0, R, 3, 0, _1, 0)
```

```ts
// web/gen/Todo/api.d.ts —— TypeScript 命名元组与字面量常量声明
export type Todo = [id: number, title: string, done: boolean]
export declare const TODO_ID: 0
export declare const TODO_TITLE: 1
export declare const TODO_DONE: 2
```

业务代码无需手写编解码细节，直接传入原生参数并获取返回值与错误值的类型推导。

## 页面演示能力

- 自动合批：`web/net.js` 通过 `set(NET_FETCH, ...)` 拦截记录 `PUT` 计数而不触碰 `globalThis.fetch`；同一轮事件循环内的多次 `list()` 自动合并为单次 PUT。
- 写头屏障：`login` 声明了 `SetCookie` 参数，同批并发调用全部写头就绪后再统一发头，使会话 Cookie 与同批响应一起返回。
- 上下文提取：`who` 通过 `Ext<hix_cookie::DeviceId>` 与 `Ext<hio_srv_mw::Ip>` 直接读取中间件解析好的设备号与客户端 IP。
- 验证码核验：服务端通过 `CaptchaLayer` 注入有界内存 `Store` 提供 `POST /captcha` 挑战下发，`clear` 接口仅需声明 `Ext<hix_captcha::Captcha>` 提取器即可由 `higen` 自动生成 `reqCap` 主动弹窗并在核验失败时原位下发新挑战 `Challenge`。
- 流式与中断：`progress` 经由 `StreamTx` 持续推送条目并输出逐帧日志，前端返回原生 `AsyncGenerator`，页面传入 `REQ_SIGNAL` 中断后服务端随即停止生产。
- 类型化错误：`add` 传入空白标题时抛出生成常量 `TODO_ERR_EMPTY_TITLE`。

## 实现说明

示例中验证码由 [captcha_verify](https://crates.io/crates/captcha_verify) 生成 WebP 点选挑战图，通过 `src/main.rs` 构造有界并发淘汰的内存 `Store` 并由 `CaptchaLayer` 自动挂载 `POST /captcha` 与点选核验，同时通过 `Cors` 放行跨域凭据与 `c` 请求头；生产环境可将 `Store` 替换为 Redis 或持久化存储实现多实例共享。

此外示例仅运行单个异步核心，因此内存待办列表直接存放于 `thread_local!` 以省去锁开销；多核部署时应改用每核独立分片或外部存储。

## 测试

```sh
./build.sh
RUST_LOG=info bun test ./test.js
```

端到端测试启动编译产物并等待就绪文件，随后通过 `@i18n.site/icode/hix/net.js` 与 `web/gen/Todo/api.js` 校验静态页面、摇树打包产物、增删查改、类型化业务错误、设备 Cookie、`POST /captcha` 与跨域预检、`clear` 挑战响应及流式推送。

更细粒度的运行时边界覆盖（多语言编码、合批队列拆分、取消竞态与摇树验证）位于 `test/e2e/` 与 `@i18n.site/icode` 测试套件。
