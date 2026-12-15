[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Simplified Chinese](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) 的驗證碼重試憑證提取器。

當呼叫回傳驗證碼狀態後，瀏覽器會於 `c` 標頭中攜帶驗證憑證進行重試。該提取器將此標頭解碼為 `CaptchaToken`，因此 RPC 核心無需感知此業務欄位。

## 核心功能

- 將 `c` 標頭作為無填充 base64url 進行解碼，拒絕填充字元、非法字元及非零尾部位元。
- 當標頭不存在時，提取結果為空值標記；當標頭存在但為空或格式錯誤時，則回傳 `State::ArgsInvalid`——兩種情形可明確區分。
- 當無憑證存在時，`require` 回傳 `State::Captcha`；此狀態錯誤可透過 `?` 轉為任何業務結果。
- `CAPTCHA_HEADER` 提供標頭名稱，供 CORS `allow_header` 及測試中使用。

## 使用方式

以下範例對應 `examples/captcha.rs`。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 演示調度器
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// 業務函數：透過 `?` 傳遞憑證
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

所產生的調度器會透過 `Ext<CaptchaToken>` 將憑證傳遞給業務函數：

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

掛載 `hio_srv_mw::Cors` 時，請使用 `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` 以允許重試請求標頭。

## API

- `CaptchaToken`：`from_head`、`none`、`as_ref`、`is_some` 及 `require`；實作 `Extract`。
- `CAPTCHA_HEADER`：請求標頭名稱。
