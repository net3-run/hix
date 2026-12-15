# hio_api_core

基於 hio 單核心執行環境與來自 [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) 的串流批次 RPC 核心，並建置於 [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) 之上。

單一 PUT 請求可承載一組以 icode 編碼的呼叫。伺服器在接受連線的核心上並行執行所有子呼叫，並依完成順序將結果寫入具明確框架的回應串流；個別呼叫亦可持續推送資料。當批次中包含會寫入回應標頭的呼叫時，標頭將保留至最後一個寫入標頭的呼叫完成後再一併送出。

## 主要功能

- 請求主體為 `CallLi`；各並行清單分別提供呼叫序列號、函式 ID 與 icode 編碼的輸入參數；解碼時需驗證各清單長度一致、呼叫序列號非零且唯一、批次數量與位元組限制均被遵守；超限的請求主體在欄式解碼分配記憶體前即遭拒絕。
- 回應串流在 HTTP 分塊主體內使用明確框架：`[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`；呼叫序列號由 1 起算，0 保留給批次層級協定錯誤；解析不依賴傳輸層封包邊界；變長整數採用精簡 LEB128 編碼，超出整數寬度或使用冗餘位元組的非最簡編碼將被視為協定錯誤並遭拒絕。
- 框架解析直接借用回應緩衝區，不複製有效負載，使呼叫端得以依到達順序讀取框架。解碼失敗時，呼叫端的游標不前移。
- 狀態碼涵蓋成功、串流入口、串流結束、業務錯誤、驗證碼、未認證、未授權、速率限制、函式未找到、輸入無效、批次超限、內部錯誤與中介軟體錯誤。
- 錯誤模型區分框架狀態與具強類型的業務錯誤。業務錯誤可透過 `?` 自動轉換；狀態碼可裸回傳，亦可承載已編碼的有效負載。提取器回傳的狀態亦可轉換為任意業務錯誤類型。
- 同一批次中的並行子呼叫會共享請求上下文。自訂提取器會依類型快取：當多個子呼叫同時提取相同類型時，`from_ctx` 僅執行一次，其餘呼叫等待並複用該結果。錯誤同樣會共享；若提取任務被取消，等待方會收到錯誤，而非無限期掛起。
- `Ctx::attr` 公開由中間件掛載的請求屬性，使外部 `Extract` 實作無需讓核心感知任何業務欄位即可讀取。裝置 Cookie、驗證碼與受信任的客戶端 IP 分別由 [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie)、[hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) 與 [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw) 提供。
- 標頭寫入屏障會依簽名在編譯時期標記：若批次中不含任何標頭寫入呼叫，回應標頭會立即送出。若含有，所有子呼叫先並行執行，一般呼叫的結果框架暫緩送出，待最後一個標頭寫入呼叫完成後，標頭再合併並一次性釋出。屏障由呼叫發送方的 `Drop` 確保解算，因此即使某個標頭寫入呼叫恐慌或被取消，標頭仍會正常釋出。
- 呼叫在其終止框架送出後即關閉；其後重複的傳送會被忽略。
- 伺服端串流介面會透過 `StreamTx` 持續傳送條目；當客戶端中斷連線導致底層通道關閉時，傳送會立即回傳錯誤，使業務任務得以退出。
- 所有狀態均使用 `Rc`、`Cell` 與 `RefCell`；未引入跨核心鎖、原子操作或包裝的 future。

## 使用方式

以下範例對應 `examples/rpc.rs`。

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// 示範分派器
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

// 每次批次只提取一次已登入的使用者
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

// 展示業務錯誤
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// 業務函式：`?` 會將提取器狀態傳播至 `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// 回傳 UTF-8 參數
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

`Extract::from_ctx` 會回傳該 crate 的 `Result`；`Ctx::extract` 則回傳 `StatusErr`。兩種轉換都讓業務函式可以使用 `?` 直接傳播錯誤，無論其回傳 `Result<T>` 或 `Result<T, BizErr>`。

## 介面

- `RpcHandler`: `writes_head` 和 `call`；產生碼會針對每個函式群組實現分發。
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`；實現 `Handler`，可直接掛載於 `Router::put`，並可在其上堆疊額外的中間件層。
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` 和 `Ext`：自訂提取器的合約以及業務函式的包裝類型。
- `SetHeader`: 附加回應標頭並覆寫狀態碼。`SetCookie`: 附加 Cookie。
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`，用於傳送 `StreamItem` 框架。
- `State`, `ApiErr`, `StatusErr`, `Result`：狀態碼、錯誤載體、提取器狀態及結果別名。
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` 和 `decode_frame_li`：回應框架的編碼/解碼，其中 `FrameRef` 以零拷貝方式借用原始緩衝區。
- `CallLi` 和 `RpcCfg`：請求批次，對呼叫次數、長度及原始請求體大小設定限制。
