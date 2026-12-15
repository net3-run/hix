[![giấy phép](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Tiếng Anh](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Tiếng Trung giản thể](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Công cụ quét và tạo mã không macro cho ngăn xếp hio API.

Công cụ này đọc mã nguồn Rust từ một thư mục theo quy ước, phân giải tất cả kiểu định dạng truyền thông có thể truy cập được từ các hàm async công khai, và xuất ra một trình điều khiển Rust ổn định cùng các mô-đun mã hóa/giải mã cho trình duyệt tương thích về mặt byte với icode Rust.

## Cài đặt

```sh
cargo install --path gen
```

## Cách sử dụng

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Các tham số:

- `<api_dir>`: Thư mục chứa `mod.rs` hoặc `lib.rs`; mỗi mô-đun con công khai bên dưới nó sẽ ánh xạ tới một nhóm tuyến đường.
- `--rs`: Thư mục đầu ra cho `func.rs`, `mod.rs` và các tệp trình điều khiển theo từng tuyến đường.
- `--js`: Thư mục đầu ra cho các mô-đun mã hóa/giải mã, hằng số và các khai báo `.d.ts`.
- `--runtime`: Đường dẫn nhập cho runtime phía frontend, mặc định là `./_.js`.
- `--icode-pkg`: Tên gói hoặc đường dẫn nguồn cho runtime icode phía frontend, mặc định là `@i18n.site/icode`.
- `--bigint-type`: Các bí danh kiểu để ánh xạ tới mã hóa/giải mã BigInt `u64n` hoặc `i64n`; có thể truyền lặp lại hoặc phân cách bằng dấu phẩy.

## Quy ước quét

Các tuyến đường là các mô-đun con công khai bên dưới `api_dir`; mỗi `async fn` công khai trong một mô-đun là một giao diện, và thứ tự tham số xác định thứ tự định dạng truyền thông. Các mô-đun công khai lồng nhau bên dưới một tuyến đường vẫn thuộc nhóm tuyến đường đó.

Các tham số framework sẽ bị loại khỏi chữ ký phía frontend:

- `&Ctx`.
- `SetCookie` và `SetHeader`—nếu một trong hai xuất hiện, giao diện sẽ được đánh dấu là ghi tiêu đề phản hồi.
- `Ext<T>`—được trích xuất từ ngữ cảnh yêu cầu và truyền vào dưới dạng `Ext(Rc<T>)`.
- `StreamTx<T>`—đánh dấu giao diện là một cuộc gọi luồng phía máy chủ; kiểu phần tử đầu vào là `T`.

Tất cả các tham số còn lại đều là tham số đầu vào nghiệp vụ. Hàm trả về `hio_api_core::Result<T>` hoặc `hio_api_core::Result<T, E>`; các hàm luồng trả về `hio_api_core::Result<()>` hoặc `hio_api_core::Result<(), E>`. Các tham số đầu vào hoặc phần tử luồng kiểu `Result<T, E>` ở cấp truyền thông phải khai báo rõ cả hai tham số kiểu và được hiển thị dưới dạng `core::result::Result`.

Các đường dẫn của các sản phẩm tạo ra phải ở dạng ASCII. Sau khi quy đổi chữ hoa/chữ thường theo ASCII, các đường dẫn được kiểm tra trùng lặp với các tệp tích hợp sẵn và với nhau; các đường dẫn không phải ASCII hoặc xung đột sẽ gây dừng trước khi bất kỳ tệp nào được ghi.

## Đánh số hàm ổn định

Trước khi tạo, enum `Func` trước đó sẽ được đọc. Các biến thể hiện có giữ nguyên số của chúng; các biến thể bị xóa được giữ lại dưới dạng chú thích `// Variant = Id,`; các biến thể mới tiếp tục sau số cao nhất trong lịch sử. Số không bao giờ được gán lại cho các hàm khác, do đó các client cũ vẫn tương thích trong quá trình nâng cấp canary. Số chỉ được lấy từ `func.rs` trong thư mục đầu ra: nếu tệp này thiếu trong khi các tệp được tạo khác vẫn còn tồn tại, không thể đọc hoặc không thể phân tích cú pháp, quá trình tạo sẽ thất bại hoàn toàn thay vì đánh số lại; xóa toàn bộ thư mục đầu ra là cách rõ ràng để đánh số lại.

## Bao bọc tham số đầu vào

Các tham số đầu vào nghiệp vụ được giải mã thống nhất tại một điểm duy nhất:

- Không có tham số đầu vào nghiệp vụ: tải trọng yêu cầu trống.
- Đầu vào nghiệp vụ duy nhất là một struct: struct này được giải mã trực tiếp.
- Đầu vào nghiệp vụ duy nhất là một kiểu vô hướng, container, tuple hay enum, hoặc có nhiều đầu vào: một struct ẩn `#[derive(icode::Decode)] struct __<Route><Fn>Args` sẽ được tạo ra.
- Các tham chiếu `&str` được giữ nguyên, do đó struct bao bọc mang theo một lifetime; `&[u8]` được lưu dưới dạng `Vec<u8>` và được tham chiếu lại tại thời điểm gọi.
- Các trường `Option<T>` liên tiếp ở cuối tự động nhận `#[icode(default)]`, nhờ đó các client cũ có thể bỏ qua chúng.

Mỗi route cũng tạo ra một `Service` triển khai `RpcHandler` và một hàm khởi tạo `service()` để sử dụng với `Router::put`.

## Khả năng tiếp cận của kiểu

Bộ quét lần theo `mod`, `use` và `pub use` dọc theo các tham số đầu vào, giá trị trả về, các mục luồng và lỗi nghiệp vụ, bao gồm các phụ thuộc đường dẫn trong không gian làm việc, và chỉ tạo ra các kiểu thực sự có thể tiếp cận được.

- Các struct và enum generic được đơn hình hóa dựa trên các đối số kiểu cụ thể của chúng.
- Các bí danh `type` được tự động mở rộng; các bí danh được chỉ định qua `--bigint-type` không tạo tệp mà dùng trực tiếp codec BigInt.
- `#[icode(skip)]`, `#[icode(default)]` và `#[icode(default = ...)]` ở cấp độ trường được đồng bộ vào schema; một `#[icode(default)]` đơn thuần chỉ được suy ra từ `Default::default()` có thể tái tạo tĩnh.
- Cả `#[icode(...)]` ở cấp độ container lẫn cấp độ trường đều được phân tích cú pháp nghiêm ngặt; các thuộc tính không xác định và `default = ...` luôn tạo ra lỗi.
- Quá trình tạo sẽ thất bại kèm tệp nguồn và số dòng khi một impl `Default` được viết thủ công, một enum thiếu `#[default]` hoặc có nhiều hơn một, có một trường `Result`, giá trị mặc định không phải là một literal, một trường không có mặc định tường minh xuất hiện sau một trường có mặc định, hoặc một kiểu truy cập được thiếu các derive `Encode`/`Decode`.

## Các artifact frontend

Các artifact frontend mô phỏng `icode.js`:

- Các biểu thức phức hợp lặp lại được trích xuất vào `_e.js` và `_d.js`, đánh dấu bằng `/*#__PURE__*/`; các kiểu có định dạng wire giống hệt trong cùng một namespace sẽ tái xuất trực tiếp codec đầu tiên.
- Mỗi kiểu có tên tạo ra `<Name>E.js` và `<Name>D.js`.
- Các chỉ mục trường struct được xuất dưới dạng `export const Name = { field: 0 }`; các số biến thể enum cũng được xuất tương tự.
- Mỗi route tạo ra `<route>.js`, nhập `req` và `stream` từ `--runtime`, và liên kết số hàm, bộ mã hóa đầu vào, bộ giải mã kết quả và bộ giải mã lỗi.
- `ty.d.ts` khai báo các tuple có tên của struct, các hằng số chỉ mục chỉ đọc, các union của enum và các biến thể mang payload.
- Các chú thích tài liệu `///` được đưa sang JS và `.d.ts`, chuyển đổi thành JSDoc.

## Các hạn chế

- `HashMap` và `HashSet` không có codec icode; hãy dùng `BTreeMap` và `BTreeSet` thay thế.
- Các kiểu đệ quy bị từ chối vì codec JS được sinh ra không thể biểu diễn chu trình.
- Các đầu vào `&[u8]` được giải mã thành `Vec<u8>` trong struct bao bọc và được mượn lại tại thời điểm gọi, vì icode không có bộ giải mã cho các lát byte được mượn.
- `Cow` chỉ hỗ trợ `str`; các lifetime tường minh chỉ cho phép `'_`, trong khi `'static` và các lifetime có tên đều bị từ chối; các đầu vào mượn có thể ghi không được hỗ trợ.
- `cfg` và `cfg_attr` không thể dùng để chặn các mục API, trường struct hoặc biến thể enum; trình tạo không thể đánh giá tính năng đích trên dòng lệnh và sẽ báo lỗi kèm vị trí trong mã nguồn.
