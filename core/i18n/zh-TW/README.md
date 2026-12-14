# hio_api_core

基於 hio 單核 runtime 與 [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) 的串流批次處理 RPC 核心，建構於 [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) 之上。

單次 PUT 請求會攜帶一批 icode 編碼的呼叫。伺服器端在接受連線的核上並行執行全部子呼叫，並按完成順序將結果寫入顯式分訊框的回應串流；單一呼叫也可以持續推送資料。批次中包含寫回應標頭的呼叫時，回應標頭會等到最後一個寫標頭呼叫結束再統一發出。

## 核心特點

- 請求主體為 `CallLi`，平行列表分別給出呼叫序號、函式編號與 icode 編碼的輸入參數，解碼時會校驗長度一致、呼叫序號非 0 且不重複，以及批次數量與位元組上限；超出上限的請求主體在列式解碼配置記憶體之前就會被拒絕。
- 回應串流在 HTTP 分塊主體內使用顯式分訊框 `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`，呼叫序號從 1 開始，0 保留給批次層級的協定錯誤；解析不依賴傳輸層的封包切割邊界；可變長度整數採用緊湊 LEB128，超出整數寬度或使用冗餘位元組的非最簡編碼，都會以協定錯誤拒絕。
- 分訊框解析直接借用回應緩衝區，不複製酬載，呼叫方可以按到達順序逐訊框讀取；解碼失敗時不會移動呼叫方的游標。
- 狀態碼涵蓋成功、串流項目、串流結束、業務錯誤、驗證碼、未登入、無權限、流量限制、函式不存在、輸入參數錯誤、批次超限、內部錯誤與中介軟體錯誤。
- 錯誤模型區分框架狀態與強型別業務錯誤；業務錯誤可用 `?` 自動轉換，狀態碼可直接回傳或攜帶編碼後的酬載，擷取器回傳的狀態也能轉換為任意業務錯誤型別。
- 同一批次的並行子呼叫共用請求上下文。自訂擷取器依型別快取，多個子呼叫同時擷取同一型別時只執行一次 `from_ctx`，其餘等待並重用結果；失敗結果同樣會重用，擷取任務被取消時，等待者會收到錯誤，而不是一直懸置。
- `Ctx::attr` 公開中介軟體掛載的請求屬性，外部 `Extract` 實作據此讀取屬性，核心無需瞭解任何業務欄位。裝置 Cookie、驗證碼與可信用戶端 IP 分別位於 [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie)、[hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) 與 [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw)。
- 寫標頭屏障以編譯期簽章標記：批次不含寫標頭呼叫時立即發出回應標頭；包含寫標頭呼叫時，先並行執行全部子呼叫，一般呼叫的結果訊框會暫存，最後一個寫標頭呼叫結束時再合併回應標頭並一次釋出。屏障由呼叫傳送器的 `Drop` 結算，即使寫標頭呼叫 panic 或被取消，仍能釋出回應標頭。
- 呼叫在終止訊框之後關閉，後續重複傳送會被忽略。
- 伺服器端串流介面透過 `StreamTx` 持續傳送項目；用戶端斷線導致底層通道關閉時，傳送會立即回傳錯誤，業務任務即可退出。
- 所有狀態皆使用 `Rc`、`Cell` 與 `RefCell`，不引入跨核鎖、原子操作或裝箱 future。

## 使用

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

// 每個批次擷取一次登入使用者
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

// 示範業務錯誤
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// 業務函式：`?` 將擷取器狀態透傳到 `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// 回顯一個 UTF-8 參數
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

`Extract::from_ctx` 回傳 crate 的 `Result`，`Ctx::extract` 回傳 `StatusErr`；這兩處轉換讓業務函式無論回傳 `Result<T>` 還是 `Result<T, BizErr>`，都能直接使用 `?` 透傳。

## 介面

- `RpcHandler`：`writes_head` 與 `call`，由產生的程式碼實作各組函式的分派。
- `RpcService`：`new`、`with_cfg`、`with_batch_limit`；實作 `Handler`，可直接掛到 `Router::put`，並繼續疊加中介軟體層。
- `Ctx`：`peer`、`ip`、`attr`、`attr_li`、`method`、`method_str`、`version`、`path`、`target`、`query`、`head`、`header`、`body`、`extract`。
- `Extract` 與 `Ext`：自訂擷取器契約，以及提供給業務函式的包裝型別。
- `SetHeader`：附加回應標頭與覆寫狀態碼。`SetCookie`：附加 Cookie。
- `FrameTx`：`send_state`、`send_status`、`ok`、`reply`、`reply_stream`、`stream_tx`。
- `StreamTx`：`send`，傳送 `StreamItem` 訊框。
- `State`、`ApiErr`、`StatusErr`、`Result`：狀態碼、錯誤載體、擷取器狀態與結果別名。
- `Frame`、`FrameRef`、`FrameReader`、`FrameErr` 與 `decode_frame_li`：回應訊框的編解碼，其中 `FrameRef` 以零拷貝方式借用來源緩衝區。
- `CallLi` 與 `RpcCfg`：請求批次，以及數量、長度與原始請求主體上限。
