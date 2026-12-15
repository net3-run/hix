# hio_api_core

hioのシングルコアランタイムと、[icode](https://atomgit.com/i18n-site/rs/tree/main/icode)のストリーミングバッチRPCカーネルを基盤とし、[hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv)の上に構築されています。

1つのPUTリクエストにより、icodeでエンコードされた呼び出しのバッチを送信できます。サーバーは接続を受け付けたコア上ですべてのサブ呼び出しを並行して実行し、完了した順に結果を明示的にフレーム化されたレスポンスストリームに書き込みます。個々の呼び出しが継続的にデータをプッシュすることも可能です。バッチ内にレスポンスヘッダーを書き込む呼び出しが含まれる場合、ヘッダーは最後のヘッダー書き込み呼び出しが完了するまで保持され、その後まとめて送信されます。

## 主な機能

- リクエストボディは`CallLi`です。並列リストがそれぞれ呼び出しシーケンス番号、関数ID、icodeでエンコードされた入力引数を指定します。デコード時には、それらの長さが一致すること、呼び出しシーケンス番号が非ゼロかつ一意であること、バッチ数とバイト制限が遵守されていることを検証します。制限を超えるリクエストボディは、カラム形式デコードによるメモリ割り当てが行われる前に拒否されます。
- レスポンスストリームは、HTTPチャンクボディ内で明示的なフレーム化を使用します：`[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`。呼び出しシーケンス番号は1から始まり、0はバッチレベルのプロトコルエラー用に予約されています。パースはトランスポート層のパケット境界に依存しません。可変長整数はコンパクトなLEB128を使用し、整数の幅を超えたり冗長なバイトを使用したりする非最小エンコードは、プロトコルエラーとして拒否されます。
- フレームのパースでは、ペイロードをコピーせずにレスポンスバッファを直接借用するため、呼び出し元はフレームを受信した順に読み取れます。デコードに失敗した場合、呼び出し元のカーソルは進められません。
- ステータスコードには、成功、ストリーミング開始、ストリーム終了、ビジネスエラー、検証コード、未認証、未許可、レート制限、関数が見つからない、無効な入力、バッチ制限超過、内部エラー、ミドルウェアエラーが含まれます。
- エラーモデルでは、フレームワークステータスと厳密に型付けされたビジネスエラーが区別されます。ビジネスエラーは`?`で自動変換できます。ステータスコードは単独で返すことも、エンコードされたペイロードを伴って返すことも可能です。抽出器によって返されたステータスも、任意のビジネスエラー型に変換できます。
- 同一バッチ内の並行サブコールはリクエストコンテキストを共有する。カスタムエクストラクターは型ごとにキャッシュされるため、複数サブコールが同時に同一型を抽出する場合は `from_ctx` が一度のみ実行され、残りは結果の再利用を待機する。失敗も同様に共有され、抽出タスクがキャンセルされた場合、待機者は無限にハングするのではなくエラーを受取る。
- `Ctx::attr` はミドルウェアがマウントするリクエスト属性を公開するため、外部の `Extract` 実装はカーネルがビジネスフィールドを一切認識しなくてもそれらを読み取れる。デバイスクッキー、認証コード、信頼済みクライアント IP は、それぞれ [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie)、[hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha)、[hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) によって提供される。
- ヘッダ書き込みバリアはシグネチャによってコンパイル時にマークされる。バッチにヘッダ書き込みコールが含まれない場合、レスポンスヘッダは即座に送信される。含まれる場合、まず全サブコールが並行実行され、通常のコールの結果フレームは保持される。最後のヘッダ書き込みコールが完了した時点で、ヘッダが統合され一斉に解放される。バリアはコール送信側の `Drop` によって解決されるため、ヘッダ書き込みコールがパニックしたりキャンセルされたりしても、ヘッダは確実に解放される。
- コールは終了フレームの送信後にクローズされ、その後の重複送信は無視される。
- サーバーサイドのストリーミングインターフェースは `StreamTx` を介してエントリを継続送信する。クライアントの切断により下層チャネルが閉じられると、送信は即座にエラーを返し、ビジネスタスクが終了できるようにする。
- 状態はすべて `Rc`、`Cell`、`RefCell` を用い、コア間のロック、アトミック操作、ボックス化された future は導入されない。

## 使用方法

下記の例は `examples/rpc.rs` に対応する。

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// ディスパッチャーのデモ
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
        let _ = tx.ok(&"サインイン済み").await;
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

// バッチごとにログインユーザーを1回抽出します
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

// ビジネスエラーを示します
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// ビジネス関数：`?`で抽出器のステータスをResult<_, BizErr>に伝播させます
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8パラメータをエコーバックします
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

`Extract::from_ctx`はクレートの`Result`を返します。`Ctx::extract`は`StatusErr`を返します。どちらの変換も、ビジネス関数が`?`演算子を使ってエラーを直接伝播させることを可能にします。`Result<T>`または`Result<T, BizErr>`のいずれを返すかに関わらずです。

## インターフェース

- `RpcHandler`: `writes_head`と`call`メソッド。生成コードが各関数グループのディスパッチを実装します。
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`メソッド。`Handler`を実装し、`Router::put`に直接マウントでき、追加のミドルウェア層を上に重ねることができます。
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract`と`Ext`: カスタム抽出器の契約とビジネス関数のラッパー型。
- `SetHeader`: レスポンスヘッダーを追加し、ステータスコードを上書きします。`SetCookie`: クッキーを追加します。
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`メソッドで`StreamItem`フレームを送信します。
- `State`, `ApiErr`, `StatusErr`, `Result`: ステータスコード、エラーキャリア、抽出器ステータス、結果エイリアス。
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, `decode_frame_li`: レスポンスフレームのエンコード/デコード。`FrameRef`はソースバッファをゼロコピーで借用します。
- `CallLi`と`RpcCfg`: 呼び出し回数、長さ、生リクエストボディサイズに制限を設けたリクエストバッチ。
