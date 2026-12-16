[![crates.io](https://img.shields.io/crates/v/hix_cookie.svg)](https://crates.io/crates/hix_cookie) [![docs.rs](https://img.shields.io/docsrs/hix_cookie)](https://docs.rs/crate/hix_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hix/blob/main/cookie/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hix/blob/main/cookie/i18n/zh/README.md)

# hix_cookie

适用于 [hix](https://atomgit.com/net3/hix/tree/main/core) 的设备 Cookie 中间件。业务函数通过 `Ext<DeviceId>` 获取设备标识，通过 `Uid(uid): Uid` 获取当前用户 ID。

即使未登录，设备也能获得一个稳定的随机身份标识。中间件在路由之前解析该标识，当签发日期超过续期间隔时重新签发，并将结果写入请求属性以供提取器读取。

## 核心功能

- `i` 的值固定为 26 个字符。前 22 位是设备标识，后 4 位是签发日，分别用无填充的 base64url 编码。边缘代理可用前 22 位固定路由。
- 缺失、长度错误或任一字段解码失败时，生成新的设备标识。同名 Cookie 取首个格式有效的值。
- 有效期为 400 天。默认每隔 12 天续期。到期或签发日领先当前日期超过一个续期间隔时，保留标识并更新签发日。其余请求不写 `Set-Cookie`。
- `DeviceId` 实现了 `hix::Extract`，通过 `Ctx::attr` 读取标识符和标志位；当中间件未挂载时，将生成新的身份标识，且不信任客户端提供的 cookie。

## 用法

以下示例对应 `examples/cookie.rs`。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hix_cookie::{CookieI, DeviceId};
use hix::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 演示调度器
struct Api;

impl RpcHandler for Api {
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
      .layer(CookieI::new());
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

生成的调度器通过 `Ext<DeviceId>` 将值传递给业务函数；`Ext` 解引用到提取器：

```rust
use hix::{Ext, Result};

pub async fn who(device: Ext<hix_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## 设备 Cookie 的作用域

`CookieDomain::AUTO_TLD` 默认通过 [xtld](https://crates.io/crates/xtld) 获取可注册域名。例如 `api.example.com.cn:8443` 下发 `Domain=example.com.cn`。IP、单段主机名、`localhost` 及其子域名、公共后缀和无效主机名均省略 `Domain`。

自动模式优先读取单个 `X-Forwarded-Host`。缺失时使用请求目标中的主机或 `Host`。转发头重复、包含逗号或格式无效时，仅限当前主机。跨站请求的 `Origin` 可能属于另一个站点，不参与计算。

- 仅限当前主机时，用 `with_domain(CookieDomain::HOST_ONLY)`。
- 固定共享范围时，用 `with_domain(CookieDomain::fixed("example.com")?)`。

## 独立的 API 子域名

页面 `https://a.com` 请求 `https://api.a.com` 时，两者[同站跨源](https://web.dev/articles/same-site-same-origin)。即使 `api.a.com` 通过 CNAME 指向 CDN，浏览器仍使用请求地址中的主机名。默认配置下，`api.a.com` 和 `xxx.a.com` 都会给 `a.com` 签发设备 Cookie。浏览器向父域及其子域发送同一个 `i`。

```http
Set-Cookie: i=<设备标识和签发日>;Max-Age=34560000;Domain=a.com;Secure;Path=/;HttpOnly;SameSite=Lax
```

应用按允许的页面来源配置跨源请求。

```rust
use hio_srv_mw::{Cors, CorsOrigin};
use hix_cookie::CookieI;

let app = app
  .layer(CookieI::new())
  .layer(
    Cors::new()
      .with_origin(CorsOrigin::Fixed(vec!["https://a.com".to_owned()]))
      .with_credential(true),
  );
```

前端首次请求和后续请求都要[启用凭据](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CORS)。例如发送已编码的 RPC 请求体时使用

```js
await fetch("https://api.a.com/rpc", {
  method: "PUT",
  credentials: "include",
  body
})
```

CDN 为 `api.a.com` 配置证书，回源保留 `Host: api.a.com`。透传 `Origin`、预检请求头、`Cookie` 和响应中的 `Set-Cookie`，允许 `OPTIONS` 和 `PUT`。登录和个性化接口禁用共享缓存。

在只接受可信 CDN 回源且已校验主机名的 Nginx 虚拟主机中，覆盖外部传入的转发头。以下配置假定本机服务监听 8080 端口。

```nginx
location /rpc {
  proxy_set_header Host $host;
  proxy_set_header X-Forwarded-Host $host;
  proxy_cache off;
  proxy_pass http://127.0.0.1:8080;
}
```

如果 CDN 改写了回源主机名，须从可信的域名映射还原 `api.a.com` 再设置这两个头。多租户服务应按已绑定的 API 域名校验允许的页面来源。

所有子域的服务都能收到设备标识。登录成功后，应用应另发仅限 API 主机的会话 Cookie，用服务端生成的随机会话标识验证身份。

```http
Set-Cookie: __Host-session=<session-id>; Path=/; Secure; HttpOnly; SameSite=Lax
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
- 用户查询只使用请求目标或 `Host`，忽略 `X-Forwarded-Host`。IPv6 地址会转为标准缩写，去掉方括号。
- 只有提取 `Uid` 时才查询。同一批中的并发调用共享结果，下一批重新查询。客户端无需传入用户 ID。
- 查询函数返回的错误和载荷会原样传递，即使参数名为 `uid_or_0`。只有 `Ok(0)` 表示访客。
- 未注册查询函数时，提取 `Uid` 返回 `State::Internal`。主机名缺失、格式无效或显式端口不在 1 至 65535 范围内时返回 `State::ArgsInvalid`。

嵌套路由时，最内层的 `CookieI` 决定设备标识和查询函数。内层使用 `CookieI::new()` 会清除外层的用户查询配置。

设备 Cookie 和访问域名都来自客户端。应用应校验允许访问的域名和独立的登录凭据。需要读取请求头时，使用 `CookieI::uid_head(lookup_uid)`，查询函数的第三个参数为 `&hio_srv::RequestHead`。

## 接口

- `CookieI`：`new`、`uid`、`uid_head`、`with_name`、`with_domain` 和 `with_renew_sec`；实现 `hio_srv::Layer`。
- `CookieDomain`：`AUTO_TLD`、`HOST_ONLY` 和 `fixed`；固定域名无效或为公共后缀时返回 `CookieErr::BadDomain`。
- `CookieErr::BadName` 表示 Cookie 名称无效。
- `DeviceId`：`bin`、`as_b64`、`is_new` 和 `is_renew`；实现 `Extract`。
- `DEVICE_ID_LEN`：原始标识符的字节长度。
