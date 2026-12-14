[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![简体中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) 的裝置 Cookie 中間件與 `DeviceId` 提取器。

即使裝置尚未登入，也能取得一個穩定的隨機身分。中間件會在路由前解析身分，若簽發日期超過續期間隔則重新簽發，並將結果寫入請求屬性，供提取器讀取。

## 核心特點

- 只使用一個 `i` Cookie，其值為十六位元組識別碼的無填充 base64url 編碼，後接三字節的簽發日期，中間無分隔符。值固定為二十個字符，識別碼前綴在續期時保持不變，邊緣代理可據此將同一裝置固定到相同的後端。
- 若識別碼遺失或無效，則以隨機位元組取代。若簽發日期遺失或損毀，則保留識別碼，僅觸發重新簽發；尾部損毀不會導致身分遺失。
- Cookie 有效期為四百天，並設有 `HttpOnly`、`Secure`、`Path=/` 與 `Partitioned`。在續期間隔內重複使用時，不會寫入回應標頭。
- 網域策略支援自動主網域、經驗證的固定網域以及僅主機模式。
- `DeviceId` 實作 `hio_api_core::Extract`，透過 `Ctx::attr` 讀取識別碼與標誌；若未掛載中間件，則會產生新身分，且不會信任客戶端的 Cookie。

## 使用

以下範例對應 `examples/cookie.rs`。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 範例分發器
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

生成的分發器會以 `Ext<DeviceId>` 將值傳遞給業務函式，`Ext` 會自動解引用至提取器：

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## 介面

- `CookieI`：`new`、`with_name`、`with_domain`、`with_fixed_domain`、`with_renew_sec` 與 `with_tld_level`；實作 `hio_srv::Layer`。
- `CookieDomain`：`AUTO_TLD`、`HOST_ONLY` 與 `fixed`；若名稱無效，則回傳 `CookieErr::BadDomain`。
- `CookieErr`：名稱或網域無效，或自動主網域的標籤數量少於 2。
- `DeviceId`：`bin`、`as_b64`、`is_new` 與 `is_renew`；實作 `Extract`。
- `DEVICE_ID_LEN`：原始識別碼的位元組長度。
