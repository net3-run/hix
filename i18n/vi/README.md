# hio_api

Khung tích hợp HTTP (HTTP/1.1, HTTP/2, HTTP/3), bộ nhớ đệm chứng chỉ động và xử lý hàng loạt dạng luồng, được xây dựng trên runtime async thread-local của hio và mã hóa nhị phân dạng cột [icode](https://atomgit.com/i18n-site/rs/tree/main/icode).

Tất cả yêu cầu RPC thống nhất sử dụng PUT; đầu vào, đầu ra và lỗi nghiệp vụ đều được mã hóa bằng icode. Một yêu cầu duy nhất hỗ trợ gọi đồng thời đaplex và đẩy luồng phía máy chủ; đồng thời, danh sách enum tăng dần và module gọi phía trình duyệt được tự động tạo qua quét thuần quy ước, không dùng macro.

## Mục tiêu thiết kế

- Máy chủ đa giao thức thống nhất: HTTP/1.1 được cung cấp mặc định, trong khi TLS, HTTP/2 (QUIC hoàn toàn tự phát triển) và HTTP/3 được kích hoạt theo nhu cầu thông qua features, cung cấp trừu tượng định tuyến và phản hồi luồng nhất quán.
- Kiến trúc thread-local không khóa: Kế thừa mô hình vòng lặp sự kiện độc quyền theo lõi của hio; các đường nóng không phát sinh khóa xuyên lõi, thao tác nguyên tử hay đóng hộp điều phối động, và chuỗi middleware được đơn hình hóa tại thời điểm biên dịch.
- Xử lý hàng loạt theo nhóm và luồng đaplex: Hỗ trợ gắn middleware độc lập lên các route. Các cuộc gọi đồng thời đến cùng một route được đóng gói vào một PUT duy nhất; máy chủ thực thi chúng đồng thời và ghi trả theo thứ tự hoàn thành qua luồng phân tách khung tường minh, đồng thời hỗ trợ đẩy liên tục phía máy chủ cho một cuộc gọi.
- Cơ chế rào chắn write-head: trình tạo mã quét các chữ ký giao diện tại thời điểm biên dịch để tìm SetCookie hoặc SetHeader và tạo RpcHandler::writes_head. Máy chủ trì hoãn đẩy tiêu đề phản hồi cho đến khi tất cả các cuộc gọi write-head hoàn tất, sau đó gộp các tiêu đề và tiếp tục xuất luồng.
- Bộ nhớ đệm chứng chỉ động không khóa lõi đơn: tải theo nhu cầu qua SNI và gộp các yêu cầu đồng thời, hỗ trợ chia sẻ wildcard và callback hết hạn. Cùng một instance bộ nhớ đệm phát ra cấu hình máy chủ TCP và QUIC tương ứng dựa trên ALPN.
- Tạo mã thuần quy ước, không macro: Sử dụng phân tích cú pháp Rust để quét thư mục quy ước và các hàm async công khai, duy trì tăng dần danh sách enum hàm với các ID không bao giờ tái sử dụng và một dispatcher, đồng thời tạo các module JS tree-shakable theo nhu cầu cùng đầy đủ khai báo kiểu đối chiếu với [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js).
- Phân lô tự động liền mạch và thử lại CAPTCHA: Môi trường chạy trình duyệt tự động gộp lô các vi tác vụ theo từng tuyến; các lệnh gọi truyền phát phía máy chủ được gửi độc lập và hỗ trợ hủy bỏ. Khi mã trạng thái CAPTCHA được kích hoạt, các cửa sổ bật lên không được gộp lại—mỗi lệnh gọi được thử lại riêng lẻ với thông tin xác thực được trả về qua tiêu đề yêu cầu.
- Khởi động lại không gián đoạn và tắt máy mượt mà: tích hợp tín hiệu ShutdownFlag để xả hết tác vụ, và cung cấp quy trình khởi động lại nóng không mất gói tin trên Linux phối hợp với systemd, bao gồm di chuyển TCP và định tuyến QUIC cấp nhân dựa trên mã hóa DCID.

## Bố cục Mô-đun

Không gian làm việc này chỉ chứa bộ RPC cấp cao:

- core (hio_api_core): Nhân xử lý lô truyền phát dựa trên icode, xác định khung phản hồi rõ ràng, các mã trạng thái State, ngữ cảnh yêu cầu Ctx và truy cập thuộc tính, bộ nhớ đệm bộ trích xuất theo từng lô, rào cản ghi đầu RpcHandler::writes_head, và StreamTx.
- cookie (hio_api_cookie): Middleware Cookie thiết bị và bộ trích xuất DeviceId; một i Cookie duy nhất mang theo định danh có độ dài cố định và ngày phát hành.
- captcha (hio_api_captcha): Bộ trích xuất thông tin xác thực thử lại Captcha, giải mã base64url không có đệm trong tiêu đề c.
- gen (hio_api_gen / hio-api-gen): một công cụ CLI quét cú pháp Rust và tạo mã, phân tích các đối số thông qua clap_args và tạo ra một enum Func ổn định dần dần, một bộ điều phối phía máy chủ, các mô-đun codec phía trước và các khai báo kiểu.
- js: môi trường chạy phía trình duyệt _.js, cung cấp hàng đợi lô tự động hợp nhất dựa trên vi tác vụ, phân tích khung truyền phát, thử lại captcha độc lập và các hook mã trạng thái.

## Tính Thân thiện của Backend

### Định nghĩa Giao diện theo Quy ước Thuần túy, Không có Macro

Theo quy ước thư mục của [hpc](https://github.com/i18n-site/hpc), các mô-đun con công khai dưới thư mục gốc được quét và tương ứng với các nhóm tuyến; các hàm async công khai trong một mô-đun con được hiển thị trực tiếp dưới dạng giao diện mà không yêu cầu các chú thích macro thủ tục trên các hàm nghiệp vụ.

Ví dụ, ánh xạ thư mục như sau:

- pub mod pub_api trong api/mod.rs được hiển thị dưới dạng mô-đun định tuyến gen::pub_api
- pub async fn signin trong api/auth.rs được hiển thị dưới dạng một giao diện trong nhóm đó.

Các tham số được tự động phân loại theo kiểu trong quá trình phân tích cú pháp:

- Các nguyên mẫu và handle của framework, bao gồm &Ctx, SetCookie, SetHeader, và StreamTx, không được bao gồm trong danh sách tham số phía trước.
- Các bộ trích xuất được khai báo thống nhất thông qua Ext, ví dụ: Ext(user): Ext<AuthUser>; các loại nghiệp vụ sử dụng đường dẫn đầy đủ, ví dụ: Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, được tự động trích xuất bởi ngữ cảnh phía máy chủ.
- Tất cả các tham số còn lại được ánh xạ thành các đối số gọi ở phía front-end theo thứ tự khai báo, với toàn bộ payload được truyền dưới dạng icode.

Ví dụ về hàm nghiệp vụ:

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

// Gọi đơn: bỏ tham số generic thứ hai khi không cần kiểu lỗi tùy chỉnh.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// Các bộ trích xuất tùy chỉnh và lỗi nghiệp vụ có kiểu mạnh.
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

// Giao diện write-head: được đánh dấu là true trong writes_head đã tạo khi chữ ký bao gồm SetCookie hoặc SetHeader
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // Trả về mã trạng thái CAPTCHA kèm payload thử thách tùy chọn.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // Lỗi nghiệp vụ được tự động chuyển thành khung lỗi có kiểu mạnh thông qua ?.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// Đẩy luồng phía máy chủ: liên tục phát các mục qua StreamTx.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // Khi client ngắt kết nối, send trả về lỗi; thoát ngay lập tức và giải phóng tác vụ phía upstream.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### Các bộ trích xuất và Caching nội bộ lô

Các cuộc gọi đồng thời trong cùng một lô chia sẻ ngữ cảnh yêu cầu Ctx. Khi bộ trích xuất tùy chỉnh triển khai Extract, nó được lưu vào bộ nhớ đệm theo TypeId trong ngữ cảnh cục bộ luồng của lô đó, ngăn các cuộc gọi con đồng thời truy vấn trùng lặp trạng thái đăng nhập hoặc cơ sở dữ liệu.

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
      // Hủy trực tiếp lời gọi con hiện tại bằng mã trạng thái của framework.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Rào chắn Write-Header và Thực thi Đồng thời

Các tiêu đề phản hồi HTTP phải được gửi trước khối thân đầu tiên; nếu không, máy chủ không thể phát Set-Cookie nữa.

Trình tạo mã tạo ra RpcHandler::writes_head(&self, func_id: u32) -> bool dựa trên chữ ký của các hàm nghiệp vụ; máy chủ chuyển đổi chế độ đầu ra tùy thuộc vào việc lô có chứa các lời gọi write-head hay không:

- Đối với lô thông thường không có giao diện write-head, middleware ngoài cùng flush tiêu đề phản hồi HTTP ngay sau khi ghi chúng; các lời gọi con thực thi đồng thời và ghi các khung trở lại theo thứ tự hoàn tất.
- Khi lô chứa các giao diện write-head, tất cả các lời gọi con vẫn được khởi chạy đồng thời, nhưng việc flush tiêu đề phản hồi HTTP được hoãn lại cho đến khi mọi lời gọi write-head hoàn tất; các khung từ các lời gọi thông thường hoàn tất sớm hơn được xếp vào bộ đệm bộ nhớ. Khi lời gọi write-head cuối cùng hoàn tất hoặc thoát sớm, các tiêu đề phản hồi được hợp nhất và gửi ngay lập tức, bộ đệm được xả, và việc xuất trực tiếp dòng dữ liệu tiếp tục.

### Định tuyến, Middleware và Khởi động

Định tuyến sử dụng cơ chế lắp ráp generic dựa trên chuỗi, hỗ trợ sự cùng tồn tại của các tuyến HTTP thông thường và các tuyến xử lý lô theo nhóm; tất cả các tuyến và middleware được đơn hình hóa tại thời điểm biên dịch mà không có chi phí dispatch động. Các lớp bao bọc từ trong ra ngoài theo thứ tự đăng ký; các lớp được đăng ký sau nằm ở phía ngoài và nhận yêu cầu trước.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // Nhóm công khai: gắn middleware Cookie định danh thiết bị
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // Nhóm xác thực: tùy chọn gắn middleware độc lập trước khi hợp nhất vào tuyến chính
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // Tuyến HTTP thông thường.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // Middleware ngoài dùng chung.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // Cookie thiết bị đa nguồn yêu cầu phải bật rõ ràng thông tin xác thực
        .with_credential(true)
        // Tiêu đề thử lại captcha yêu cầu phải cho phép rõ ràng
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

Thành phần hio_srv::Server cơ sở cung cấp các điểm vào rõ ràng cho trình điều khiển là Server::on(core, addr) và Server::with_listener(listener); khi tính năng h3 được bật, with_alt_svc và serve_h3(app, h3_cfg) cho phép phục vụ đồng thời HTTP/1.1, HTTP/2 và HTTP/3 trên cùng một cổng, chia sẻ chung một bộ định tuyến, middleware và cờ tắt.

### Middleware và Tiện ích Yêu cầu

Được chắt lọc từ [set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie) và [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip) thành middleware và bộ trích xuất cục bộ luồng. Cookie Thiết bị được cung cấp bởi `hio_api_cookie`, middleware HTTP đa dụng bởi `hio_srv_mw`, và thông tin xác thực captcha bởi `hio_api_captcha`:

- CookieI: sử dụng một cookie i duy nhất có giá trị gồm định danh thiết bị mười sáu byte cùng ngày phát hành cố định bốn ký tự; khi thiếu hoặc không hợp lệ, các byte ngẫu nhiên sẽ được tạo và gửi dưới dạng mã hóa base64url, với các thuộc tính HttpOnly, Secure, Path=/, Partitioned và thời hạn tối đa bốn trăm ngày.
- Tự động gia hạn: khi ngày phát hành vượt quá chu kỳ gia hạn mặc định ~12 ngày hoặc nằm ở tương lai, cùng một cookie i sẽ được phát hành lại với ngày phát hành đã cập nhật; không ghi tiêu đề phản hồi cho các yêu cầu trong chu kỳ. Các proxy biên sử dụng 22 ký tự đầu tiên làm khóa định tuyến ổn định.
- Chính sách miền: mặc định là CookieDomain::AUTO_TLD, trích xuất nhãn hậu tố công khai phía cuối từ Host của yêu cầu (có thể điều chỉnh qua with_tld_level); CookieDomain::fixed cho một miền cố định được chỉ định và CookieDomain::HOST_ONLY để giới hạn phạm vi trong Host hiện tại cũng được hỗ trợ.
- RealIp: các tiêu đề proxy mặc định không được tin cậy; sau khi gọi .trusted(), địa chỉ thực của máy khách sẽ được xác định theo thứ tự ưu tiên CF-Connecting-IP, X-Real-IP, X-Forwarded-For, và quay về địa chỉ kết nối peer khi không có tiêu đề nào khớp hoặc chế độ tin cậy chưa được bật.
- CaptchaToken: đọc thông tin xác thực captcha mã hóa base64url từ tiêu đề thử lại c và chèn vào ngữ cảnh để xác minh API.
- Cors: hỗ trợ CorsOrigin::Any, CorsOrigin::Echo và CorsOrigin::Fixed; tự động chặn các yêu cầu preflight OPTIONS và trả về 204; mặc định chỉ cho phép content-type, và tiêu đề captcha được thêm vào thông qua allow_header(hio_api_captcha::CAPTCHA_HEADER).
- BodyLimit: xác nhận giới hạn độ dài byte của nội dung yêu cầu ở giai đoạn middleware và trả về 413 Payload Too Large khi vượt quá.
- TraceLog: khi target log Info tương ứng được bật, ghi lại phương thức, đường dẫn, mã trạng thái, địa chỉ máy đối tác và thời lượng tính bằng microsecond của mỗi yêu cầu.

## Giao thức truyền dẫn và Mã trạng thái

### Cấu trúc khung yêu cầu và phản hồi

Phương thức yêu cầu được cố định là PUT; nội dung là một CallLi mã hóa icode duy nhất:

- id_li: danh sách các số thứ tự cuộc gọi; số thứ tự duy nhất trong cùng một lô.
- func_li: Danh sách chỉ số enum của các hàm
- arg_li: Danh sách các byte payload mã hóa icode cho các đối số tương ứng

Phản hồi trả về HTTP 200, sử dụng khung dựa trên độ dài tường minh trong HTTP/1.1 Transfer-Encoding: chunked hoặc luồng DATA của HTTP/2 và HTTP/3; quá trình phân tích độc lập với các ranh giới phân đoạn của lớp truyền dẫn:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

Trong cùng một lô, các call_id khác nhau được ghi lại theo thứ tự hoàn thành thực tế; một endpoint stream phía máy chủ phát ra nhiều khung StreamItem liên tiếp cho cùng một call_id, tiếp theo là khung StreamEnd hoặc khung lỗi. Khi call_id là 0, điều này chỉ ra một lỗi khung cấp lô như phân tích ngược thất bại, tràn số lượng hoặc vượt giới hạn kích thước.

### Định nghĩa Mã trạng thái

Biểu diễn cơ bản sử dụng u8 cho trạng thái của từng cuộc gọi; framework dành trước các ngữ nghĩa sau:

- Ok: Cuộc gọi đơn hướng thành công; payload là các byte icode của giá trị trả về
- StreamItem: Một mục dữ liệu stream đơn lẻ; payload là các byte icode của kiểu mục
- StreamEnd: Stream hoàn tất bình thường; payload rỗng
- Err: Lỗi cấp ứng dụng được trả về; payload là các byte icode của kiểu lỗi endpoint
- Captcha: Yêu cầu xác minh con người; payload là dữ liệu thử thách captcha tùy chọn
- NeedSignin: Chưa đăng nhập hoặc phiên đã hết hạn
- NoPermission: Không đủ quyền
- RateLimit: Vượt ngưỡng giới hạn tốc độ
- MissFunc: Chỉ số hàm không được tìm thấy hoặc đã bị ngừng sử dụng
- ArgsInvalid: thất bại khi phân tích nội dung yêu cầu, các đối số đầu vào hoặc tiêu đề yêu cầu captcha.
- BatchLimit: Số lượng cuộc gọi hoặc kích thước payload mỗi lô vượt quá giới hạn
- Internal: Lỗi nội bộ máy chủ không mong đợi
- MiddlewareErr: Middleware từ chối hoặc thực thi thất bại

### Cơ chế thử lại Captcha

Khi nhiều lệnh gọi con đồng thời kích hoạt Captcha cùng lúc, giao diện người dùng không hợp nhất các thông báo captcha; thay vào đó, nó gọi độc lập hàm captcha bất đồng bộ do người dùng đăng ký cho mỗi call_id, sau đó gửi lại một yêu cầu PUT duy nhất mang theo thông tin xác thực base64url trong tiêu đề yêu cầu HTTP `c` trực tiếp đến máy chủ.

## Tạo mã và tiến hóa tăng dần

### Quét và các đối số CLI

Công cụ CLI phân tích các đối số thông qua clap_args và quét các mô-đun cũng như hàm công khai trong thư mục nguồn được chỉ định:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- Đối số vị trí: đường dẫn đến thư mục nguồn API Rust (chứa mod.rs hoặc lib.rs).
- --rs: Thư mục đầu ra cho các enum Rust, liên kết tuyến đường và bộ điều phối được tạo
- --js: Thư mục đầu ra cho các bộ mã hóa phía trước, hàm điểm cuối và khai báo kiểu được tạo
- --runtime: Đường dẫn nhập cho runtime phía trước trong mã được tạo; mặc định là ./_.js
- --icode-pkg: Tên gói nhập cho runtime cơ sở icode trong mã được tạo; mặc định là @i18n.site/icode.
- --bigint-type: Ánh xạ một bí danh kiểu được chỉ định đến bộ mã hóa BigInt (u64n hoặc i64n); hỗ trợ các giá trị phân tách bằng dấu phẩy hoặc các cờ lặp lại.

### Tạo enum ổn định tăng dần và cấu trúc đối số

Mỗi lần quét trước tiên đọc các tệp đã tạo hiện có và căn chỉnh số thứ tự theo tên đầy đủ của hàm; các hàm mới nhận số thứ tự tiếp theo, các hàm bị xóa giữ lại số của chúng dưới dạng chú thích giữ chỗ không bao giờ được tái sử dụng, và một hàm được khôi phục có cùng tên sẽ tiếp tục sử dụng số ban đầu của nó, đảm bảo khả năng tương thích giao thức giữa các phiên bản trong quá trình phát hành xám và khởi động lại nóng:

```rust
// KHÔNG CHỈNH SỬA , TẠO BỞI hio_api_gen

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

Đối với các đối số của hàm nghiệp vụ (không bao gồm các tham số framework), các quy tắc sau được áp dụng tự động:

- Không có đối số nghiệp vụ nào: gửi trực tiếp một tải trọng trống; không có cấu trúc nào được tạo.
- Một đối số nghiệp vụ duy nhất đã là một cấu trúc tùy chỉnh: tái sử dụng trực tiếp cấu trúc đó.
- Các tham số đầu vào đơn lẻ dạng vô hướng, container hoặc enum, cũng như các hàm có nhiều tham số, sẽ tự động tổng hợp một cấu trúc đầu vào ẩn trong tệp được tạo để mang theo các chú thích phụ thuộc siêu dữ liệu icode ở phía sau, giúp dễ dàng thêm các tham số tùy chọn ở cuối sau này mà không làm hỏng khả năng tương thích với các máy khách cũ.
- Nếu một hàm nghiệp vụ nhận đối số dạng &str hoặc &[u8], struct đối số được sinh ra sẽ tự động mang các tham số lifetime và mượn từ vùng đệm request với giải mã zero-copy; các tham số Option liên tiếp ở cuối sẽ được tự động chú thích bằng marker giá trị mặc định icode.

### Theo dõi và kiểm tra tính tiếp cận của kiểu dữ liệu

Bộ quét bắt đầu từ các kiểu interface gốc được công bố bởi mỗi route và truy theo chiều xuống qua đối số, giá trị trả về, phần tử StreamTx và lỗi nghiệp vụ để theo dõi các struct tùy chỉnh, enum và alias kiểu được tham chiếu xuyên suốt các module và workspace:

- Chỉ các kiểu thực sự tiếp cận được từ interface mới được sinh ra; các cấu trúc dữ liệu nội bộ riêng tư không bị phơi bày cho phía frontend.
- Các struct generic được monomorphize theo đối số kiểu của interface; các alias kiểu được giải quyết một cách minh bạch.
- Thuộc tính skip và const default ở cấp trường được đồng bộ hóa; nếu một giá trị mặc định chứa biểu thức phức tạp không thể đánh giá ở phía tĩnh, một lỗi ở thời điểm quét sẽ được báo cáo.
- Đối với các kiểu số nguyên yêu cầu đầy đủ độ chính xác sáu mươi bốn bit, cờ --bigint-type ánh xạ một alias được chỉ định sang codec BigInt để tránh mất độ chính xác do float double-precision của trình duyệt.
- Nếu một kiểu tùy chỉnh tiếp cận được thiếu derive Encode hoặc Decode của icode, giai đoạn quét sẽ báo lỗi kèm đường dẫn file chính xác.

### Cấu trúc artifact JS và truyền xuyên chú thích

Theo phong cách biên dịch tĩnh của [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js), việc sinh mã phía frontend được triển khai bằng Rust thuần, không phụ thuộc vào runtime Node hay Bun của máy chủ:

- Các struct và tuple giữ nguyên biểu diễn mảng vị trí gọn; tại thời điểm biên dịch, các combinator native được sử dụng lặp lại sẽ được trích xuất vào _e.js và _d.js dùng chung; các kiểu có chữ ký wire giống nhau được tự động re-export để tái sử dụng, cho phép bundler thực hiện tree-shaking theo nhu cầu.
- Một object hằng số chỉ mục trường được sinh ra đồng bộ với mỗi struct, hỗ trợ cả array destructuring và truy cập trường theo tên thông qua hằng số chỉ mục, với chi phí bọc object bằng zero.
- Các enum không có payload tạo ra các object hằng số integer có tên; các enum mang payload tạo ra các union tuple phân biệt; các enum và struct lỗi nghiệp vụ được tự động ràng buộc với bộ giải mã lỗi của cuộc gọi tương ứng.
- Mỗi file interface import các nguyên thủy gọi cơ bản từ ./_.js, tự động ràng buộc ID hàm, bộ mã hóa đầu vào, bộ giải mã đầu ra và bộ giải mã lỗi.
- Nó cũng đồng thời tạo ra các tệp khai báo .d.ts hoàn chỉnh, sử dụng các tuple có tên của TypeScript để bảo toàn tất cả tên trường, kiểu hằng số chỉ số trường và định nghĩa biến thể enum.
- Trích xuất các chú thích tài liệu từ mã nguồn Rust và tự động truyền chúng đến các hàm, tham số, struct, trường và biến thể enum trong các tệp .js và .d.ts được tạo ra.

## Trải nghiệm người dùng phía frontend

### Cấu hình runtime

Runtime phía frontend ./_.js xuất ra State, StatusError và các hook cấu hình môi trường sau:

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// Thiết lập địa chỉ cơ sở của API hoặc tiền tố route
setBase('/api')

// Tùy chọn: điều chỉnh giới hạn batch (mặc định: tối đa 64 mục và 256 KiB mỗi batch).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// Đăng ký logic popup CAPTCHA bất đồng bộ; mỗi lần kích hoạt sẽ gọi riêng biệt mà không hợp nhất
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// Đăng ký một hook mã trạng thái toàn cục; giá trị trả về có thể được dùng để hủy đăng ký.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### Các lệnh gọi nghiệp vụ và batching tự động

Các hàm frontend được tạo ra hoạt động giống hệt như các hàm async thông thường; runtime duy trì một hàng đợi chờ xử lý cho mỗi route và hỗ trợ truyền signal và headers thông qua một tham số tùy chọn ở cuối:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// Các lệnh gọi đến cùng một route trong cùng một vòng lặp sự kiện sẽ tự động được hợp nhất thành một lệnh PUT duy nhất thông qua microtask
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// Các trường có thể được truy cập thông qua destructuring hoặc các hằng số chỉ số struct, không có đối tượng bao bọc bổ sung
const [uid, name] = user
console.log(uid, name, user[User.name])

// Các lỗi nghiệp vụ được định kiểu mạnh sẽ tự động được giải mã rồi ném ra
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('Mật khẩu không chính xác')
  }
}

// Streaming từ phía máy chủ trả về một AsyncIterable và hỗ trợ hủy bỏ chủ động thông qua AbortSignal
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

Các quy tắc batching và gửi trực tiếp:

- Các lệnh gọi unary trên cùng một route sẽ được đưa vào hàng đợi, và một microtask được lên lịch cho mục đầu tiên để đẩy hàng đợi theo lô; khi số lượng mục trong hàng đợi hoặc số byte đã mã hóa đạt đến giới hạn, batch sẽ được gửi ngay lập tức.
- Các lệnh gọi thử lại mang tiêu đề captcha c, các tải trọng quá khổ vượt ngưỡng byte của lô đơn và các lệnh gọi truyền phát phía máy chủ sẽ tự động bỏ qua hàng đợi lô và phát các yêu cầu PUT độc lập, ngăn chặn việc hủy một yêu cầu truyền phát ở phía giao diện vô tình làm gián đoạn các lệnh gọi ngắn trong cùng một lô.

## Bộ nhớ đệm chứng chỉ động

Đối với các kịch bản TLS và QUIC đa miền, cung cấp một hợp đồng tải chứng chỉ và một bộ nhớ đệm không khóa đơn nhân:

- Thích ứng lưu trữ tách rời: hio_cert_trait::CertLoader không yêu cầu ràng buộc Send, do đó lớp bên dưới có thể trực tiếp giữ một nhóm kết nối cục bộ luồng; load chấp nhận SNI tùy chọn (trả về CertScope::Default khi không có SNI) và hỗ trợ phạm vi Exact và Wildcard.
- Hợp nhất và loại bỏ đồng thời: hio_cert::CertStore được chia sẻ qua Rc theo từng nhân; các lần tải lạnh đồng thời cho cùng một miền được hợp nhất thành một lượt lấy dữ liệu thượng nguồn duy nhất với kiểm soát thời gian chờ; hỗ trợ chính sách loại bỏ S3-FIFO và LRU, bộ nhớ đệm tiêu cực cho kết quả trống và lỗi, cũng như dọn dẹp định kỳ ở nền.
- Xóa an toàn khi hết hạn: khi phát hiện chứng chỉ đã hết hạn, một ExpiredCert chứa dấu vân tay SHA-256 của chứng chỉ lá sẽ được truyền đến CertLoader::remove, ngăn chặn việc vô tình xóa chứng chỉ mới được cấp trong quá trình gia hạn đồng thời.
- Tái sử dụng đa giao thức: cùng một CertStore tạo và lưu vào bộ nhớ đệm các cấu hình máy chủ TCP và QUIC thông qua resolve_tcp và resolve_quic theo danh sách ALPN đã cấu hình, đồng thời triển khai giao diện SniResolve để tích hợp trực tiếp với quá trình bắt tay TLS.

## Ngắt hoạt động mượt mà và khởi động lại không gián đoạn

### Tín hiệu ngắt hoạt động và rút dần kết nối

Máy chủ giám sát các tín hiệu ngắt và kết thúc thông qua hio_signal::ShutdownFlag (Server::with_shutdown_flag hoặc giao diện phụ Server::with_ctrl_c):

- Ngay khi nhận tín hiệu, dừng chấp nhận kết nối mới, đánh thức và đóng các kết nối dài hạn đang nhàn rỗi; đồng thời gửi khung GOAWAY đến các kết nối HTTP/2 và HTTP/3 đang hoạt động để thông báo cho client chuyển đổi.
- Đợi các yêu cầu đang xử lý và luồng đang hoạt động hoàn tất tự nhiên trong khoảng thời gian drain_timeout, sau đó thu hồi các kết nối còn lại một cách mượt mà và kết thúc tiến trình khi hết thời gian chờ.

### Khởi động lại nóng trên Linux và tích hợp systemd

Hướng đến kiến trúc vòng lặp sự kiện độc lập theo từng nhân trên Linux, hio_restart và hio_quic_dcid phối hợp với nhau để đạt được khởi động lại nóng không mất gói tin:

- Chia tách lưu lượng ở cấp độ Kernel và di chuyển TCP: mỗi lõi worker lắng nghe trên cổng thông qua SO_REUSEPORT; trên Linux, KernelRouter tạo một bản đồ dùng chung và gắn một BpfProg (BPF_PROG_TYPE_SK_REUSEPORT). Khi phiên bản mới đã sẵn sàng, thế hệ active_gen được chuyển đổi để định tuyến các kết nối mới đến tiến trình mới, trong khi net.ipv4.tcp_migrate_req di chuyển các kết nối bắt tay chưa được accept thu nhận.
- Định tuyến QUIC dựa trên DCID: máy chủ QUIC mã hóa phiên bản magic, số thế hệ và ID lõi worker vào định danh kết nối đích DcidRoute. Trong khoảng thời gian nâng cấp, chương trình eBPF định tuyến các gói bắt tay có tiêu đề dài đến thế hệ mới và các gói dữ liệu có tiêu đề ngắn mang thế hệ cũ quay trở lại lõi tương ứng của tiến trình cũ, vốn hợp tác bằng cách phát HTTP/3 GOAWAY để hướng dẫn client di chuyển.
- Lưu trình phối hợp systemd: đơn vị dịch vụ sử dụng chế độ Type=notify; SdNotify báo cáo các trạng thái Ready, Reloading và Stopping cho systemd, và chuyển giao file descriptor của bản đồ BPF thông qua Unix domain socket trước khi thông báo cho phiên bản cũ bắt đầu rút lui.
- Phương án dự phòng trên máy phát triển và môi trường bị hạn chế: trên macOS hoặc trong các môi trường thiếu đặc quyền CAP_BPF / CAP_NET_ADMIN, hệ thống tự động hạ cấp xuống việc chuyển giao file descriptor lắng nghe thông qua Unix domain socket SCM_RIGHTS (handoff_listener) và hoàn tất rút lui kết nối kết hợp với GOAWAY.

## Xây dựng Không gian làm việc này

Các crate phụ thuộc vào runtime thông qua yêu cầu `path` đi kèm với `version` trên registry, do đó phải có một bản checkout của [hio](https://atomgit.com/net3/hio) nằm cạnh kho lưu trữ này. `cargo publish` sẽ loại bỏ đường dẫn và giữ lại yêu cầu phiên bản, vì vậy bố cục cục bộ không làm thay đổi bản phát hành.
