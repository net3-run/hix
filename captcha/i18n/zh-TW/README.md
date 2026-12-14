[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![英文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![簡體中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) 的驗證碼重試憑證提取器。

呼叫並取得驗證碼狀態後，瀏覽器會將驗證憑證放入 `c` 標頭進行重試。提取器會將該標頭解碼為 `CaptchaToken`，RPC 核心無需理解這個業務欄位。

## 核心特點

- 將 `c` 標頭以無填充 base64url 解碼，拒絕填充、異字符與非零尾位。
- 缺少該標頭時提取為空標記；標頭存在但為空或非法時回傳 `State::ArgsInvalid`，兩種情況可區分。
- `require` 在沒有憑證時回傳 `State::Captcha`，該狀態錯誤可用 `?` 轉換成任意業務結果。
- `CAPTCHA_HEADER` 提供標頭名稱，方便 CORS 的 `allow_header` 與測試使用。

## 使用

以下範例對應 `examples/captcha.rs`。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 示範分發器
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// 業務函式：用 `?` 透傳憑證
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

產生的分發器以 `Ext<CaptchaToken>` 將憑證交給業務函式：

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

掛載 `hio_srv_mw::Cors` 時，使用 `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` 放行重試請求標頭。

## 介面

- `CaptchaToken`：`from_head`、`none`、`as_ref`、`is_some` 與 `require`；實作 `Extract`。
- `CAPTCHA_HEADER`：請求標頭名稱。
