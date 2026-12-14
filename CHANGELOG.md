# 变更记录

## 未发布

- `hio_api_gen`：`README.mdt` 的安装路径改为 `cargo install --path gen`，
  并据此重新生成 `README.md`，拆分后不再指向已不存在的 `api/gen`。
- 门禁 `./gate.sh` 的 `cargo fmt` 去掉 `--all`：`--all` 会连带格式化同级
  `hio` 检出，无关改动会让门禁失败；裸 `cargo fmt` 已覆盖全部工作区成员。
- 拆分后的文档链接统一指向 `hio_api`，`hio_srv` / `hio_srv_mw` 指向运行时
  的 `http/` 路径；各级 `README.md` 由 `README.mdt` 重新生成。
- 仅用于测试且不发布的 `hio_api_test` 与 `hio_fixture` 改为纯 `path` 开发
  依赖，`cargo package` 不再因 crates.io 查不到这两个包而失败；`hio_api_gen`
  补充 docs.rs 元数据，`hio_api_captcha` 的开发依赖统一走工作区 `hio` 门面。
- `hio_api_gen`：模块文件循环的诊断路径在 Windows 上统一为 `/`，错误文本与
  跨平台测试不再因反斜杠失配。
- `hio_api_gen`：线级 `core::result::Result<T, E>` 与框架返回
  `hio_api_core::Result<T, E = ()>` 分开建模；线级 Result 入参与流元素渲染为
  `::core::result::Result` 并纳入真实 `cargo build` 验证，框架 Result 作入参或
  线级 Result 作返回值在生成期报错。
- `hio_api_gen`：子模块语法错误只定位一次，不再叠加父模块位置；文件读写、清单
  与目录诊断统一经 `path_text` 输出 `/` 分隔路径。
- `hio_api_gen`：框架原语收敛为 `&Ctx`、`SetCookie`、`SetHeader`、`StreamTx<T>` 与 `Ext<T>`，删除内置的 `Ip`、`DeviceId`、`CaptchaToken` 变体及对 `hio_api_core` 的硬编码路径；业务参数统一写完整路径的 `Ext<T>`（如 `Ext<hio_api_cookie::DeviceId>`），生成器只调用 `Ctx::extract` 并包装 `Ext(Rc<T>)`。端到端生成代码、浏览器测试与文档同步。这是破坏性变更。
- `hio_api_core` 剥离业务与风控约定：`Ctx` 删除 `device_id()` 与 `real_ip()`，改为 `attr()` 读取中间件挂载的请求属性；设备 Cookie 移到 `hio_api_cookie`，验证码移到 `hio_api_captcha`，base64url 编解码下沉到 `hio_http_base::b64`；`hio_api_core` 不再依赖 `fastrand` 与 `itoa`，也不再导出 `CookieI`、`CookieDomain`、`DeviceId`、`CaptchaToken`。这是破坏性变更。
- `hio_api_cookie` / `hio_api_core`：Cookie 的 400 天寿命、名称与值合法性检查及错误文案统一由 `hio_http_base::cookie` 提供，`hio_api_cookie` 只保留设备 ID 编码、续期与写 Cookie 逻辑；`with_renew_sec` 文档按整天的编码粒度向上取整。
- `hio_api_core` / `hio_api_gen`：请求属性名改为内联存储，批次去重不再分配 `HashSet`；删除核心路径的重复防御与生成器的 O(n²) 死检查；生成器的路由归组改为一次遍历建索引，输出顺序不变；clap 已保证的必填参数直接 `expect`，缺失视为编程错误，不再伪造成功分支。

## 0.1.0

- 从 hio 仓库拆出：`hio_api_core`、`hio_api_cookie`、`hio_api_captcha`、`hio_api_gen` 与浏览器运行时 `js/` 组成独立工作区 `hio_api`。
