# hio_api

hioスレッドローカル非同期ランタイムと[icode](https://atomgit.com/i18n-site/rs/tree/main/icode)カラム型バイナリエンコーダを基盤とした、HTTP（HTTP/1.1、HTTP/2、HTTP/3）の統一、動的証明書キャッシュ、およびストリーミングバッチ処理フレームワーク。

全RPCリクエストは統一してPUTを使用し、入力・出力・ビジネスエラーはいずれもicodeでエンコードされる。1つのリクエストで多重化された並行呼び出しとサーバーサイドのストリーミングプッシュに対応し、純粋に規約ベースでゼロマクロのスキャンにより、増分enumとブラウザサイドの呼び出しモジュールが自動生成される。

## 設計目標

- 統一マルチプロトコルサーバー：HTTP/1.1がデフォルトで提供され、TLS、HTTP/2（完全自社開発のQUIC）、HTTP/3はfeatureによりオンデマンドで有効化される。統一されたルーティングとストリーミングレスポンスの抽象化を露出する。
- スレッドローカルロックフリーアーキテクチャ：hioのコア単位独立イベントループモデルを継承し、ホットパスにクロスカーロック、アトミック操作、動的ディスパッチによる Boxing を一切導入しない。ミドルウェアチェーンはコンパイル時にモノモルファイズされる。
- グループ化バッチ処理と多重化ストリーミング：ルートへの独立ミドルウェアのマウントをサポート。同一ルートへの並行呼び出しは単一のPUTにパッキングされ、サーバーがそれらを並行実行し、明示的なフレーム区切りストリーミングにより完了順で書き戻す。また、単一呼び出しに対するサーバーサイドの継続プッシュもサポートする。
- 書き出しヘッドバリア機構：コード生成器がコンパイル時にインターフェースシグネチャをスキャンし、SetCookieまたはSetHeaderを検出するとRpcHandler::writes_headを生成する。サーバーは全write-head呼び出しが完了するまでレスポンスヘッダのフラッシュを保留し、その後ヘッダをマージしてストリーミング出力を再開する。
- シングルクアルックフリー動的証明書キャッシュ：SNIによるオンデマンドロードと並行リクエストの結合（コalesce）、ワイルドカード共有と期限切れコールバックをサポート。同じキャッシュインスタンスがALPNに基づきTCPとQUICのサーバー設定をそれぞれ生成する。
- 純粋な規約ベース・ゼロマクロコード生成：Rustの構文解析を用いて規約ディレクトリとpublic async関数をスキャンし、再利用されないIDを持つ関数enumとディスパッチャーを増分的に維持し、オンデマンドのtree-shakable JSモジュールと[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js)と整合する完全な型宣言を生成する。
- シームレスな自動バッチ処理とCAPTCHAリトライ: ブラウザランタイムはルートごとにマイクロタスクを自動バッチ処理します。サーバーサイドのストリーミングコールは独立して送信され、キャンセルにも対応します。CAPTCHAステータスコードがトリガーされた場合、ポップアップはマージされず、リクエストヘッダー経由で返された認証情報を用いて各コールが個別にリトライされます。
- 中断ゼロの再起動と正常なシャットダウン: ShutdownFlagシグナルを組み込んでドレインを可能にし、Linux上でsystemdと連携したパケットロスゼロのホットリスタートフローを提供します。TCP移行と、DCIDエンコーディングに基づくカーネルレベルのQUICルーティングを対象とします。

## モジュールレイアウト

このワークスペースには、上位レベルのRPCスイートのみが含まれます。

- core (hio_api_core): icodeベースのストリーミングバッチ処理カーネル。明示的なレスポンスフレーミング、Stateステータスコード、Ctxリクエストコンテキストとプロパティアクセス、バッチごとの抽出器キャッシュ、RpcHandler::writes_headライトヘッドバリア、およびStreamTxを定義します。
- cookie (hio_api_cookie): デバイスクッキーミドルウェアとDeviceId抽出器。単一のi Cookieは、固定長の識別子と発行日を持ちます。
- captcha (hio_api_captcha): CAPTCHAリトライ用の認証情報抽出器。cヘッダー内のパディングなしbase64urlをデコードします。
- gen (hio_api_gen / hio-api-gen): Rustの構文をスキャンしてコードを生成するCLIツール。clap_argsを介して引数を解析し、段階的に安定するFunc列挙型、サーバーサイドのディスパッチャ、フロントエンドのコーデックモジュール、および型宣言を生成します。
- js: ブラウザサイドのランタイム_.js。マイクロタスクベースの自動統合バッチキュー、ストリーミングフレームの解析、独立したCAPTCHAリトライ、およびステータスコードフックを提供します。

## バックエンドの人間工学的配慮

### 純粋な規約に基づく、マクロゼロのインターフェース定義

[hpc](https://github.com/i18n-site/hpc)のディレクトリ規約に従い、ルート配下の公開サブモジュールがスキャンされ、ルートグループに対応付けられます。サブモジュール内の公開async関数は、業務関数に手続き型マクロのアノテーションを付ける必要なく、直接インターフェースとして公開されます。

例えば、ディレクトリのマッピングは以下の通りです。

- api/mod.rs内のpub mod pub_apiは、ルーティングモジュールgen::pub_apiとして公開されます。
- api/auth.rs内のpub async fn signinは、そのグループ配下のインターフェースとして公開されます。

パラメータは構文解析時に型ごとに自動的に分類されます。

- &Ctx、SetCookie、SetHeader、StreamTxなどのフレームワークプリミティブおよびハンドルは、フロントエンドのパラメータリストには含まれません。
- 抽出器は Ext を通して一律に宣言されます。例：Ext(user): Ext<AuthUser>；ビジネス型には完全パスを使用します。例：Ext<hio_srv_mw::Ip>、Ext<hio_api_cookie::DeviceId>、サーバーサイドのコンテキストにより自動的に抽出されます。
- 残りの全パラメータは宣言順にフロントエンドの呼び出し引数にマッピングされ、パロイド全体は icode として送信されます。

ビジネス関数の例：

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// 一元呼び出し：カスタムエラー型が不要な場合は第2の汎用パラメータを省略してください。
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// カスタム抽出器と強型ビジネスエラー。
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// Write-head インターフェース：シグニチャーに SetCookie または SetHeader が含まれる場合、生成された writes_head で true としてマークされます
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // CAPTCHA ステータスコードを、任意のチャレンジペイロードとともに返します。
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // ビジネスエラーは ? を介して強型エラーフレームに自動的に変換されます。
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// サーバーサイドのストリーミングプッシュ：StreamTx を経由してエントリを継続的に出力します。
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // クライアントが切断した場合、send がエラーを返します。即座に終了して上流タスクを解放してください。
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### 抽出器とバッチ内キャッシュ

同じバッチ内の並行呼び出しはリクエストコンテキスト Ctx を共有します。カスタム抽出器が Extract を実装すると、そのバッチ内のスレッドローカルコンテキストに TypeId 単位でキャッシュされ、複数の並行サブ呼び出しがログイン状態やデータベースを冗長にクエリすることを防ぎます。

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // 現在のサブコールをフレームワークのステータスコードで直接中断します。
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### ヘッダー書き込みバリアと並行実行

HTTPレスポンスヘッダーは最初のボディチャンクより前に送信される必要があります。そうでなければ、サーバーはSet-Cookieを送信できなくなります。

コードジェネレーターはビジネス関数のシグネチャに基づいて RpcHandler::writes_head(&self, func_id: u32) -> bool を生成します。サーバーはバッチにwrite-head呼び出しが含まれるかどうかによって出力モードを切り替えます。

- write-headインターフェースを含まない通常バッチでは、最外層ミドルウェアがHTTPレスポンスヘッダーの書き込み直後に即座にフラッシュします。サブ呼び出しは並行して実行され、完了順序でフレームを返します。
- バッチにwrite-headインターフェースが含まれる場合、すべてのサブ呼び出しは依然として並行して起動されますが、HTTPレスポンスヘッダーのフラッシュはすべてのwrite-head呼び出しが完了するまで遅延されます。先に完了した通常呼び出しのフレームはメモリバッファに格納されます。最後のwrite-head呼び出しが完了するか早期終了した場合、レスポンスヘッダーを統合して即座に送信し、バッファを排空してから直接ストリーミング出力を再開します。

### ルーティング、ミドルウェア、起動

ルーティングはチェーンベースのジェネリックアセンブリを使用し、通常のHTTPルートとグループ化されたバッチ処理ルートの共存をサポートします。すべてのルートとミドルウェアはコンパイル時に単形化され、動的ディスパッチのオーバーヘッドはありません。レイヤーは登録順に内側から外側へラップされ、後から登録されたレイヤーが外側に位置して最初にリクエストを受信します。

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // 公開グループ：デバイス識別子Cookieミドルウェアをマウント
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // 認証グループ：メインルートにマージする前に、独立したミドルウェアを任意で付与
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // 通常HTTPルート。
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // 共有外側ミドルウェア。
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // クロスオリジンのデバイス Cookie を使用するには、資格情報を明示的に有効にする必要があります
        .with_credential(true)
        // CAPTCHA の再試行ヘッダーは、明示的に許可リストへ登録する必要があります
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

基盤となる hio_srv::Server は、ドライバーを明示的に指定するエントリーポイント Server::on(core, addr) と Server::with_listener(listener) を提供します。h3 フィーチャーを有効にすると、with_alt_svc と serve_h3(app, h3_cfg) により、同じルーティング、ミドルウェア、シャットダウンフラグを共有しながら、HTTP/1.1、HTTP/2、HTTP/3 を同一ポートで同時に提供できます。

### ミドルウェアとリクエストユーティリティ

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) と [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) から抽出し、スレッドローカルなミドルウェアとエクストラクターとしてまとめたものです。デバイス Cookie は `hio_api_cookie`、汎用 HTTP ミドルウェアは `hio_srv_mw`、CAPTCHA 資格情報は `hio_api_captcha` によって提供されます：

- CookieI: 単一の i Cookie を使用し、その値は 16 バイトのデバイス識別子と 4 文字固定の発行日で構成されます。Cookie がない場合や形式が不正な場合は、ランダムなバイト列を生成し、base64url エンコードして返却します。属性は HttpOnly、Secure、Path=/、Partitioned で、有効期限は最長 400 日です。
- 自動更新: 発行日がデフォルトの約 12 日の更新間隔を超えている場合、または未来の日付になっている場合は、発行日を更新して同じ i を再発行します。更新間隔内のリクエストでは、応答ヘッダーは書き込まれません。エッジプロキシは、先頭 22 文字を安定したルーティングキーとして使用します。
- ドメインポリシー: デフォルトは CookieDomain::AUTO_TLD で、リクエストの Host から末尾のパブリックサフィックスラベルを抽出します（with_tld_level で調整可能）。指定した固定ドメインを使用する CookieDomain::fixed と、現在の Host にスコープを限定する CookieDomain::HOST_ONLY もサポートされています。
- RealIp: デフォルトではプロキシヘッダーを信頼しません。.trusted() を呼び出すと、クライアントの実際のアドレスを CF-Connecting-IP、X-Real-IP、X-Forwarded-For の優先順で解決し、いずれのヘッダーにも一致しない場合、または信頼が有効になっていない場合は、ピア接続アドレスにフォールバックします。
- CaptchaToken: 再試行ヘッダー c から base64url 形式の CAPTCHA 資格情報を読み取り、API 検証のためにコンテキストへ注入します。
- Cors: CorsOrigin::Any、CorsOrigin::Echo、CorsOrigin::Fixedをサポートします。OPTIONSプリフライトリクエストを自動的にインターセプトし、204を返します。デフォルトではcontent-typeのみが許可され、captchaヘッダーはallow_header(hio_api_captcha::CAPTCHA_HEADER)を介して追加されます。
- BodyLimit: ミドルウェア段階でリクエストボディのバイト長制限を検証し、上限を超えた場合は413 Payload Too Largeを返します。
- TraceLog: 対応するInfoログターゲットが有効な場合、各リクエストのメソッド、パス、ステータスコード、ピアアドレス、およびマイクロ秒単位の処理時間を記録します。

## ワイヤープロトコルとステータスコード

### リクエストとレスポンスのフレーミング

リクエストメソッドはPUTに固定されています。ボディはicodeエンコードされたCallLiが1個です:

- id_li: コールシーケンス番号のリスト。シーケンス番号は同一バッチ内で一意です。
- func_li: 関数enumの序数リスト
- arg_li: 対応する引数に対するicodeエンコードされたバイトペイロードのリスト

レスポンスはHTTP 200を返し、HTTP/1.1のTransfer-Encoding: chunkedまたはHTTP/2・HTTP/3のDATAストリーム内で明示的な長さベースのフレーミングを使用します。パースはトランスポート層のセグメンテーション境界とは独立しています:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

同一バッチ内では、異なるcall_idは実際の完了順で書き戻されます。サーバーサイドのストリーミングエンドポイントは、同一のcall_idに対して複数の連続するStreamItemフレームを出力し、その後StreamEndまたはエラーフレームを出力します。call_idが0の場合、デコード失敗、カウントオーバーフロー、サイズ制限超過などのバッチレベルのフレーミングエラーを示します。

### ステータスコードの定義

基盤となる表現では、個々のコールステータスにu8を使用します。フレームワークは以下のセマンティクスを予約しています:

- Ok: ユナリコールが成功しました。ペイロードは戻り値のicodeバイトです
- StreamItem: 単一のストリーミングデータ項目。ペイロードは項目タイプのicodeバイトです
- StreamEnd: ストリーミングが正常に完了しました。ペイロードは空です
- Err: ビジネス層のエラーが返されました。ペイロードはエンドポイントエラータイプのicodeバイトです
- Captcha: 人間による認証が必要です。ペイロードは任意のcaptchaチャレンジデータです
- NeedSignin: サインインしていないか、セッションが期限切れです
- NoPermission: 権限が不十分です
- RateLimit: レート制限がトリガーされました
- MissFunc: 関数序数が見つからないか、廃止されています
- ArgsInvalid: リクエストボディ、入力引数、またはcaptchaリクエストヘッダーのデコードに失敗しました。
- BatchLimit: バッチあたりのコール数またはペイロードサイズが制限を超えました
- Internal: 予期せぬ内部サーバーエラーです
- MiddlewareErr: ミドルウェアが拒否されたか、実行に失敗しました

### キャプチャ再試行メカニズム

複数の並行サブコールが同時にキャプチャをトリガーした場合、フロントエンドはキャプチャプロンプトを統合せず、代わりに各call_idごとにユーザー登録済みの非同期キャプチャ関数を独立して呼び出し、その後、HTTPリクエストヘッダー`c`にbase64url形式の認証情報を載せた単一のPUTリクエストをサーバーへ直接再送信します。

## コード生成と増分的進化

### スキャンとCLI引数

CLIツールはclap_argsを介して引数を解析し、指定されたソースディレクトリ配下の公開モジュールと関数をスキャンします：

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- 位置引数: Rust APIソースディレクトリのパス（mod.rsまたはlib.rsを含む）。
- --rs: 生成されるRust enum、ルートバインディング、およびディスパッチャの出力ディレクトリ
- --js: 生成されるフロントエンドコーデック、エンドポイント関数、および型宣言の出力ディレクトリ
- --runtime: 生成コードにおけるフロントエンドランタイムのインポートパス。デフォルトは./_.js
- --icode-pkg: 生成コードにおけるicodeベースランタイムのインポートパッケージ名。デフォルトは@i18n.site/icode。
- --bigint-type: 指定された型エイリアスをBigIntコーデック（u64nまたはi64n）にマッピング。カンマ区切りの複数値またはフラグの反復を支持。

### 増分的に安定したenumと引数構造体の生成

各スキャンではまず既存の生成済みファイルを読み込み、関数の完全名に基づいて番号を整合します。新規関数には次の連番が割り当てられ、削除された関数はコメントプレースホルダーとして元の番号を保持され再利用されることはありません。また同名の関数が復元された場合も元の番号を引き続き使用するため、グレーリリースやホットリスタート時にバージョン間でのプロトコル互換性が保証されます：

```rust
// 編集禁止、hio_api_genによる生成物

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

ビジネス関数の引数（フレームワークパラメータを除く）については、以下のルールが自動的に適用されます：

- ビジネス引数がゼロの場合：空のペイロードを直接送信。構造体は生成されない。
- 単一のビジネス引数が既にカスタム構造体である場合：その構造体をそのまま再利用する。
- 単一のスカラー、コンテナ、またはenumの入力パラメータ、および複数パラメータの関数については、生成ファイル内にicodeメタデータと末尾アノテーションを保持するための非公開入力構造体が自動的に合成され、後から末尾にオプションパラメータを追加しても旧クライアントとの互換性を損なわないようにします。
- ビジネス関数が引数として &str または &[u8] を受け取る場合、生成される引数構造体は自動的にライフタイムパラメータを保持し、ゼロコピーデコードによりリクエストバッファから借用します。末尾に連続する Option パラメータには、icode のデフォルト値マーカーが自動的に付与されます。

### 型の到達可能性の追跡と検証

スキャナーは、各ルートが公開するルートインターフェース型から開始し、引数、戻り値、StreamTx のアイテム、ビジネスエラーを順次たどることで、モジュールやワークスペース全体で参照されるカスタム構造体、列挙型、型エイリアスを追跡します。

- インターフェースから実際に到達可能な型のみが生成され、内部のプライベートなデータ構造はフロントエンドに公開されません。
- ジェネリック構造体はインターフェース型の引数ごとに単一化され、型エイリアスは透過的に解決されます。
- フィールドレベルの skip 属性と const デフォルト属性は同期されます。デフォルト値に静的側で評価できない複雑な式が含まれている場合、スキャン時にエラーが報告されます。
- 64ビットの全精度を必要とする整数型については、--bigint-type により指定されたエイリアスを BigInt コーデックにマッピングし、ブラウザの倍精度浮動小数点数による精度低下を回避します。
- 到達可能なカスタム型に icode Encode または Decode の derive が欠けている場合、スキャンフェーズで正確なファイルパスとともにエラーが報告されます。

### JS 出力成果物の構造とコメントの透過処理

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) の静的コンパイル方式に従い、フロントエンドのコード生成はホストとなる Node や Bun ランタイムに依存しない純粋な Rust で実装されています。

- 構造体とタプルはコンパクトな位置ベースの配列表現を維持します。コンパイル時に繰り返し使用されるネイティブコンバイナは共有の _e.js と _d.js に抽出されます。同一のワイヤシグネチャを持つ型は再利用のために自動的に再エクスポートされ、バンドラによるオンデマンドのツリーシェーキングを可能にします。
- 各構造体と同期してフィールドインデックス定数オブジェクトが生成され、配列のデストラクチャリングとインデックス定数による名前ベースのフィールドアクセスの両方をサポートします。オブジェクトラップのオーバーヘッドはゼロです。
- ペイロードのない列挙型は名前付きの整数定数オブジェクトを生成し、ペイロードを持つ列挙型は識別付きタプルの和型を生成します。ビジネスエラーの列挙型と構造体は、対応する呼び出しのエラーデコーダに自動的にバインドされます。
- 各インターフェースファイルは ./_.js から基本的な呼び出しプリミティブをインポートし、関数 ID、入力エンコーダ、出力デコーダ、エラーデコーダを自動的にバインドします。
- また、TypeScriptのネームドタプルを使用して、すべてのフィールド名、フィールドインデックスの定数型、およびenumのバリアント定義を保持した完全な.d.ts宣言ファイルを同期的に生成します。
- Rustソースからドックコメントを抽出し、生成された.jsおよび.d.tsファイル内の関数、パラメータ、構造体、フィールド、enumのバリアントに自動的に渡します。

## フロントエンドの使いやすさ

### 実行時の設定

フロントエンド実行時ライブラリ./_.jsは、State、StatusError、および以下の環境設定フックをエクスポートします：

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// APIのベースアドレスまたはルートプレフィックスを設定します
setBase('/api')

// オプション：バッチ制限を調整（デフォルト：1バッチあたり最大64項目、256KiB）。
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// 非同期CAPTCHAポップアップロジックを登録します。各トリガーはマージせずに個別に呼び出されます。
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// グローバルなステータスコードフックを登録します。返り値は登録解除に使用できます。
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### ビジネスコールと自動バッチ処理

生成されたフロントエンド関数は、通常の非同期関数と同一の動作をします。実行時ライブラリはルートごとに保留中のキューを維持し、オプションの末尾パラメータを介してシグナルやヘッダーの渡しもサポートします：

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// 同一イベントループ内で同一ルートへの呼び出しは、マイクロタスクを介して自動的に1つのPUTに統合されます。
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// フィールドはデストラクチャリングまたは構造体インデックスの定数を通じてアクセス可能で、追加のラッパーオブジェクトは不要です。
const [uid, name] = user
console.log(uid, name, user[User.name])

// 型付けされたビジネスエラーは自動的にデコードされた後、スローされます。
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('パスワードが間違っています')
  }
}

// サーバーサイドのストリーミングプッシュはAsyncIterableを返し、AbortSignalによるアクティブなキャンセルをサポートします。
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

バッチ処理と直接送信のルール：

- 同一ルートの単一呼び出しはキューに追加され、最初の項目にマイクロタスクがスケジュールされてキューを一括でフラッシュします。キュー内の項目数またはエンコードされたバイト数が制限に達した場合、バッチは即座に送信されます。
- captchaヘッダーcを伴うリトライ呼び出し、単一バッチのバイト閾値を超える過大なペイロード、およびサーバーサイドのストリーミング呼び出しは、バッチキューを自動的にバイパスし、独立したPUTリクエストを発行する。これにより、フロントエンドによるストリーミングリクエストのキャンセルが、同じバッチ内の短い呼び出しを意図せず中途終了させるのを防ぐ。

## 動的証明書キャッシュ

複数ドメインのTLSおよびQUICシナリオ向けに、証明書読み込みコントラクトとシングルコアのロックフリーキャッシュを提供する：

- ストレージ適応の分離：hio_cert_trait::CertLoaderはSendバインドを要求しないため、基盤層がスレッドローカルの接続プールを直接保持できる。loadは任意のSNIを受け取る（SNIが不存在の場合はCertScope::Defaultを返す）、ExactおよびWildcardスコープをサポートする。
- 並行統合と退去：hio_cert::CertStoreはコアごとのRcを介して共有される。同一ドメインに対する並行コールドロードは、タイムアウト制御付きの単一アップストリームフェッチに統合される。S3-FIFOおよびLRU退去ポリシー、空の結果やエラーに対するネガティブキャッシュ、バックグラウンドの定期的なクリーンアップをサポートする。
- 期限切れ安全な削除：期限切れ証明書が検出された場合、リーフ証明書のSHA-256フィンガープリントを含むExpiredCertがCertLoader::removeに渡され、並行リニューアル時に新規発行された証明書を誤って削除することを防ぐ。
- プロトコル横断の再利用：同一のCertStoreが、設定されたALPNリストに従いresolve_tcpおよびresolve_quicを介してTCPとQUICのサーバー設定を生成・キャッシュし、TLSハンドシェイクとの直接統合のためにSniResolveインターフェースを実装する。

## グレースフルシャットダウンと中断なし再起動

### シャットダウンシグナルと接続ドレイン

サーバーはhio_signal::ShutdownFlag（Server::with_shutdown_flagまたはファサードServer::with_ctrl_c）を介して割り込みおよび終了シグナルを監視する：

- シグナルを受信すると、直ちに新規接続の受け入れを停止し、アイドル状態の長寿命接続をウェイクアップして閉じる。同時に、アクティブなHTTP/2およびHTTP/3接続にGOAWAYフレームを送信してクライアントの移行を通知する。
- drain_timeoutウィンドウ内で、進行中のリクエストとアクティブなストリームが自然に完了するのを待った後、残りの接続をグレースフルに回収し、タイムアウト時にプロセスを終了する。

### Linuxホットリスタートとsystemd統合

Linuxのコアごとの独立イベントループアーキテクチャを前提に、hio_restartとhio_quic_dcidが連携してパケットロスゼロのホットリスタートを実現する：

- カーネルレベルのトラフィック分割とTCP移行：各ワーカーコアはSO_REUSEPORTを介してポートをリッスンします。Linuxでは、KernelRouterが共有マップを作成し、BpfProg（BPF_PROG_TYPE_SK_REUSEPORT）をアタッチします。新しいインスタンスの準備が整うと、active_genの生成が切り替えられ、新規接続が新プロセスにルーティングされます。同時に、net.ipv4.tcp_migrate_reqにより、まだacceptで取得されていないハンドシェイク接続が移行されます。
- DCIDベースのQUICルーティング：QUICサーバーは、マジックバージョン、生成番号、ワーカーコアIDを宛先接続識別子DcidRouteにエンコードします。アップグレード期間中、eBPFプログラムはロングヘッダーのハンドシェイクパケットを新世代に、旧世代を含むショートヘッダーのデータパケットを旧プロセスの対応するコアにルーティングします。旧プロセスはHTTP/3 GOAWAYを発行してクライアントの移行を誘導し、これに協力します。
- systemd連携フロー：サービスユニットはType=notifyモードを使用します。SdNotifyがReady、Reloading、Stoppingの状態をsystemdに報告し、旧インスタンスにドレインを通知する前に、Unixドメインソケットを介してBPFマップのファイル記述子を引き継ぎます。
- 開発マシンおよび制限環境でのフォールバック：macOS上、またはCAP_BPF / CAP_NET_ADMIN権限を欠いた環境では、システムは自動的にUnixドメインソケットのSCM_RIGHTS（handoff_listener）を介してリッスンファイル記述子を引き継ぐ方式にダウングレードし、GOAWAYと連携して接続のドレインを完了します。

## このワークスペースのビルド

Cratesは、レジストリの`version`の隣に`path`要件を記述することでランタイムに依存するため、[hio](https://atomgit.com/net3/hio)のチェックアウトをこのリポジトリの隣に配置する必要があります。`cargo publish`を実行するとpathが削除され、version要件のみが保持されるため、ローカルのディレクトリ構成がリリースに影響を与えることはありません。
