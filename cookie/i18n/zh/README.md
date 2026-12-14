[![crates.io](https://img.shields.io/crates/v/hix_cookie.svg)](https://crates.io/crates/hix_cookie) [![docs.rs](https://img.shields.io/docsrs/hix_cookie)](https://docs.rs/hix_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hix/blob/main/cookie/README.md) [![简体中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hix/blob/main/cookie/i18n/zh/README.md)

# hix_cookie

[hix](https://atomgit.com/net3/hix/tree/main/core) 的设备 Cookie 中间件与 `DeviceId` 提取器。

设备在没有登录的情况下也能获得一个稳定的随机身份。中间件在路由之前解析身份，签发日超过续期间隔时重发，并把结果写入请求属性，供提取器读取。

## 核心特点

- 只使用一个 `i` Cookie，值为十六字节标识的无填充 base64url 编码，后接三字节签发日，无分隔符。值固定为二十六个字符，标识前缀在续期时保持不变，边缘代理据此把一个设备固定到同一后端。
- 标识缺失或非法时用随机字节替换。签发日缺失或损坏时保留标识，只触发重发，尾部损坏不会丢失身份。
- Cookie 有效期为四百天，带 `HttpOnly`、`Secure`、`Path=/` 与 `Partitioned`。在续期间隔内复用不写响应头。
- 域名策略支持自动主域、校验后的固定域名与仅主机。
- `DeviceId` 实现 `hix::Extract`，通过 `Ctx::attr` 读取标识与标志；未挂载中间件时生成新身份，不信任客户端 Cookie。

## 使用

以下示例对应 `examples/cookie.rs`。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_srv::{Router, Server};
use hix::{Ctx, FrameTx, RpcHandler, RpcService};
use hix_cookie::{CookieDomain, CookieI, DeviceId};

// 演示分发器
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

生成的分发器以 `Ext<DeviceId>` 把值交给业务函数，`Ext` 会解引用到提取器：

```rust
use hix::{Ext, Result};

pub async fn who(device: Ext<hix_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## 接口

- `CookieI`：`new`、`with_name`、`with_domain`、`with_fixed_domain`、`with_renew_sec` 与 `with_tld_level`；实现 `hio_srv::Layer`。
- `CookieDomain`：`AUTO_TLD`、`HOST_ONLY` 与 `fixed`；名称非法时返回 `CookieErr::BadDomain`。
- `CookieErr`：名称或域名非法，或自动主域标签数小于 2。
- `DeviceId`：`bin`、`as_b64`、`is_new` 与 `is_renew`；实现 `Extract`。
- `DEVICE_ID_LEN`：原始标识的字节长度。
