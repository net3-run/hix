[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

面向 hio API 技术栈的零宏扫描与代码生成工具。

从约定的目录中读取 Rust 源代码，解析所有可从公开异步函数到达的线格式类型，并输出稳定的 Rust 分发器以及浏览器编解码模块，后者与 Rust icode 字节兼容。

## 安装

```sh
cargo install --path gen
```

## 使用

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

参数：

- `<api_dir>`：包含 `mod.rs` 或 `lib.rs` 的目录；其下每个公开子模块映射到一个路由组。
- `--rs`：`func.rs`、`mod.rs` 及按路由生成的分发器文件的输出目录。
- `--js`：编解码模块、常量及 `.d.ts` 声明文件的输出目录。
- `--runtime`：前端运行时的导入路径，默认为 `./_.js`。
- `--icode-pkg`：前端 icode 运行时的包名或源码路径，默认为 `@i18n.site/icode`。
- `--bigint-type`：映射到 `u64n` 或 `i64n` BigInt 编解码的类型别名；可重复传入或用逗号分隔。

## 扫描约定

路由是 `api_dir` 下的公开子模块；模块内每个公开 `async fn` 即为一个接口，参数顺序定义了线格式顺序。嵌套在路由下的公开子模块仍归属该路由组。

框架参数不计入前端签名：

- `&Ctx`。
- `SetCookie` 和 `SetHeader`——若出现其中任意一个，该接口将被标记为写入响应头。
- 用 `use hix_cookie::Uid;` 导入后，在参数中写 `Uid(uid): Uid`。函数体内的 `uid` 类型为 `u64`。生成器根据参数类型和导入路径识别当前用户，支持导入别名，业务模块自定义的同名类型仍按业务参数处理。
- `Uid` 默认要求登录，生成 `Uid::require(&_ctx)`。当绑定名恰好为 `uid_or_0` 时，如 `Uid(uid_or_0): Uid` 或 `uid_or_0: Uid`，生成 `Uid::or_0(&_ctx)`，允许访客以 ID 0 调用。绑定名决定登录要求，改名后需要重新生成调度器。客户端签名保持不变。
- `Ext<T>` 用于其他提取器，以 `Ext(Rc<T>)` 形式传入。验证码提取器使用别名也会生成对应的验证码调用。
- `StreamTx<T>`——将该接口标记为服务端流式调用；条目类型为 `T`。

其余所有参数均为业务输入参数。函数返回 `hio_api_core::Result<T>` 或 `hio_api_core::Result<T, E>`；流式函数返回 `hio_api_core::Result<()>` 或 `hio_api_core::Result<(), E>`。线级 `Result<T, E>` 的输入参数或流元素必须显式指定两个类型参数，并渲染为 `core::result::Result`。

生成的工件路径必须为 ASCII 格式。ASCII 大小写折叠后，路径会与内置文件及彼此之间进行重复检查；非 ASCII 路径或冲突项将在写入任何文件前终止生成。

## 稳定的函数编号

生成前，系统会读取上一版 `Func` 枚举。现有变体保留其编号；已删除的变体以 `// Variant = Id,` 注释形式保留；新变体的编号接续历史最高编号之后。编号绝不会重新分配给其他函数，因此旧客户端在金丝雀升级期间仍能保持兼容。编号仅来源于输出目录中的 `func.rs`：若该文件缺失而其他生成文件仍然存在、不可读或无法解析，则生成直接失败，不会重新编号；删除整个输出目录是重新编号的明确方式。

## 输入参数包装

业务输入参数在统一入口进行解码：

- 无业务输入参数：请求负载为空。
- 唯一的业务输入是一个结构体：该结构体被直接解码。
- 唯一的业务输入是标量、容器、元组或枚举，或存在多个输入：系统将生成一个隐藏的 `#[derive(icode::Decode)] struct __<Route><Fn>Args`。
- `&str` 的借用关系得以保留，因此包装结构体带有生命周期参数；`&[u8]` 存储为 `Vec<u8>`，在调用时重新借用。
- 末尾连续的 `Option<T>` 字段会自动获得 `#[icode(default)]` 属性，以便旧版客户端可以省略这些字段。

每条路由还会生成一个实现 `RpcHandler` 的 `Service`，以及一个供 `Router::put` 使用的 `service()` 构造函数。

## 类型可达性

扫描器沿输入参数、返回值、流式条目和业务错误追踪 `mod`、`use` 和 `pub use`，覆盖工作空间内的路径依赖，仅生成真正可达的类型。

- 泛型结构体和枚举根据具体类型参数进行单态化。
- `type` 别名会自动展开；通过 `--bigint-type` 指定的别名不会生成文件，而是直接使用 BigInt 编解码器。
- 字段级的 `#[icode(skip)]`、`#[icode(default)]` 以及字面量形式的 `#[icode(default = ...)]` 会同步到模式中；孤立的 `#[icode(default)]` 仅当存在可静态复现的 `Default::default()` 时才会被派生。
- 容器级和字段级的 `#[icode(...)]` 均会严格解析；未知属性以及 `default = ...` 始终会产生错误。
- 当以下情况发生时，生成会失败并报告源文件及行号：手写了 `Default` 实现、枚举缺少 `#[default]` 或存在多个 `#[default]`、存在 `Result` 类型字段、默认值不是字面量、未指定默认值的字段位于具有默认值的字段之后、或可达类型缺少 `Encode`/`Decode` 派生。

## 前端产物

前端产物与 `icode.js` 一一对应：

- 重复的复合表达式会被提取到 `_e.js` 和 `_d.js` 中，并标记 `/*#__PURE__*/`；同一命名空间中传输格式相同的类型会直接重新导出首个编解码器。
- 每个命名类型会生成 `<Name>E.js` 和 `<Name>D.js`。
- 结构体字段索引以 `export const Name = { field: 0 }` 的形式导出；枚举变体编号以类似方式导出。
- 每个路由生成 `<route>.js`，从 `--runtime` 导入 `req` 和 `stream`，并绑定函数编号、输入编码器、结果解码器和错误解码器。
- `ty.d.ts` 中声明结构体的命名元组、只读索引常量、枚举联合类型以及携带载荷的变体。
- `///` 文档注释会被保留到 JS 和 `.d.ts` 中，并转换为 JSDoc。

## 限制

- `HashMap` 和 `HashSet` 没有 icode 编解码器；请改用 `BTreeMap` 和 `BTreeSet`。
- 递归类型会被拒绝，因为生成的 JS 编解码器无法表达循环引用。
- `&[u8]` 输入在包装结构体中被解码为 `Vec<u8>`，并在调用时重新借用，因为 icode 没有针对借用字节切片的解码器。
- `Cow` 仅支持 `str`；显式生命周期仅允许 `'_`，而 `'static` 和命名生命周期会被拒绝；不支持可变借用输入。
- `cfg` 和 `cfg_attr` 不能用于条件控制 API 项、结构体字段或枚举变体；生成器无法在命令行上评估目标特性，会报告错误并附带源代码位置。
