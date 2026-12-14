[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![簡体字中国語](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) の CAPTCHA 再試行資格情報抽出器。

CAPTCHA ステータスが返された後、ブラウザは検証資格情報を `c` ヘッダーに含めて再試行します。抽出器はこのヘッダーを `CaptchaToken` にデコードするため、RPC カーネルはこの業務フィールドを認識する必要はありません。

## 主な特徴

- `c` ヘッダーをパディングなし base64url でデコードし、パディング、異種文字、非ゼロ末尾ビットを拒否します。
- このヘッダーが欠如している場合は空のトークンを抽出します。ヘッダーが存在するが空または不正な場合は `State::ArgsInvalid` を返し、2つのケースを区別できます。
- `require` は資格情報がない場合に `State::Captcha` を返します。このステータスエラーは `?` を用いて任意の業務結果型に変換できます。
- `CAPTCHA_HEADER` がヘッダー名を定義しており、CORS の `allow_header` やテストでの利用を容易にします。

## 使用

以下の例は `examples/captcha.rs` に対応します。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ディスパッチャーのデモ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// 業務関数：`?` で資格情報を透過的にパス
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

生成されたディスパッチャーは `Ext<CaptchaToken>` として資格情報を業務関数に渡します：

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` をマウントする際は `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` を指定して再試行リクエストのヘッダーを許可します。

## インターフェース

- `CaptchaToken`：`from_head`、`none`、`as_ref`、`is_some`、`require` を提供。`Extract` を実装。
- `CAPTCHA_HEADER`：リクエストヘッダー名。
