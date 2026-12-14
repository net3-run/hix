[![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/README.md) [![Tiếng Trung giản thể](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/gen/i18n/zh/README.md)

# hio_api_gen

Công cụ quét không macro và tạo mã cho ngăn xếp kỹ thuật hio API.

Nó đọc mã nguồn Rust trong thư mục theo quy ước, phân tích toàn bộ các kiểu định dạng tuyến tính có thể truy cập từ các hàm bất đồng bộ được công khai, và xuất ra bộ phân phối Rust ổn định cùng các mô-đun mã hóa/giải mã cho trình duyệt tương thích ở cấp độ byte với icode của Rust.

## Cài đặt

```sh
cargo install --path gen
```

## Sử dụng

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

Các tham số:

- `<api_dir>`: thư mục chứa `mod.rs` hoặc `lib.rs`, trong đó mỗi mô-đun con được công khai tương ứng với một nhóm định tuyến.
- `--rs`: thư mục chứa `func.rs`, `mod.rs` và các bộ phân phối định tuyến được xuất ra.
- `--js`: Mô-đun mã hóa/giải mã, hằng số và thư mục khai báo `.d.ts` được xuất ra.
- `--runtime`: Đường dẫn nhập cho thời gian chạy phía trước, mặc định `./_.js`.
- `--icode-pkg`: Tên gói hoặc đường dẫn mã nguồn cho thời gian chạy icode phía trước, mặc định `@i18n.site/icode`.
- `--bigint-type`: Alias kiểu cần ánh xạ tới mã hóa/giải mã BigInt `u64n` hoặc `i64n`, có thể truyền lặp lại hoặc phân tách bằng dấu phẩy.

## Quy ước quét

Định tuyến là các mô-đun con công khai dưới `api_dir`, mỗi `async fn` công khai trong mô-đun là một giao diện, thứ tự tham số chính là thứ tự của định dạng tuyến. Các mô-đun công khai lồng bên dưới định tuyến vẫn được gộp vào nhóm định tuyến đó.

Các tham số framework không được đưa vào chữ ký phía frontend:

- `&Ctx`.
- `SetCookie` và `SetHeader`, xuất hiện bất kỳ một trong hai sẽ đánh dấu giao diện ghi header phản hồi.
- `Ext<T>`, trích xuất từ ngữ cảnh yêu cầu rồi truyền vào dưới dạng `Ext(Rc<T>)`.
- `StreamTx<T>`, đánh dấu giao diện là cuộc gọi luồng phía máy chủ, kiểu mục là `T`.

Các tham số còn lại đều là tham số đầu vào nghiệp vụ. Hàm trả về `hio_api_core::Result<T>` hoặc `hio_api_core::Result<T, E>`, hàm luồng trả về `hio_api_core::Result<()>` hoặc `hio_api_core::Result<(), E>`. Tham số đầu vào hoặc phần tử luồng dạng `Result<T, E>` ở cấp tuyến phải khai báo rõ hai tham số kiểu và được hiển thị thành `core::result::Result`.

Đường dẫn của sản phẩm tạo ra phải là ASCII. Sau khi gộp hoa/thường theo ASCII, đường dẫn sẽ được kiểm tra trùng với tệp tích hợp sẵn và giữa các tệp với nhau; đường dẫn không phải ASCII hoặc xung đột sẽ khiến quá trình dừng trước khi ghi bất kỳ tệp nào.

## Số hiệu hàm ổn định

Trước khi tạo, hệ thống sẽ đọc enum `Func` của lần trước. Các biến thể hiện có giữ nguyên số hiệu, biến thể đã xóa được giữ lại bằng chú thích `// Variant = Id,`, biến thể mới đánh số tiếp từ số hiệu lớn nhất trong lịch sử. Số hiệu sẽ không được gán lại cho hàm khác, trong quá trình nâng cấp dần client cũ vẫn tương thích. Số hiệu chỉ lấy từ `func.rs` trong thư mục đầu ra: nếu tệp này thiếu trong khi các tệp tạo khác vẫn tồn tại, không đọc được hoặc không phân tích được, quá trình tạo sẽ thất bại ngay thay vì đánh số lại; xóa toàn bộ thư mục đầu ra mới là đánh số lại một cách tường minh.

## Đóng gói tham số đầu vào

Các tham số đầu vào nghiệp vụ được giải mã tập trung tại một nơi:

- Không có tham số đầu vào nghiệp vụ: phần tải yêu cầu là rỗng.
- Tham số đầu vào nghiệp vụ duy nhất là struct: giải mã trực tiếp struct đó.
- Tham số đầu vào nghiệp vụ duy nhất là kiểu vô hướng, container, tuple hoặc enum, hoặc có nhiều tham số đầu vào: tạo ra `#[derive(icode::Decode)] struct __<Route><Fn>Args` ẩn.
- `&str` giữ nguyên tham chiếu, struct đóng gói do đó mang vòng đời; `&[u8]` được lưu bằng `Vec<u8>`, mượn lại khi gọi.
- Các `Option<T>` liên tiếp ở cuối tự động được thêm `#[icode(default)]`, client cũ có thể bỏ qua.

Mỗi định tuyến còn tạo ra `Service` triển khai `RpcHandler` và hàm khởi tạo `service()` dùng cho `Router::put`.

## Khả năng truy cập của kiểu

Trình quét theo dõi `mod`, `use` và `pub use` dọc theo tham số đầu vào, giá trị trả về, mục luồng và lỗi nghiệp vụ, bao quát phụ thuộc đường dẫn trong workspace hiện tại, chỉ tạo ra những kiểu thực sự truy cập được.

- Các struct và enum tổng quát được đơn hình hóa theo tham số cụ thể.
- Bí danh `type` được tự động mở rộng; bí danh do `--bigint-type` chỉ định không tạo tệp mà dùng trực tiếp BigInt để mã-giải mã.
- `#[icode(skip)]`, `#[icode(default)]` và `#[icode(default = ...)]` nguyên từ trên trường được đồng bộ vào schema; `#[icode(default)]` đơn thuần chỉ suy luận theo `Default::default()` có thể tái tạo tĩnh.
- `#[icode(...)]` ở cấp container và cấp trường đều được phân tích nghiêm ngặt; thuộc tính không xác định và `default = ...` đều gây lỗi.
- Nếu `Default` viết tay, enum thiếu hoặc có nhiều `#[default]`, trường `Result`, giá trị mặc định không phải nguyên từ, có trường chưa đánh dấu mặc định sau các trường mặc định, hoặc kiểu truy cập được thiếu phái sinh `Encode` hoặc `Decode`, quá trình tạo sẽ thất bại và báo tệp nguồn cùng số dòng.

## Sản phẩm frontend

Sản phẩm frontend tuân theo `icode.js`:

- Các biểu thức phức hợp trùng lặp được trích vào `_e.js` và `_d.js`, đánh dấu bằng `/*#__PURE__*/`; trong cùng một không gian tên, các kiểu có định dạng tuyến giống nhau sẽ tái xuất bộ mã-giải mã đầu tiên.
- Mỗi kiểu có tên tạo ra `<Name>E.js` và `<Name>D.js`.
- Chỉ số trường struct được xuất dạng `export const Name = { field: 0 }`; số hiệu biến thể enum cũng được xuất tương tự.
- Mỗi định tuyến tạo ra `<route>.js`, nhập `req` và `stream` từ `--runtime`, liên kết số hiệu hàm, bộ mã hóa tham số đầu vào, bộ giải mã kết quả và bộ giải mã lỗi.
- `ty.d.ts` khai báo tuple có tên của struct, hằng số chỉ mục chỉ đọc, union enum và biến thể mang tải.
- Chú thích `///` được truyền thẳng sang JS và `.d.ts`, chuyển thành JSDoc.

## Giới hạn

- `HashMap` và `HashSet` không có mã hóa/giải mã icode, vui lòng dùng `BTreeMap` và `BTreeSet`.
- Kiểu đệ quy sẽ bị từ chối vì mã hóa/giải mã JS sinh ra không thể biểu diễn vòng lặp.
- Tham số đầu vào `&[u8]` trong struct bao sẽ được giải mã theo `Vec<u8>`, rồi mượn khi gọi, vì icode không có bộ giải mã cho slice byte dạng mượn.
- `Cow` chỉ hỗ trợ `str`; vòng đời tường minh chỉ cho phép `'_`, `'static` và vòng đời đặt tên sẽ bị từ chối; tham số đầu vào dạng mượn khả biến không được hỗ trợ.
- `cfg` và `cfg_attr` không thể kiểm soát điều kiện các mục API, trường struct và variant enum; bộ tạo mã không thể đánh giá feature mục tiêu trên dòng lệnh, sẽ báo lỗi kèm vị trí trong mã nguồn.
