[![crates.io](https://img.shields.io/crates/v/higen.svg)](https://crates.io/crates/higen) [![docs.rs](https://img.shields.io/docsrs/higen)](https://docs.rs/higen) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hix/blob/main/gen/README.md) [![简体中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hix/blob/main/gen/i18n/zh/README.md)

# higen

hix 技术栈的零宏扫描与代码生成工具。

工具读取约定目录下的 Rust 源码，解析公开异步函数可达的全部线格式类型，输出增量稳定的 Rust 服务端分发器，以及与 Rust `icode` 字节级一致、支持按方向摇树的浏览器模块。

## 安装

```sh
cargo install --path gen
```

## 使用

```sh
higen -j web/gen
```

参数：

- `<dir>`：目标 crate 目录、子目录或源码文件，默认 `.`；工具会自动查找最近的 `Cargo.toml`，从 `src/api`（或 `src/rpc` 等显式指定的 `src/` 下自定义模块目录，以及无 `src/api` 时的 `src/lib.rs`）扫描接口，并固定将服务端产物输出到同包 `src/gen`。
- `-j` / `--js`：必填，前端组件目录、共享模块与声明文件输出目录。
- `-s` / `--shared`：跨多条路由共享的类型与纯函数组合子目录名，位于 `--js` 之下，默认 `api`。
- `--icode-pkg`：前端 `icode` 编解码与 `hix/*` 运行时包名或源码路径，默认 `@i18n.site/icode`。
- `--bigint-type`：需要映射到 `u64n` 或 `i64n` BigInt 编解码的类型别名，可重复传入或用逗号分隔。

## 扫描约定

路由是入口目录（默认 `src/api`）下的公开文件或文件夹模块，模块内的每个公开异步函数都是一个接口并自动转为前端小驼峰命名，参数顺序即线格式顺序。路由文件夹下嵌套的公开子模块仍归入同一路由并检查小驼峰重名冲突。

同时在 `src/gen/mod.rs` 生成 `mount` 与 `mount_with` 自动挂载所有路由，业务代码无需逐个手动注册。

框架参数不会进入前端签名：

- `&Ctx`。
- `SetCookie` 与 `SetHeader`，出现任一即把接口标记为写响应头。
- `Ext<T>`，从请求上下文提取后以 `Ext(Rc<T>)` 传入。
- `StreamTx<T>`，把接口标记为服务端流式调用，条目类型为 `T`。

其余参数都是业务入参。函数返回 `hix::Result<T>` 或 `hix::Result<T, E>`，流式函数返回 `hix::Result<()>` 或 `hix::Result<(), E>`。线级 `Result<T, E>` 入参或流元素必须写明两个类型参数，并渲染为 `core::result::Result`。

生成产物的路径必须为 ASCII。写出之前会按 ASCII 大小写折叠对所有产物与内置保留路径查重，非 ASCII 路径或冲突直接中止。

## 稳定函数编号

生成前会读取上一次的 `func.rs`。已有变体保留编号，已删除的变体以注释占位保留，新变体从历史最大编号之后顺延且永不复用。编号只来源于输出目录中的 `func.rs`：它缺失而其他生成文件仍在、不可读或不可解析时，生成直接失败；删除整个输出目录才是显式重编号。

## 入参包装

业务入参统一在一处解码：

- 没有业务入参：请求载荷为空。
- 唯一业务入参是结构体：直接解码该结构体。
- 唯一业务入参是标量、容器、元组或枚举，或存在多个入参：生成隐藏包装结构体 `__<Route><Fn>Args`。
- `&str` 保留借用，包装结构体因此带上生命周期；`&[u8]` 以 `Vec<u8>` 存储，调用时再借用。
- 尾部连续的 `Option<T>` 自动附加 `#[icode(default)]`，旧客户端可以省略。

每个路由同时生成实现 `RpcHandler` 的 `Service` 与供 `Router::put` 使用的 `service()` 构造器。

## 日志元数据与可读格式化

生成器基于扫描阶段收集的源码位置与类型架构，为接口自动产出调用日志支持代码，业务类型无需手动实现格式化 trait：

- 生成 `LOG_TARGET` 与每个接口的 `FuncMeta`，包含路由函数名、相对源文件路径、行号与流式标记，并实现 `RpcHandler::func_meta`。
- 为业务入参、业务错误及流式条目生成格式化辅助函数，递归展开公开结构体字段与枚举变体，并对长字符串与长容器做安全截断，字节切片统一摘要为字节长度。
- 依据参数名与字段名自动识别并脱敏密码、口令、密钥、Cookie 与令牌等敏感字段；含私有字段但未含敏感字段且实现 `Debug` 的非泛型结构体回落到 `Debug` 输出，其余不透明类型仅输出类型名。
- 含 `StreamTx` 的流式接口自动通过 `FrameTx::stream_tx_fmt` 绑定条目格式化器，发送每帧数据时直接以可读形式输出日志。

## 类型可达性

扫描器沿入参、返回值、流式条目与业务错误追踪模块与重导出路径，覆盖所在工作区的路径依赖，并分别追踪编码与解码方向的可达集合：

- 泛型结构体与枚举按具体实参单态化。
- `type` 别名自动展开；`--bigint-type` 指定的别名不生成文件，直接使用 BigInt 编解码。
- 字段上的 `#[icode(skip)]`、`#[icode(default)]` 与字面量 `#[icode(default = ...)]` 会同步进模式；裸 `#[icode(default)]` 只按能静态复现的默认值推导。
- 容器级与字段级的 `#[icode(...)]` 都严格解析，未知属性与容器级值默认一律报错。
- 手写 `Default`、枚举缺少或存在多个 `#[default]`、`Result` 字段、默认值不是字面量、默认字段之后还有未标记默认的字段，或可达类型缺少 `Encode`、`Decode` 派生时，生成失败并给出来源文件与行号。

## 前端产物

生成的 JS 与 TypeScript 声明与组件目录约定对齐，按单路由内联与多路由下沉策略组织，无需手写重导出转发文件：

- 路由调用模块：每个路由输出 `<PascalRoute>/api.js` 与 `<PascalRoute>/api.d.ts`（根路由输出为 `api.js` 与 `api.d.ts`），函数名转为小驼峰，按需从 `--icode-pkg` 下的 `hix/req.js` 与 `hix/stream.js` 导入运行时，无参函数通过 `.bind` 直接绑定，合成参数或返回值包装就地内联去重，空入参、空返回值或无错误时传数字零；合并 `const` 与 `export const` 声明，工厂调用与默认构造均标注 `/*#__PURE__*/` 与 `/*#__NO_SIDE_EFFECTS__*/`。
- 自动下沉与按方向编解码：仅被单个路由使用的类型、常量与编解码器直接内联在当前路由 `api.js` 与 `api.d.ts` 中；只有被两个及以上路由共享的类型与纯组合子才会下沉到 `--shared` 目录（默认 `api/`），输出公共 `_e.js` / `_d.js`、平铺常量文件 `<模块>/<Name>.js`、`<Name>.d.ts` 与定向编解码 `<Name>E.js` / `<Name>D.js`。
- 声明与注释透传：`///` 注释透传到 JS 与 `.d.ts` 生成物并转换为 JSDoc，声明文件用命名元组与联合类型保留字段名、只读常量字面量类型与可选参数，流式接口声明返回原生 `AsyncGenerator`。
- 安全清理过期产物：重新生成时仅当多余 `.rs`、`api.js`、`api.d.ts` 或 `--shared` 目录下的旧文件首行包含 `// DON'T EDIT , GEN BY higen` 时才会移除，不触碰手写组件代码。

## 限制

- `HashMap` 与 `HashSet` 没有 `icode` 编解码，请改用 `BTreeMap` 与 `BTreeSet`。
- 递归类型会被拒绝，因为生成的 JS 编解码无法表达循环。
- `&[u8]` 入参在包装结构体中按 `Vec<u8>` 解码，调用时再借用，因为 `icode` 没有借用字节切片的解码器。
- `Cow` 仅支持 `str`；显式生命周期只允许 `'_`，`'static` 与命名生命周期会被拒绝；可变借用入参不支持。
- `cfg` 与 `cfg_attr` 不能门控 API 项、结构体字段与枚举变体；生成器无法在命令行求值目标特性，会带源码位置报错。
