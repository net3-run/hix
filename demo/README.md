# hix 示例工程

一个可直接运行的端到端最小项目：在 Rust 中编写公开异步函数，构建时自动生成服务端分发器与前端模块，浏览器页面通过生成的模块发起调用，体验微任务自动合批、流式推送、验证码独立重试与调用日志。

`Cargo.toml` 设置了 `publish = false`，并用空 `[workspace]` 将示例工程独立出来，使其以真实下游消费方的形态依赖各 crate。

## 运行

```sh
./build.sh          # 生成服务端与前端代码、打包页面脚本并编译服务
PORT=8080 cargo run # 启动后打开终端输出地址
```

首次构建时，`ui.sh` 调用 WebC CLI 安装纯 JS 组件 `hix` 和它依赖的 `rx`。使用本地 WebC 仓库时，先在该仓库运行 `bun dl`，再在本目录执行 `WEBC_DIR=/path/to/webc ./build.sh`。这样可以直接测试尚未发布的组件。

- `higen -j web/ui` 扫描 `src/api`，在 `src/gen` 生成 Rust 分发器，在 `web/ui/Todo.hix` 生成调用代码和类型声明。
- `bun build` 按需打包页面、生成模块、客户端和 `@i18n.site/icode` 编解码器。
- `cargo build` 编译服务端并将页面和脚本嵌入可执行文件。

## 目录

```text
package.json       声明 @i18n.site/icode 依赖
src/api/mod.rs     路由分组定义
src/api/todo.rs    演示特性的异步接口与模型
src/main.rs        服务入口、路由自动挂载与中间件配置
src/gen/           生成的 Func 枚举、路由分发器与 mount/mount_with 入口
web/net.js         通过 netSet(NET_FETCH, ...) 统计 PUT 次数，并提供验证码加载函数
web/captcha/_.js   自定义点选弹窗，演示注入取题和提交函数
web/captcha/codec.js  页面与端到端测试共用的题目解码和答案编码
web/app.js         通过 captchaSet(SOLVE, ...) 注册弹窗，绑定页面交互和状态渲染
web/ui/hix/        WebC 安装的二进制 RPC 客户端
web/ui/Todo.hix/   higen 生成的 api.js 与 api.d.ts
web/index.html     页面骨架
test.js            驱动服务进程与生成模块的端到端测试
```

## 生成代码概览

服务端生成增量函数枚举 `src/gen/func.rs` 与挂载入口 `src/gen/mod.rs`，每个公开异步函数分配永不复用的编号，主程序直接调用 `r#gen::mount` 或 `r#gen::mount_with` 注册路由。

生成的 `web/ui/Todo.hix/api.js` 从 `../hix/_.js` 按需导入请求函数。该路由独用的编解码器直接内联，多路由共享的定义才放进 `web/ui/api.hix/`。类型声明从同一客户端导入 `ReqOptLi`。页面可直接使用生成的接口和字段索引。

```js
import { TODO_TITLE, list } from './ui/Todo.hix/api.js'

const rows = await list()
for (const row of rows) console.log(row[TODO_TITLE])
```

## 页面演示能力

- 自动合批：`web/net.js` 通过 `netSet(NET_FETCH, ...)` 拦截记录 `PUT` 计数而不触碰 `globalThis.fetch`；同一轮事件循环内的多次 `list()` 自动合并为单次 PUT。
- 写头屏障：`login` 声明了 `SetCookie` 参数，同批并发调用全部写头就绪后再统一发头，使会话 Cookie 与同批响应一起返回。
- 上下文提取：`who` 通过 `Ext<hix_cookie::DeviceId>` 与 `Ext<hio_srv_mw::Ip>` 直接读取中间件解析好的设备号与客户端 IP。
- 验证码核验：服务端通过 `CaptchaLayer` 注入有界内存 `Store` 提供 `POST /captcha` 挑战下发，`clear` 接口仅需声明 `Ext<hix_captcha::Captcha>` 提取器即可由 `higen` 自动生成 `reqCap` 主动弹窗并在核验失败时原位下发新挑战 `Challenge`。
- 流式与中断：`progress` 经由 `StreamTx` 持续推送条目并输出逐帧日志，前端返回原生 `AsyncGenerator`，页面传入 `REQ_SIGNAL` 中断后服务端随即停止生产。
- 类型化错误：`add` 传入空白标题时抛出生成常量 `TODO_ERR_EMPTY_TITLE`。

## 实现说明

示例中验证码由 [captcha_verify](https://crates.io/crates/captcha_verify) 生成 WebP 点选挑战图，通过 `src/main.rs` 构造有界并发淘汰的内存 `Store` 并由 `CaptchaLayer` 自动挂载 `POST /captcha` 与点选核验。答案作为 `extra_li` 的二进制扩展随原调用提交，可与其他扩展共存。生产环境可将 `Store` 替换为 Redis 或持久化存储实现多实例共享。

此外示例仅运行单个异步核心，因此内存待办列表直接存放于 `thread_local!` 以省去锁开销；多核部署时应改用每核独立分片或外部存储。

## 测试

```sh
./build.sh
RUST_LOG=info bun test ./test.js
```

端到端测试启动编译产物并等待就绪文件，随后通过 `web/ui/hix/_.js` 与 `web/ui/Todo.hix/api.js` 校验静态页面、摇树打包产物、增删查改、类型化业务错误、设备 Cookie、`POST /captcha` 与跨域预检、`clear` 挑战响应及流式推送。

更细粒度的运行时边界覆盖（多语言编码、合批队列拆分、取消竞态与摇树验证）位于 `test/e2e/` 与 WebC 仓库的 `test/hix.test.js`。
