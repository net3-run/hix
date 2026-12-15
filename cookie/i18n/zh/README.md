[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

适用于 [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) 的设备 Cookie 中间件。业务函数通过 `Ext<DeviceId>` 获取设备标识，通过 `Uid(uid): Uid` 获取当前用户 ID。

即使未登录，设备也能获得一个稳定的随机身份标识。中间件在路由之前解析该标识，当签发日期超过续期间隔时重新签发，并将结果写入请求属性以供提取器读取。

## 核心功能

- 使用单个 `i` cookie，其值为 16 字节标识符后接 3 字节签发日期经 base64url 无填充编码的结果，中间无分隔符。值始终为 26 个字符；续期时标识符前缀保持不变，使边缘代理可将设备固定到同一后端。
- 缺失或无效的标识符将被随机字节替代。缺失或损坏的签发日期会保留标识符并仅触发重新签发；尾部损坏不会导致身份丢失。
- Cookie 有效期为 400 天，带有 `HttpOnly`、`Secure`、`Path=/` 和 `Partitioned` 属性。在续期间隔内直接复用，不写入响应头。
- 域策略支持自动 eTLD+1、经校验的固定域以及仅主机名。
- `DeviceId` 实现了 `hio_api_core::Extract`，通过 `Ctx::attr` 读取标识符和标志位；当中间件未挂载时，将生成新的身份标识，且不信任客户端提供的 cookie。

## 用法

以下示例对应 `examples/cookie.rs`。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 演示调度器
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

生成的调度器通过 `Ext<DeviceId>` 将值传递给业务函数；`Ext` 解引用到提取器：

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## 获取当前用户

在路由上挂载 `CookieI::uid(lookup_uid)`，就能同时使用设备标识和当前用户。已有的 `CookieI::new()` 直接替换即可。域名策略等配置仍可接在后面。

`examples/uid.rs` 用一条模拟记录演示查询。接入业务时，用设备标识和访问域名查询有效会话。

```rust
use hix::Result;
use hix_cookie::{DeviceId, Uid};

async fn lookup_uid(device: DeviceId, host: &str) -> Result<u64> {
  Ok(if host == "example.com" && device.bin() == &[7; 16] {
    42
  } else {
    0
  })
}

pub async fn me(Uid(uid): Uid) -> Result<u64> {
  Ok(uid)
}

pub async fn preview(Uid(uid_or_0): Uid) -> Result<u64> {
  Ok(uid_or_0)
}
```

`lookup_uid` 返回 `Ok(0)` 表示访客，非零值表示已登录。生成器按 `Uid` 参数的绑定名决定是否允许访客。

- `Uid(uid): Uid` 要求登录。访客调用 `me` 时，框架跳过函数体，返回该调用的 `State::NeedSignin`。正常的批量 RPC 请求仍返回 HTTP 200，同批其他调用照常执行。
- `Uid(uid_or_0): Uid` 允许访客。访客调用 `preview` 时，函数体收到 `0`。登录后两个函数都收到真实用户 ID。
- 只有名字完全匹配 `uid_or_0` 才允许访客。改名后请重新运行 `higen`，否则调度器仍会使用原来的登录要求。

参数解构后，`uid` 已经是 `u64`。其他代码中如果持有 `uid: Uid`，可以直接调用 `uid.to_le_bytes()`，也可以把 `&uid` 传给接收 `&u64` 的函数。需要按值返回 `u64` 时写 `Ok(uid.into())` 或 `Ok(*uid)`。

使用生成的调度器时，在服务启动处挂载中间件。

```rust
use hio_srv::Router;
use hix_cookie::CookieI;

let app = r#gen::mount(Router::new()).layer(CookieI::uid(lookup_uid));
```

- `device.bin()` 返回原始设备标识。首次访问时，`device.is_new()` 为真。
- `host` 保留完整子域名，转为小写，去掉端口和末尾的点。例如 `Shop.Example.com:8443` 传入 `shop.example.com`。Cookie 的 `Domain` 配置不影响这个值。
- 普通请求读取 `Host`，绝对 URL 优先使用目标地址中的主机。使用反向代理时请保留原始主机名，框架忽略 `X-Forwarded-Host`。IPv6 地址会转为标准缩写，去掉方括号。
- 只有提取 `Uid` 时才查询。同一批中的并发调用共享结果，下一批重新查询。客户端无需传入用户 ID。
- 查询函数返回的错误和载荷会原样传递，即使参数名为 `uid_or_0`。只有 `Ok(0)` 表示访客。
- 未注册查询函数时，提取 `Uid` 返回 `State::Internal`。主机名缺失、格式无效或显式端口不在 1 至 65535 范围内时返回 `State::ArgsInvalid`。

嵌套路由时，最内层的 `CookieI` 决定设备标识和查询函数。内层使用 `CookieI::new()` 会清除外层的用户查询配置。

设备 Cookie 和访问域名都来自客户端。应用应校验允许访问的域名和独立的登录凭据。需要读取请求头时，使用 `CookieI::uid_head(lookup_uid)`，查询函数的第三个参数为 `&hio_srv::RequestHead`。

## 接口

- `CookieI`：`new`、`uid`、`uid_head`、`with_name`、`with_domain`、`with_fixed_domain`、`with_renew_sec` 和 `with_tld_level`；实现 `hio_srv::Layer`。
- `CookieDomain`：`AUTO_TLD`、`HOST_ONLY` 和 `fixed`；当名称无效时返回 `CookieErr::BadDomain`。
- `CookieErr`：当名称或域名无效，或自动 eTLD+1 的标签数少于 2 个时抛出。
- `DeviceId`：`bin`、`as_b64`、`is_new` 和 `is_renew`；实现 `Extract`。
- `DEVICE_ID_LEN`：原始标识符的字节长度。
