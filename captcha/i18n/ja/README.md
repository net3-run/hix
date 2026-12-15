[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![英語](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![簡体字中国語](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) 向けのCAPTCHA再試行資格情報抽出器です。

呼び出しがCAPTCHAステータスを返した場合、ブラウザは `c` ヘッダーに含まれる認証資格情報を用いて再試行します。本抽出器はそのヘッダーを `CaptchaToken` にデコードするため、RPCカーネルはこの業務フィールドを意識する必要がありません。

## 主な機能

- `c` ヘッダーをパディングなしの base64url としてデコードし、パディング文字、非ASCII文字、末尾の非ゼロビットを拒否します。
- ヘッダーが存在しない場合は「なし」マーカーを返し、ヘッダーが存在するが空または不正な形式の場合は `State::ArgsInvalid` を返します。この2つのケースは区別可能です。
- 資格情報が存在しない場合、`require` は `State::Captcha` を返します。このステータスエラーは `?` を介して任意の業務結果に変換できます。
- `CAPTCHA_HEADER` は、CORSの `allow_header` やテストで使用するためのヘッダー名を提供します。

## 使用方法

以下の例は `examples/captcha.rs` に対応しています。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// デモ用ディスパッチャ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// 業務機能：`?` を介して資格情報を渡す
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

生成されたディスパッチャは、`Ext<CaptchaToken>` を介して資格情報を業務機能に渡します：

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors` をマウントする際は、`.allow_header(hio_api_captcha::CAPTCHA_HEADER)` を使用してリトライリクエストヘッダーを許可してください。

## API

- `CaptchaToken`: `from_head`、`none`、`as_ref`、`is_some`、`require` を実装し、`Extract` トレイトも実装しています。
- `CAPTCHA_HEADER`: リクエストヘッダー名。
