[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![日本語](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) のデバイス Cookie ミドルウェアと `DeviceId` 抽出器。

デバイスはログインしていなくても、安定したランダムな識別子を取得できます。ミドルウェアはルーティング前に識別子を解析し、発行日が更新間隔を超えた場合に再発行し、結果をリクエスト属性に書き込んで抽出器が読み取れるようにします。

## 主な特徴

- `i` Cookie は1つのみ使用します。値は 16 バイトの識別子をパディングなしの base64url でエンコードしたものに、3 バイトの発行日を区切り文字なしで付けたもので、固定 26 文字です。更新時に識別子の接頭辞は不変であり、エッジプロキシはこの接頭辞に基づいて同一デバイスを同一バックエンドに固定します。
- 識別子が欠落・不正な場合はランダムなバイトで置き換えます。発行日が欠落・破損した場合は識別子を保持し、再発行のみをトリガーします。末尾の破損で識別子が失われることはありません。
- Cookie の有効期間は 400 日で、`HttpOnly`、`Secure`、`Path=/`、`Partitioned` を付与します。更新間隔内では再利用してもレスポンスヘッダーを書き込みません。
- ドメインポリシーは、自動メインドメイン、検証済みの固定ドメイン、ホストのみの 3 種類をサポートします。
- `DeviceId` は `hio_api_core::Extract` を実装し、`Ctx::attr` を介して識別子とフラグを読み取ります。ミドルウェアがマウントされていない場合はクライアント Cookie を信頼せず、新しい識別子を生成します。

## 使用方法

以下の例は `examples/cookie.rs` に対応します。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// ディスパッチャのデモ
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

生成されたディスパッチャは `Ext<DeviceId>` を通じて値を業務関数に渡し、`Ext` は抽出器へデリファレンスします：

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## インターフェース

- `CookieI`：`new`、`with_name`、`with_domain`、`with_fixed_domain`、`with_renew_sec`、`with_tld_level`。`hio_srv::Layer` を実装します。
- `CookieDomain`：`AUTO_TLD`、`HOST_ONLY`、`fixed`。ドメイン名が不正な場合は `CookieErr::BadDomain` を返します。
- `CookieErr`：Cookie 名またはドメイン名が不正な場合、または自動メインドメインのラベル数が 2 未満の場合。
- `DeviceId`：`bin`、`as_b64`、`is_new`、`is_renew`。`Extract` を実装します。
- `DEVICE_ID_LEN`：生識別子のバイト長。
