# hio_api

一套統一的 HTTP（HTTP/1.1、HTTP/2、HTTP/3）、動態憑證快取與串流批次處理框架，建立在 hio 執行緒本機端非同步執行環境與 [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) 欄式二進位編碼器之上。

所有 RPC 請求統一使用 PUT；輸入、輸出與業務錯誤均以 icode 編碼。單一請求支援複用並行調用與伺服器端串流推送，並透過純慣例式、零宏掃描自動生成增量枚舉與瀏覽器端調用模組。

## 設計目標

- 統一多協議伺服器：預設提供 HTTP/1.1，TLS、HTTP/2（完全自研 QUIC）及 HTTP/3 可透過 feature 依需求啟用，並呈現統一的 routing 與串流回應抽象。
- 執行緒本機端無鎖架構：繼承 hio 的每核心專屬事件循環模型；熱路徑不引入跨核心鎖、原子操作或動態分派装箱，中介體鏈於編譯時進行單態化。
- 分組批次處理與複用串流：支援在路由上掛載獨立中介體。對同一路由的並行調用被打包為單一 PUT；伺服器並行執行後，透過明確的封區串流依完成順序寫回，同時亦支援單一調用的持續伺服器端推送。
- 寫入標頭屏障機制：程式碼生成器於編譯時掃描介面簽名中的 SetCookie 或 SetHeader，生成 RpcHandler::writes_head。伺服器延遲沖刷回應標頭，直至所有寫入標頭調用完成後，再合併標頭並恢復串流輸出。
- 單核心無鎖動態憑證快取：依 SNI 按需載入並合併並行請求，支援萬用字串共享與到期回呼。同一快取實例依 ALPN 分別產出 TCP 與 QUIC 伺服器設定。
- 純慣例式、零宏程式碼生成：使用 Rust 語法解析掃描慣例目錄與公開非同步函數，增量維護 ID 永不重複的函數枚舉與分派器，並依需求生成可樹搖的 JS 模組及與 [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) 對齊的完整型別宣告。
- 無縫自動批次處理與 CAPTCHA 重試：瀏覽器執行環境會依路由自動批次化微任務；伺服器端串流呼叫則獨立發送並支援取消。觸發 CAPTCHA 狀態碼時，彈窗不予合併——每次呼叫各自重試，憑證經請求標頭回傳。
- 零中斷重啟與優雅關閉：整合 ShutdownFlag 訊號用於排空請求，並與 systemd 協同，在 Linux 上提供零封包遺失的熱重啟流程，涵蓋 TCP 遷移與基於 DCID 編碼之核心層級 QUIC 路由。

## 模組佈局

本工作區僅包含上層 RPC 套件：

- core（hio_api_core）：基於 icode 的串流批次處理核心，定義顯式的回應封裝、State 狀態碼、Ctx 請求上下文與屬性存取、每批次萃取器快取、RpcHandler::writes_head 寫入頭屏障，以及 StreamTx。
- cookie（hio_api_cookie）：裝置 Cookie 中介軟體與 DeviceId 萃取器；單一 i Cookie 承載固定長度識別碼與發行日期。
- captcha（hio_api_captcha）：Captcha 重試憑證萃取器，解碼 c 標頭中的無填充 base64url。
- gen（hio_api_gen / hio-api-gen）：Rust 語法掃描與程式碼產生 CLI 工具，透過 clap_args 解析參數，產出漸進穩定的 Func 列舉、伺服器端分發器、前端編解碼模組與型別宣告。
- js：瀏覽器端執行環境 _.js，提供基於微任務的自動合併批次佇列、串流封裝解析、獨立 Captcha 重試，以及狀態碼掛鉤。

## 後端人體工學

### 純慣例、零宏介面定義

依循 [hpc](https://github.com/i18n-site/hpc) 的目錄慣例，根目錄下的公開子模組會被掃描並對應至路由群組；子模組內的公開 async 函式直接暴露為介面，業務函式無需附加程序宏註解。

例如，目錄對應如下：

- api/mod.rs 中的 pub mod pub_api 暴露為路由模組 gen::pub_api
- api/auth.rs 中的 pub async fn signin 暴露為該群組下的介面。

參數在語法解析時自動依型別分類：

- 框架原始型別與處理器，包含 &Ctx、SetCookie、SetHeader 與 StreamTx，不列入前端參數清單。
- 提取器統一透過 Ext 宣告，例如 Ext(user): Ext<AuthUser>；業務型別使用完整路徑，例如 Ext<hio_srv_mw::Ip>、Ext<hio_api_cookie::DeviceId>，由伺服器端上下文自動提取。
- 其餘所有參數依宣告順序對應至前端呼叫參數，整筆載體以 icode 格式傳送。

業務函式範例：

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

// 元呼叫：當不需要自訂錯誤型別時，省略第二個泛型參數。
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// 自訂提取器與強型別業務錯誤。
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

// 寫入頭介面：當簽名包含 SetCookie 或 SetHeader 時，在產生的 writes_head 中標記為 true
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // 回傳 CAPTCHA 狀態碼，可選附帶驗證載體。
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // 業務錯誤透過 ? 自動轉為強型別錯誤框架。
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// 伺服器端串流推送：透過 StreamTx 持續發出條目。
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // 當客戶端斷開連線時，send 回傳錯誤；立即退出並釋放上游任務。
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### 提取器與批次內快取

同一批次中的並行呼叫共用請求上下文 Ctx。一旦自訂提取器實作 Extract，該批次內的執行緒本機上下文即依 TypeId 進行快取，防止多個並

```rust
使用 hio_api_core::{Ctx, Extract, Result, State};

公開結構體 AuthUser {
  公開 id: u64,
  公開 name: String,
}

實作 Extract 介面給 AuthUser {
  非同步函式 from_ctx(ctx: &Ctx) -> Result<Self> {
    將 device 設定為 ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // 直接以框架狀態碼中斷目前的子呼叫。
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### 標頭寫入屏障與並行執行

HTTP 回應標頭必須在第一個內文區塊之前送出；否則伺服器就無法再發出 Set-Cookie。

程式碼產生器會根據業務函式簽名產生 RpcHandler::writes_head(&self, func_id: u32) -> bool；伺服器會依批次是否包含寫入標頭的呼叫來切換輸出模式：

- 對於不含寫入標頭介面的普通批次，最外層中介件會在寫入 HTTP 回應標頭後立即刷新；子呼叫並行執行，並依完成順序回寫框架。
- 當批次包含寫入標頭介面時，所有子呼叫仍會並行啟動，但 HTTP 回應標頭的刷新會延後到所有寫入標頭呼叫都完成之後；較早完成的普通呼叫所產生的框架會暫存於記憶體緩衝區。當最後一個寫入標頭呼叫完成或提前退出時，回應標頭會立即合併送出，緩衝區內容會被清空，並恢復直接串流輸出。

### 路由、中介件與啟動

路由採用基於鏈式的泛型組裝方式，支援一般 HTTP 路由與分組批次處理路由共存；所有路由與中介件都在編譯期完成單形化，沒有動態分派的效能開銷。各層依註冊順序由內而外包覆；較晚註冊的層位於外側，會優先接收到請求。

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // 公開群組：掛載裝置識別碼 Cookie 中介件
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // 驗證群組：合併進主路由前，可選擇性地附加獨立中介件
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // 一般 HTTP 路由。
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // 共用的外層中介件。
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // 跨來源裝置 Cookie 需要明確啟用憑證
        .with_credential(true)
        // CAPTCHA 重新嘗試標頭需要明確列入白名單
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

底層的 hio_srv::Server 提供由驅動程式明確控制的入口點 Server::on(core, addr) 與 Server::with_listener(listener)；當 h3 功能啟用時，with_alt_svc 與 serve_h3(app, h3_cfg) 允許在同一個埠上同時提供 HTTP/1.1、HTTP/2 與 HTTP/3，並共用相同的路由、中間件與關閉旗標。

### 中間件與請求工具

從 [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) 與 [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) 精煉而成的執行緒本機中間件與提取器。裝置 Cookie 由 `hio_api_cookie` 提供，一般用途 HTTP 中間件由 `hio_srv_mw` 提供，而 CAPTCHA 憑證則由 `hio_api_captcha` 提供：

- CookieI：使用單一 i Cookie，其值為十六位元組的裝置識別碼加上固定的四位元組發行日期；若該 Cookie 不存在或格式錯誤，系統會產生隨機位元組並以 base64url 編碼方式傳送，同時設定 HttpOnly、Secure、Path=/、Partitioned 屬性，以及最多四百天的過期時間。
- 自動續約：當發行日期超過預設約 12 天的續約間隔，或落在未來時，系統會以更新的發行日期重新發行相同的 i；若請求位於該間隔內，則不會寫入任何回應標頭。邊緣代理會使用前 22 個字元作為穩定的路由金鑰。
- 網域政策：預設為 CookieDomain::AUTO_TLD，會從請求的 Host 中提取尾端的公共後綴標籤（可透過 with_tld_level 調整）；亦支援 CookieDomain::fixed（指定固定網域）與 CookieDomain::HOST_ONLY（限定於目前的 Host）。
- RealIp：預設不信任代理標頭；呼叫 .trusted() 後，會依照 CF-Connecting-IP、X-Real-IP、X-Forwarded-For 的優先順序解析客戶端的真實位址，若無標頭相符或信任功能未啟用，則回退至對端連線位址。
- CaptchaToken：從重新嘗試標頭 c 中讀取 base64url 編碼的 CAPTCHA 憑證，並將其注入上下文以進行 API 驗證。
- Cors：支援 CorsOrigin::Any、CorsOrigin::Echo 和 CorsOrigin::Fixed；自動攔截 OPTIONS 預檢請求並回傳 204；預設僅允許 content-type，captcha 標頭則透過 allow_header(hio_api_captcha::CAPTCHA_HEADER) 附加。
- BodyLimit：在中介層階段驗證請求有效負載的位元組長度限制，超出時回傳 413 Payload Too Large。
- TraceLog：當對應的 Info 日誌目標啟用時，記錄每個請求的方法、路徑、狀態碼、對端位址及微秒級持續時間。

## 封裝協定與狀態碼

### 請求與回應封裝

請求方法固定為 PUT；有效負載為單一 icode 編碼的 CallLi：

- id_li：呼叫序列號清單；序列號在同一批次內唯一。
- func_li：函式列舉序數清單
- arg_li：對應參數的 icode 編碼位元組有效負載清單

回應回傳 HTTP 200，在 HTTP/1.1 的 Transfer-Encoding: chunked 或 HTTP/2 與 HTTP/3 的 DATA 串流中使用顯式長度封裝；解析獨立於傳輸層的分段邊界：

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

在同一批次內，不同的 call_id 依實際完成順序寫回；伺服器端的串流端點會對同一 call_id 發出多個連續的 StreamItem 框架，後接 StreamEnd 或錯誤框架。當 call_id 為 0 時，表示批次層級的封裝錯誤，例如解碼失敗、計數溢位或超出大小限制。

### 狀態碼定義

底層表示使用 u8 作為個別呼叫的狀態；框架保留以下語義：

- Ok：單元呼叫成功；有效負載為傳回值的 icode 位元組
- StreamItem：單一流式資料項目；有效負載為該項目類型的 icode 位元組
- StreamEnd：串流正常完成；有效負載為空
- Err：回傳業務層錯誤；有效負載為端點錯誤類型的 icode 位元組
- Captcha：需要人工驗證；有效負載為可選的 captcha 挑戰資料
- NeedSignin：未登入或會話已過期
- NoPermission：權限不足
- RateLimit：觸發速率限制
- MissFunc：函式序數未找到或已停用
- ArgsInvalid：無法解碼請求有效負載、輸入參數或 captcha 請求標頭。
- BatchLimit：每批次呼叫次數或有效負載大小超出限制
- Internal：未預期的內部伺服器錯誤
- MiddlewareErr：中介層拒絕或執行失敗

### Captcha 重試機制

當多個並行子呼叫同時觸發 Captcha 時，前端不會合併 captcha 提示，而是針對每個 call_id 獨立呼叫使用者所註冊的異動 captcha 函式，隨後重新發送單一 PUT 請求，將 base64url 憑證置於 HTTP 請求標頭 `c` 中，直接傳送至伺服器。

## 程式碼產生與增量式演化

### 掃描與 CLI 參數

CLI 工具透過 clap_args 解析參數，並掃描指定原始碼目錄下的公開模組與函式：

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- 位置參數：Rust API 原始碼目錄的路徑（包含 mod.rs 或 lib.rs）。
- --rs：產生之 Rust 列舉型別、路由綁定與分發器的輸出目錄
- --js：產生之前端編解碼器、端點函式與型別宣告的輸出目錄
- --runtime：產生程式碼中前端執行環境的匯入路徑；預設為 ./_.js
- --icode-pkg：產生程式碼中 icode 基礎執行環境的匯入套件名稱；預設為 @i18n.site/icode。
- --bigint-type：將指定的型別別名對應至 BigInt 編解碼器（u64n 或 i64n）；支援以逗號分隔的值或重複指定的旗標。

### 增量式穩定的列舉型別與參數結構產生

每次掃描會先讀取已存在的產生檔案，並依函式的完整名稱對齊編號；新函式取得下一個連續編號，已刪除的函式將其編號保留為註記佔位符且永不重用，若恢復同名函式則沿用其原始編號，以此確保灰度發布與熱重新啟動期間各版本間的協議相容性：

```rust
// 請勿編輯，由 hio_api_gen 自動產生

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

針對業務函式參數（不含框架參數），系統會自動套用以下規則：

- 零個業務參數：直接傳送空載體；不產生任何結構體。
- 單一業務參數且該參數已為自訂結構體：直接沿用該結構體。
- 單一純量、容器或列舉型別的輸入參數，以及多參數函式，會自動在產生檔案中合成一個隱藏輸入結構體，用以承載 icode 原數據的結尾註解，使日後能輕鬆在結尾附加選填參數而不破壞舊版客戶端的相容性。
- 如果業務函式接受 `&str` 或 `&[u8]` 類型的引數，所產生的引數結構會自動攜帶生命週期參數，並透過零拷貝解碼從請求緩衝區借取資料；尾隨的連續 `Option` 參數則會自動加上 `icode` 預設值標記。

### 類型可達性追蹤與驗證

掃描器會從每個路由所公開的根介面類型開始，沿著引數、傳回值、`StreamTx` 項目以及業務錯誤向下追蹤，以掌握跨模組與整個工作區中被引用的自訂結構、枚舉與類型別名：

- 只有從介面實際可達的類型才會被產生；內部私有資料結構不會對外暴露給前端。
- 泛型結構會針對每個介面的類型引數進行單形化；類型別名則會透明解析。
- 欄位階層的跳過與常數預設屬性會同步處理；如果預設值包含無法在靜態側求值的複雜表達式，就會在掃描階段回報錯誤。
- 對於需要完整六十四位精度的整數類型，`--bigint-type` 會將指定的別名映射到 `BigInt` 編碼器，以避免瀏覽器雙精度浮點數造成的精度損失。
- 如果某個可達的自訂類型缺少 `icode Encode` 或 `Decode` derive，掃描階段會回報包含正確檔案路徑的錯誤。

### JS 產出結構與註解直通

遵循 [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js) 的靜態編譯風格，前端程式碼產生器以純 Rust 實作，完全不依賴主機的 Node 或 Bun 執行階段：

- 結構與元組會維持其緊緻的位置陣列表示；編譯期間，重複使用的原生組合子會被擷取至共用的 `_e.js` 與 `_d.js` 中；具有相同匯流排匯流簽章的類型會自動重新匯出以供重覆使用，讓匯包工具可根據需要進行樹狀搖除。
- 每個結構都會同步產生一個欄位索引常數物件，同時支援陣列解構與透過索引常數進行名稱-based 欄位存取，且完全沒有物件包裝的額外開銷。
- 無負載枚舉會產生具名稱的整數常數物件；有負載枚舉則會產生區分式元組聯合；業務錯誤枚舉與結構則會自動綁定至對應呼叫的錯誤解碼器。
- 每個介面檔案都會從 `./_.js` 匯入基礎的呼叫原語，自動綁定函式 ID、輸入編碼器、輸出解碼器與錯誤解碼器。
- 它也會同步產生完整的 .d.ts 宣告檔案，並使用 TypeScript 命名元組來保留所有欄位名稱、欄位索引常數類型以及枚舉變體定義。
- 從 Rust 原始碼中擷取文件註解，並自動將其轉發至所產生 .js 和 .d.ts 檔案中的函式、參數、結構體、欄位以及枚舉變體。

## 前端人體工學

### 執行階段設定

前端執行階段 ./_.js 匯出 State、StatusError 以及以下環境設定鉤子：

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// 設定 API 基礎位址或路由前綴
setBase('/api')

// 選選項目：調整批次上限（預設：每個批次最多 64 個項目和 256 KiB）。
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// 註冊非同步 CAPTCHA 彈出視窗邏輯；每次觸發皆獨立執行，不予合併
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// 註冊全域狀態碼鉤子；傳回值可用於取消訂閱。
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### 業務呼叫與自動批次處理

所產生的前端函式行為與一般非同步函式完全相同；執行階段會針對每個路由維護一個待處理佇列，並支援透過可選的結尾參數傳遞信號與標頭：

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// 同一個事件迴圈內對相同路由的呼叫，會透過微任務自動合併為單一 PUT 動作
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// 欄位可透過解構或結構體索引常數存取，不會產生額外的包裝物件
const [uid, name] = user
console.log(uid, name, user[User.name])

// 具有嚴格類型的業務錯誤會自動解碼後拋出
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('密碼錯誤')
  }
}

// 伺服器端串流推送會傳回 AsyncIterable，並支援透過 AbortSignal 主動取消
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

批次處理與直接傳送規則：

- 相同路由上的單向呼叫會被加入佇列，並針對第一個項目排程一個微任務以批量清空佇列；當佇列中的項目數量或編碼後字節數達到上限時，該批次即被立即傳送。
- 帶有 captcha 標頭 c 的重試呼叫、超過單一批次位元組閾值的超大負載，以及伺服器端串流呼叫，都會自動繞過批次佇列並發出獨立的 PUT 請求，以免前端取消串流請求時意外中斷同一批次中的短時呼叫。

## 動態憑證快取

針對多網域 TLS 與 QUIC 情境，提供憑證載入合約以及單核心的無鎖快取：

- 解耦式儲存適配：hio_cert_trait::CertLoader 不要求 Send 綁定，因此底層可直接持有執行緒本機連線池；load 接受可選的 SNI（當 SNI 不存在時傳回 CertScope::Default），並支援 Exact 與 Wildcard 範圍。
- 並行合併與淘汰：hio_cert::CertStore 透過每核心的 Rc 共享；針對同一網域的多個並行冷載入會合併為單一的上游取得操作，並具備超時控制；支援 S3-FIFO 與 LRU 淘汰策略、針對空結果與錯誤的負向快取，以及背景定期清理。
- 到期安全移除：偵測到已過期憑證時，會將包含葉憑證 SHA-256 指紋的 ExpiredCert 傳入 CertLoader::remove，以避免在並行更新期間誤刪新頒發的憑證。
- 跨協定重用：相同的 CertStore 會依據設定的 ALPN 清單，透過 resolve_tcp 與 resolve_quic 產生並快取 TCP 與 QUIC 伺服器組態，並實作 SniResolve 介面以直接整合 TLS 握手流程。

## 優雅關閉與零中斷重啟

### 關閉訊號與連線排空

伺服器透過 hio_signal::ShutdownFlag（Server::with_shutdown_flag 或外觀介面 Server::with_ctrl_c）監控中斷與終止訊號：

- 收到訊號後，立即停止接受新連線，喚起並關閉閒置的長期間連線；同時向現有的 HTTP/2 與 HTTP/3 連線傳送 GOAWAY 封框，通知客戶端進行遷移。
- 在 drain_timeout 時間窗口內，等待進行中的請求與活動串流自然完成，然後優雅地回收剩餘連線，超時後終止程序。

### Linux 熱重啟與 systemd 整合

針對 Linux 每核心獨立事件迴圈的架構，hio_restart 與 hio_quic_dcid 協同實現零封包遺失的熱重啟：

- 核心層級流量分割與 TCP 遷移：每個工作核心透過 SO_REUSEPORT 監聽埠位；在 Linux 上，KernelRouter 會建立共用映射並附加一個 BpfProg（BPF_PROG_TYPE_SK_REUSEPORT）。新實例就緒後，active_gen 代次即切換，將新連線導向新程序；同時 net.ipv4.tcp_migrate_req 會將尚未被 accept 讀取的握手連線遷移過來。
- 基於 DCID 的 QUIC 路由：QUIC 伺服器將魔術版本號、代次編號與工作核心 ID 編碼至目標連線識別碼 DcidRoute。升級期間，eBPF 程式將長標頭握手封包導向新代次，並將攜帶舊代次資訊的短標頭資料封包轉回舊程序對應的核心；舊程序則發出 HTTP/3 GOAWAY 以引導客戶端遷移，完成協調。
- systemd 協調流程：服務單元採用 Type=notify 模式；SdNotify 向 systemd 回報 Ready、Reloading 與 Stopping 狀態，並在通知舊實例排空流量前，透過 Unix 區域套接字移交 BPF 映射檔案描述元。
- 開發機與受限環境的降級方案：在 macOS 上或缺少 CAP_BPF / CAP_NET_ADMIN 權限的環境中，系統會自動降級為透過 Unix 區域套接字 SCM_RIGHTS（handoff_listener）移交監聽檔案描述元，並配合 GOAWAY 完成連線排空。

## 建置本工作區

這些 crates 透過 `path` 需求搭配註冊表的 `version` 來依賴執行階段，因此必須將 [hio](https://atomgit.com/net3/hio) 的簽出目錄置於本倉庫旁。`cargo publish` 會移除 path 需求、僅保留 version 需求，因此本機目錄結構不會影響發布版本。
