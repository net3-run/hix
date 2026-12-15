[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![授權](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![英文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![簡體中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

用於 [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) 的裝置 Cookie 中間件與 `DeviceId` 提取器。

即使未登入，裝置也能取得穩定的隨機身分識別碼。中間件會在路由前解析該身分識別碼，當發行日期超過更新間隔時重新發行，並將結果寫入請求屬性供提取器讀取。

## 核心功能

- 只使用單一 `i` Cookie，其值為 16 位元組識別碼的無填充 base64url 編碼後接 3 位元組發行日期，中間無分隔符號。該值固定為 26 個字元；更新時識別碼前綴維持不變，讓邊緣代理可將裝置固定到相同的後端。
- 若識別碼遺失或無效，會以隨機位元組取代。若發行日期遺失或損壞，則保留識別碼並僅觸發重新發行；尾部損壞不會導致身分識別碼遺失。
- 此 Cookie 的有效期限為 400 天，並設定 `HttpOnly`、`Secure`、`Path=/` 與 `Partitioned`。在更新間隔內會重複使用，而不會寫入回應標頭。
- 網域策略支援自動 eTLD+1、已驗證的固定網域以及僅限主機。
- `DeviceId` 實作了 `hio_api_core::Extract`，透過 `Ctx::attr` 讀取識別碼與旗標；當中間件未安裝時，會產生新的身分識別碼，且不會信任客戶端提供的 Cookie。

## 使用方法

以下範例對應 `examples/cookie.rs`。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 示範分發器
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

產生的分發器透過 `Ext<DeviceId>` 將值傳遞給商業函數；`Ext` 會解引用至萃取器：

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`：`new`、`with_name`、`with_domain`、`with_fixed_domain`、`with_renew_sec` 與 `with_tld_level`；實作 `hio_srv::Layer`。
- `CookieDomain`：`AUTO_TLD`、`HOST_ONLY` 與 `fixed`；當名稱無效時傳回 `CookieErr::BadDomain`。
- `CookieErr`：當名稱或網域無效，或自動判定的 eTLD+1 標籤數少於 2 個時觸發。
- `DeviceId`：`bin`、`as_b64`、`is_new` 與 `is_renew`；實作 `Extract`。
- `DEVICE_ID_LEN`：原始識別碼的位元組長度。
