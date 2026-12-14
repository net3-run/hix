[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![簡體中文](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

hio API 技術棧的零宏掃描與程式碼生成工具。

它會讀取約定目錄下的 Rust 原始碼，解析公開異步函式可達的所有線格式類型，輸出穩定的 Rust 分發器，以及與 Rust icode 位元組層級一致的瀏覽器編解碼模組。

## 安裝

```sh
cargo install --path gen
```

## 使用

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

參數：

- `<api_dir>`：包含 `mod.rs` 或 `lib.rs` 的目錄，其下每個公開子模組對應一個路由群組。
- `--rs`：輸出的 `func.rs`、`mod.rs` 與各路由分發器目錄。
- `--js`：輸出的編解碼模組、常量與 `.d.ts` 宣告目錄。
- `--runtime`：前端執行時期的匯入路徑，預設 `./_.js`。
- `--icode-pkg`：前端 icode 執行時期的套件名稱或原始碼路徑，預設 `@i18n.site/icode`。
- `--bigint-type`：需要映射到 `u64n` 或 `i64n` BigInt 編解碼的類型別名，可重複傳入或以逗號分隔。

## 掃描約定

路由是 `api_dir` 下的公開子模組，模組內的每個公開 `async fn` 都是一個介面，參數順序即為線格式順序。路由下嵌套的公開模組仍歸入該路由群組。

框架參數不會進入前端簽名：

- `&Ctx`。
- `SetCookie` 與 `SetHeader`，出現任一即把介面標記為寫回應標頭。
- `Ext<T>`，從請求上下文提取後以 `Ext(Rc<T>)` 傳入。
- `StreamTx<T>`，把介面標記為伺服器端串流呼叫，條目類型為 `T`。

其餘參數都是業務入參。函式返回 `hio_api_core::Result<T>` 或 `hio_api_core::Result<T, E>`，串流函式返回 `hio_api_core::Result<()>` 或 `hio_api_core::Result<(), E>`。線級的 `Result<T, E>` 入參或串流元素必須寫明兩個類型參數，並渲染為 `core::result::Result`。

生成產物的路徑必須為 ASCII。路徑按 ASCII 大小寫折疊後，與內建檔案及彼此查重；非 ASCII 路徑或衝突都會在寫出任何檔案之前中止。

## 穩定函式編號

生成前會讀取上一次的 `Func` 列舉。已有變體保留編號，已刪除的變體以 `// Variant = Id,` 註解保留，新變體從歷史最大編號之後順延。編號不會改分配給其他函式，灰度升級期間舊用戶端仍然相容。編號只來自輸出目錄中的 `func.rs`：它缺失而其他生成檔案仍在、不可讀或不可解析時，生成直接失敗而不是重新編號；刪除整個輸出目錄才是顯式重編號。

## 入參包裝

業務入參統一在一處解碼：

- 沒有業務入參：請求負載為空。
- 唯一業務入參是結構體：直接解碼該結構體。
- 唯一業務入參是標量、容器、元組或列舉，或存在多個入參：生成隱藏的 `#[derive(icode::Decode)] struct __<Route><Fn>Args`。
- `&str` 保留借用，包裝結構體因此帶上生命週期；`&[u8]` 以 `Vec<u8>` 儲存，呼叫時再借用。
- 尾部連續的 `Option<T>` 自動附加 `#[icode(default)]`，舊用戶端可以省略。

每個路由還會生成實現 `RpcHandler` 的 `Service` 與供 `Router::put` 使用的 `service()` 建構器。

## 類型可達性

掃描器沿入參、返回值、串流條目與業務錯誤追蹤 `mod`、`use` 與 `pub use`，涵蓋所在工作區的路徑依賴，只生成真正可達的類型。

- 泛型結構體與列舉按具體實參單態化。
- `type` 別名自動展開；`--bigint-type` 指定的別名不生成檔案，直接使用 BigInt 編解碼。
- 欄位上的 `#[icode(skip)]`、`#[icode(default)]` 與字面量 `#[icode(default = ...)]` 會同步進 schema；裸 `#[icode(default)]` 只按能靜態重現的 `Default::default()` 推導。
- 容器級與欄位級的 `#[icode(...)]` 都嚴格解析，未知屬性與 `default = ...` 一律報錯。
- 手寫 `Default`、列舉缺少或存在多個 `#[default]`、`Result` 欄位、預設值不是字面量、預設欄位之後還有未標記預設的欄位，或可達類型缺少 `Encode`、`Decode` 衍生時，生成失敗並給出來源檔案與行號。

## 前端產物

前端產物對標 `icode.js`：

- 重複的複合表達式抽取到 `_e.js` 與 `_d.js`，以 `/*#__PURE__*/` 標記；同一命名空間內線格式相同的類型直接重新匯出第一個編解碼器。
- 每個具名類型生成 `<Name>E.js` 與 `<Name>D.js`。
- 結構體欄位索引匯出為 `export const Name = { field: 0 }`；列舉變體編號同樣匯出。
- 每個路由生成 `<route>.js`，從 `--runtime` 匯入 `req` 與 `stream`，綁定函式編號、入參編碼器、結果解碼器與錯誤解碼器。
- `ty.d.ts` 宣告結構體具名元組、唯讀索引常量、列舉聯合與帶負載變體。
- `///` 註解透傳到 JS 與 `.d.ts`，轉換為 JSDoc。

## 限制

- `HashMap` 與 `HashSet` 沒有 icode 編解碼，請改用 `BTreeMap` 與 `BTreeSet`。
- 遞迴類型會被拒絕，因為生成的 JS 編解碼無法表達循環。
- `&[u8]` 入參在包裝結構體中按 `Vec<u8>` 解碼，調用時再借用，因為 icode 沒有借用字節切片的解碼器。
- `Cow` 僅支援 `str`；顯式生命週期只允許 `'_`，`'static` 與命名生命週期會被拒絕；可變借用入參不支援。
- `cfg` 與 `cfg_attr` 不能門控 API 項、結構體欄位與枚舉變體；生成器無法在命令行求值目標 feature，會帶源碼位置報錯。
