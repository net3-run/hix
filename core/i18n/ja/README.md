# hio_api_core

hio シングルコアランタイムと [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) のストリーミングバッチ処理 RPC カーネルを基に、[hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) 上で構築されています。

1回のPUTリクエストで、icode形式でエンコードされた一連の呼び出しを送信します。サーバー側は接続を受信したコア上ですべてのサブ呼び出しを並行して実行し、完了した順に結果を明示的にフレーム分割されたレスポンスストリームに書き込みます。単一の呼び出しでも継続的にデータをプッシュできます。バッチ内にレスポンスヘッダーを書き込む呼び出しが含まれる場合、レスポンスヘッダーは最後のヘッダー書き込み呼び出しが終了するまで待機し、まとめて送信されます。

## 主な特徴

- リクエストボディは `CallLi` 形式で、並列リストに呼び出し番号、関数番号、および icode 形式でエンコードされた入力パラメータがそれぞれ記述されます。デコード時には、長さの一致、呼び出し番号が 0 ではないことと重複がないこと、バッチ数とバイト上限が検証されます。上限を超えるリクエストボディは、列形式でデコードしてメモリを割り当てる前に拒否されます。
- レスポンスストリームはHTTPチャンク本体内で、明示的にフレーム分割された `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` を使用します。呼び出し番号は1から始まり、0はバッチレベルのプロトコルエラー用に予約されています。解析は転送層のパケット境界に依存しません。可変長整数はコンパクトなLEB128を採用し、整数の幅を超える場合や冗長なバイトを使用する非最小エンコードは、プロトコルエラーとして拒否されます。
- フレーム解析は直接レスポンスバッファを借用し、ペイロードをコピーしないため、呼び出し側は到着順にフレームを逐次読み取ることができます。デコードに失敗しても、呼び出し側のカーソルは移動しません。
- ステータスコードには、成功、ストリーミングエントリ、ストリーム終了、ビジネスエラー、認証コード、未ログイン、権限なし、レート制限、関数未存在、入力パラメータエラー、バッチ上限超過、内部エラー、ミドルウェアエラーが含まれます。
- エラーモデルは、フレームワークのステータスと強型付けされたビジネスエラーを区別します。ビジネスエラーは `?` によって自動的に変換でき、ステータスコードはそのまま返すか、エンコードされたペイロードを伴って返すことができます。抽出器が返すステータスも、任意のビジネスエラー型に変換可能です。
- 同一バッチ内の並行サブ呼び出しは、リクエストコンテキストを共有します。カスタム抽出器は型ごとにキャッシュされ、複数のサブ呼び出しが同時に同じ型を抽出する場合、`from_ctx` は一度だけ実行され、残りは待機して結果を再利用します。失敗時も同様に再利用され、抽出タスクがキャンセルされた場合、待機中の呼び出しはそのまま停止するのではなくエラーを受け取ります。
- `Ctx::attr` は、ミドルウェアがマウントしたリクエスト属性を公開します。外部の `Extract` 実装はこれに基づいて属性を読み取ることができ、カーネルはビジネスフィールドを一切認識する必要がありません。デバイスクッキー、認証コード、信頼できるクライアントIPは、それぞれ [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie)、[hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha)、[hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) に実装されています。
- ヘッダー書き込みのバリアは、コンパイル時のシグネチャによってマークされます。バッチにヘッダー書き込み呼び出しが含まれない場合、レスポンスヘッダーは直ちに送信されます。含まれる場合、まずすべてのサブ呼び出しを並行して実行し、通常の呼び出しの結果フレームは一時的に保存されます。最後のヘッダー書き込み呼び出しが終了した時点で、レスポンスヘッダーが統合されて一括で送信されます。バリアは呼び出し送信側の `Drop` によって処理され、ヘッダー書き込み呼び出しが panic したりキャンセルされたりした場合でも、レスポンスヘッダーは確実に送信されます。
- 呼び出しは終了フレームの後にクローズされ、その後の重複送信は無視されます。
- サーバー側のストリーミングインターフェースは `StreamTx` を通じてエントリを継続的に送信します。クライアントが切断されて基盤のチャネルがクローズされた場合、送信は直ちにエラーを返し、ビジネスタスクは終了できます。
- すべてのステータスには `Rc`、`Cell`、`RefCell` が使用され、コア間のロック、アトミック操作、または箱詰めされた future は導入されていません。

## 使用方法

以下の例は `examples/rpc.rs` に対応します。

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// ディストリビュータのデモ
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// バッチごとにログインユーザーを一度だけ抽出
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// ビジネスエラーのデモ
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// ビジネス関数: `?` で抽出器のステータスを `Result<_, BizErr>` に透過的に伝播
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8パラメータをエコーバック
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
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

`Extract::from_ctx` はcrateの`Result`を返し、`Ctx::extract`は`StatusErr`を返します。この2つの変換により、ビジネス関数が`Result<T>`または`Result<T, BizErr>`のいずれを返しても、`?`を使って透過的に伝播できます。

## インターフェース

- `RpcHandler`: `writes_head` と `call`。生成されたコードによって各関数グループの配信が実装されます。
- `RpcService`: `new`、`with_cfg`、`with_batch_limit`。`Handler`を実装し、`Router::put`に直接マウントでき、さらにミドルウェア層を重ねることができます。
- `Ctx`: `peer`、`ip`、`attr`、`attr_li`、`method`、`method_str`、`version`、`path`、`target`、`query`、`head`、`header`、`body`、`extract`。
- `Extract` と `Ext`: カスタム抽出器の契約と、ビジネス関数用のラップ型。
- `SetHeader`: レスポンスヘッダーの追加とステータスコードの上書き。`SetCookie`: クッキーの追加。
- `FrameTx`: `send_state`、`send_status`、`ok`、`reply`、`reply_stream`、`stream_tx`。
- `StreamTx`: `send`。`StreamItem`フレームを送信します。
- `State`、`ApiErr`、`StatusErr`、`Result`: ステータスコード、エラーペイロード、抽出器ステータス、および結果のエイリアス。
- `Frame`、`FrameRef`、`FrameReader`、`FrameErr` と `decode_frame_li`: レスポンスフレームのエンコード/デコード。`FrameRef`はソースバッファをゼロコピーで借用します。
- `CallLi` と `RpcCfg`: リクエストバッチ、および件数、長さ、元のリクエストボディの上限。
