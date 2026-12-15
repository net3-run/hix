[![授權](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![英文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![簡體中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API 堆疊的零巨集掃描與程式碼產生工具。

它會從慣用目錄中讀取 Rust 原始碼，解析所有可從公共 async 函式抵達的傳輸格式類型，並輸出穩定的 Rust 分發器以及與 Rust icode 位元組相容的瀏覽器編碼／解碼模組。

## 安裝

```sh
cargo install --path gen
```

## 用法

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

參數：

- `<api_dir>`：包含 `mod.rs` 或 `lib.rs` 的目錄；其下的每個公共子模組皆對應到一個路由群組。
- `--rs`：輸出 `func.rs`、`mod.rs` 以及各路由分發器檔案的目錄。
- `--js`：輸出編碼／解碼模組、常數以及 `.d.ts` 宣告的目錄。
- `--runtime`：前端執行時序的匯入路徑，預設為 `./_.js`。
- `--icode-pkg`：前端 icode 執行時序的套件名稱或原始碼路徑，預設為 `@i18n.site/icode`。
- `--bigint-type`：要對應到 `u64n` 或 `i64n` BigInt 編碼／解碼的類型別名；可多次傳入或以逗號分隔。

## 掃描規範

路由為 `api_dir` 下的公共子模組；模組中的每個公共 `async fn` 皆為一個介面，而參數順序定義傳輸格式順序。路由下嵌套的公共模組仍保留在該路由群組中。

框架參數不包含在前端簽名中：

- `&Ctx`。
- `SetCookie` 與 `SetHeader`——若出現任一個，該介面將被標記為寫入回應標頭。
- `Ext<T>`——從請求上下文中擷取，並以 `Ext(Rc<T>)` 的形式傳入。
- `StreamTx<T>`——標記該介面為伺服器端串流呼叫；入口類型為 `T`。

所有其他參數均為業務輸入參數。函式回傳 `hio_api_core::Result<T>` 或 `hio_api_core::Result<T, E>`；串流函式則回傳 `hio_api_core::Result<()>` 或 `hio_api_core::Result<(), E>`。傳輸層級的 `Result<T, E>` 輸入參數或串流元素必須明確指定兩個類型參數，並會呈現為 `core::result::Result`。

所產生工件的路徑必須使用 ASCII 字元。經 ASCII 大小寫折疊後，系統會針對內建檔案及各路徑之間檢查重複；非 ASCII 路徑或衝突皆會在寫入任何檔案前中止。

## 穩定的函數編號

產生前會先讀取先前的 `Func` 枚舉。現有變體保留其編號；已刪除的變體以 `// Variant = Id,` 註解形式保留；新變體則從歷史最高編號之後續接。編號絕不重新指派給其他函數，因此舊版客戶端在金絲雀升級期間仍保持相容。編號僅取自輸出目錄中的 `func.rs`：若該檔案遺失，而其他已產生檔案仍然存在、無法讀取或無法解析，產生作業會直接失敗，而非重新編號；刪除整個輸出目錄是重新編號的明確方式。

## 輸入參數包裝

業務輸入參數在單一位置統一解碼：

- 無業務輸入參數時：請求有效負載為空。
- 唯一的業務輸入為結構體時：該結構體被直接解碼。
- 唯一的業務輸入為標量、容器、元組或枚舉，或存在多個輸入時：將產生一個隱藏的 `#[derive(icode::Decode)] struct __<Route><Fn>Args`。
- `&str` 借用會予以保留，因此包裝結構體會攜帶生命週期；`&[u8]` 則儲存為 `Vec<u8>`，並在呼叫時重新借用。
- 結尾處連續的 `Option<T>` 欄位會自動加上 `#[icode(default)]`，使舊版客戶端得以省略。

每個路由還會產生一個實作 `RpcHandler` 的 `Service`，以及一個供 `Router::put` 使用的 `service()` 建構函式。

## 類型可達性

掃描器會沿著輸入參數、傳回值、串流項目與業務錯誤追蹤 `mod`、`use` 及 `pub use`，涵蓋工作區內的路徑依賴，僅產生真正可達的類型。

- 泛型結構體與枚舉會依據其實體類型參數進行單形化。
- `type` 別名會自動展開；透過 `--bigint-type` 指定的別名不產生檔案，直接使用 BigInt 編碼器。
- 欄位階層的 `#[icode(skip)]`、`#[icode(default)]` 與字面值 `#[icode(default = ...)]` 會同步至 schema；單獨的 `#[icode(default)]` 僅能從可靜態重現的 `Default::default()` 推導得出。
- 容器階層與欄位階層的 `#[icode(...)]` 均會嚴格解析；未知屬性及 `default = ...` 一律產生錯誤。
- 當出現以下任一情況時，產生程序將失敗並回報原始檔案與行號：手寫 `Default` 實作、枚舉缺少 `#[default]` 或多個 `#[default]`、存在 `Result` 欄位、預設值非字面量、未指定明確預設值的欄位緊接在具有預設值的欄位之後，或可達型別缺少 `Encode`/`Decode` 衍生。

## 前端產生檔案

前端產生檔案與 `icode.js` 對應：

- 重複的複合表達式會擷取至 `_e.js` 與 `_d.js`，並標記 `/*#__PURE__*/`；在同一命名空間內，線路格式相同的型別會直接重新匯出第一個編碼器。
- 每個具名型別會產生 `<Name>E.js` 與 `<Name>D.js>`。
- 結構體欄位索引以 `export const Name = { field: 0 }` 格式匯出；枚舉變體編號亦以相同方式匯出。
- 每個路由會產生 `<route>.js`，從 `--runtime` 匯入 `req` 與 `stream`，並綁定函數編號、輸入編碼器、結果解碼器與錯誤解碼器。
- `ty.d.ts` 會宣告結構體具名元組、唯讀索引常數、枚舉聯合型別，以及承載有效負載的變體。
- `///` 文件註解會保留至 JS 與 `.d.ts` 中，並轉換為 JSDoc。

## 限制

- `HashMap` 與 `HashSet` 沒有 icode 編碼器；請改用 `BTreeMap` 與 `BTreeSet`。
- 遞迴型別會被拒絕，因為產生的 JS 編碼器無法表示循環。
- `&[u8]` 輸入會在包裝結構體中解碼為 `Vec<u8>`，並在呼叫時重新借用，因為 icode 沒有針對借用位元組切片的解碼器。
- `Cow` 僅支援 `str`；顯式生命週期只允許 `'_`，而 `'static` 與具名生命週期會被拒絕；可變借用輸入亦不受支援。
- `cfg` 與 `cfg_attr` 無法用於閘控 API 項目、結構體欄位或枚舉變體；產生器無法在命令列上評估目標功能，因此會回報包含原始碼位置的錯誤。
