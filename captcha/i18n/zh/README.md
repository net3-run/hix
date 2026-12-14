[![crates.io](https://img.shields.io/crates/v/hix_captcha.svg)](https://crates.io/crates/hix_captcha) [![docs.rs](https://img.shields.io/docsrs/hix_captcha)](https://docs.rs/hix_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hix/blob/main/captcha/README.md) [![简体中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hix/blob/main/captcha/i18n/zh/README.md)

# hix_captcha

[hix](https://atomgit.com/net3/hix/tree/main/core) 的点选验证码中间件与重试凭证提取器。

默认开启 `verify` 特性，只需注入自定义 [captcha_verify](https://crates.io/crates/captcha_verify) 存储后端即可一行挂载内置 `POST /captcha` 取图接口（避免占用用户 `PUT` 路由）与自动校验的 `Captcha` 提取器，并保留底层 `CaptchaToken` 供自定义核验使用。

## 核心特点

- 自动取图与核验：挂载 `CaptchaLayer` 后自动响应 `POST /captcha` 下发 `icode` 编码挑战；业务函数声明 `Ext<Captcha>` 即可在缺失、格式不符、过期或点击失败时自动返回携带新 `Challenge` 载荷的 `State::Captcha`。
- 存储显式注入：种子生成、有效期与消费清理通过 `captcha_verify::Store` 注入，由业务自主决定内存、分片或外部存储策略。
- 严格请求头解码：`CaptchaToken` 按无填充 base64url 解析 `c` 请求头，缺少该头提取为空标记；头存在但为空或非法编码时返回 `State::ArgsInvalid`。
- 按需裁剪：关闭默认 `verify` 特性时仅编译 `CaptchaToken` 与 `CAPTCHA_HEADER`，无图像与存储依赖。

## 使用

启用默认 `verify` 特性时，注入实现 `Store` 的引擎挂载 `CaptchaLayer`，并在业务函数参数直接提取 `Ext<hix_captcha::Captcha>`：

```rust
use hix::{Ext, Result};
use hix_captcha::{CAPTCHA_HEADER, Captcha, CaptchaLayer};

// 在路由挂载中间件：同时提供 POST /captcha 并绑定当前服务实例的验证后端
let app = router
  .layer(CaptchaLayer::new(captcha_verify::Captcha::new(store)))
  .layer(hio_srv_mw::Cors::new().with_credential(true).allow_header(CAPTCHA_HEADER));

// 业务函数无需手写校验逻辑，未通过时会直接返回带新挑战载荷的 State::Captcha
pub async fn submit(_cap: Ext<Captcha>) -> Result<()> {
  Ok(())
}
```

仅需读取原始 `c` 请求头重试凭证时，可使用底层 `CaptchaToken`（以下示例对应 `examples/captcha.rs`）：

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_srv::{Router, Server};
use hix::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hix_captcha::CaptchaToken;

// 演示分发器
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// 业务函数：用 `?` 透传凭证
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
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

生成的分发器同样支持将底层凭证交给业务函数：

```rust
use hix::{Ext, Result};

pub async fn verify(token: Ext<hix_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

挂载 `hio_srv_mw::Cors` 时用 `.allow_header(hix_captcha::CAPTCHA_HEADER)` 放行重试请求头。

## 接口

- `CaptchaLayer`：`new` 与 `with_path`，挂载 `POST` 取图端点并按每条请求安全关联当前实例的验证后端。
- `Captcha`：自动核验点选帧的提取器（实现 `Extract`），搭配 `Ext<Captcha>` 注入受保护接口。
- `CaptchaToken`：`from_head`、`none`、`as_ref`、`is_some` 与 `require`（实现 `Extract`），缺失凭证时可通过 `?` 返回 `State::Captcha`。
- `CAPTCHA_PATH` / `CAPTCHA_HEADER`：默认 `POST` 取图路径与重试凭证请求头名。
