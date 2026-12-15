[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![英语](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![简体中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

用于 [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) 的验证码重试凭据提取器。

当调用返回验证码状态后，浏览器会使用 `c` 标头中的验证凭据进行重试。该提取器将此标头解码为 `CaptchaToken`，因此 RPC 内核无需感知此业务字段。

## 核心功能

- 将 `c` 标头作为无填充的 base64url 进行解码，拒绝填充字符、非法字符及非零的末尾比特。
- 若标头缺失，提取结果返回空标记；若标头存在但为空或格式错误，则返回 `State::ArgsInvalid` — 这两种情况可以区分。
- 当不存在凭据时，`require` 返回 `State::Captcha`；此状态错误可通过 `?` 转换为任意业务结果。
- 启用 `verify` 时，`CaptchaLayer` 将验证服务绑定到当前请求。同一批次中的 `Ext<Captcha>` 和 `Ext<CaptchaToken>` 共享凭据的解码结果。
- `CAPTCHA_HEADER` 提供标头名称，可用于 CORS 的 `allow_header` 及测试中。

## 使用示例

以下示例对应 `examples/captcha.rs`。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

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

// 业务函数：通过 `?` 传递凭据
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

生成的分发器通过 `Ext<CaptchaToken>` 将凭据传递给业务函数：

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

挂载 `hio_srv_mw::Cors` 时，使用 `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` 以允许重试请求头。

## API

- `CaptchaToken`：`from_head`、`none`、`as_ref`、`is_some` 和 `require`；实现了 `Extract`。
- `CAPTCHA_HEADER`：请求头名称。
