[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![英語](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![簡体字中国語](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core) のデバイス Cookie ミドルウェアおよび `DeviceId` エクストラクター。

ログインせずにいても、デバイスは安定したランダムなIDを取得できます。ミドルウェアはルーティング前にIDを解決し、発行日が更新間隔を超えた場合は再発行し、その結果をリクエスト属性に書き込み、エクストラクターが読み取れるようにします。

## 主要機能

- 単一の `i` クッキーを使用します。値は16バイトの識別子に3バイトの発行日を続けて得た、パディングなしの base64url エンコード（区切り文字なし）であり、常に26文字です。更新時に識別子プレフィックスは変更されないため、エッジプロキシがデバイスを同一のバックエンドに固定できます。
- 識別子が欠落または無効な場合は、ランダムなバイトに置き換えられます。発行日が欠落または破損した場合は識別子が保持され、再発行のみが発生します。末尾の破損ではIDが失われることはありません。
- クッキーの有効期間は400日で、`HttpOnly`、`Secure`、`Path=/`、`Partitioned` が設定されています。更新間隔内では、レスポンスヘッダーの書き込みなしで再利用されます。
- ドメインポリシーは、eTLD+1 の自動判定、検証済み固定ドメイン、ホストオンリーの3つのモードをサポートします。
- `DeviceId` は `hio_api_core::Extract` を実装し、`Ctx::attr` 経由で識別子とフラグを読み取ります。ミドルウェアがマウントされていない場合、新しいIDが生成され、クライアントから提供されたクッキーは信頼されません。

## 使用方法

以下の例は `examples/cookie.rs` に対応しています。

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// デモ用ディスパッチャー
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

生成されたディスパッチャーは、`Ext<DeviceId>` を介して値をビジネス関数に渡します。`Ext` はエクストラクターに参照解除されます:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`、`with_name`、`with_domain`、`with_fixed_domain`、`with_renew_sec`、`with_tld_level` を提供。`hio_srv::Layer` を実装します。
- `CookieDomain`: `AUTO_TLD`、`HOST_ONLY`、`fixed` を定義。名が無効な場合は `CookieErr::BadDomain` を返します。
- `CookieErr`: 名前またはドメインが無効な場合、あるいは自動 eTLD+1 のラベル数が 2 未満の場合に発生します。
- `DeviceId`: `bin`、`as_b64`、`is_new`、`is_renew` を提供。`Extract` を実装します。
- `DEVICE_ID_LEN`: 生識別子のバイト長。
