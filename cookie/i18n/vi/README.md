[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Tiếng Anh](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Tiếng Trung giản thể](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware cookie thiết bị và bộ trích xuất `DeviceId` cho [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Một thiết bị có được danh tính ngẫu nhiên ổn định ngay cả khi chưa đăng nhập. Middleware phân giải danh tính trước khi định tuyến, cấp lại khi ngày cấp phát vượt quá khoảng thời gian gia hạn, và ghi kết quả vào thuộc tính yêu cầu để bộ trích xuất đọc.

## Các tính năng cốt lõi

- Một cookie `i` duy nhất được sử dụng, với giá trị là mã hóa base64url không đệm của định danh 16 byte theo sau là ngày cấp phát 3 byte, không có ký tự phân cách. Giá trị luôn dài 26 ký tự; tiền tố định danh không thay đổi khi gia hạn, cho phép các proxy biên gắn thiết bị với cùng một backend.
- Định danh bị thiếu hoặc không hợp lệ sẽ được thay bằng các byte ngẫu nhiên. Ngày cấp phát bị thiếu hoặc bị hỏng sẽ giữ nguyên định danh và chỉ kích hoạt việc cấp lại; lỗi hỏng ở phần đuôi không làm mất danh tính.
- Cookie có thời hạn 400 ngày với các thuộc tính `HttpOnly`, `Secure`, `Path=/` và `Partitioned`. Trong khoảng thời gian gia hạn, cookie được tái sử dụng mà không ghi tiêu đề phản hồi.
- Chính sách miền hỗ trợ eTLD+1 tự động, miền cố định đã xác thực và chỉ host.
- `DeviceId` triển khai `hio_api_core::Extract`, đọc định danh và các cờ thông qua `Ctx::attr`; khi middleware chưa được gắn, một danh tính mới sẽ được tạo và các cookie do client cung cấp sẽ không được tin cậy.

## Sử dụng

Ví dụ sau tương ứng với `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Trình điều phối demo
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    match ctx.extract::<DeviceId>().await {
      Ok(device) => {
        let _ = tx.ok(&device.as_b64()).await;
      }
      Err(err) => {
        let _ = tx.send_state(err.0, err.1).await;
      }
    }
  }
}

fn main() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new()
      .put("/rpc", RpcService::new(Api))
      .layer(CookieI::new().with_domain(CookieDomain::AUTO_TLD));
    Server::on(current_net_core(), "127.0.0.1:8080")?
      .serve(app)
      .await
  })
}
```

Bộ điều phối được tạo sẽ truyền giá trị đến hàm nghiệp vụ thông qua `Ext<DeviceId>`; `Ext` được giải tham chiếu thành bộ trích xuất:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, và `with_tld_level`; triển khai `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, và `fixed`; trả về `CookieErr::BadDomain` khi tên không hợp lệ.
- `CookieErr`: được ném ra khi tên hoặc miền không hợp lệ, hoặc eTLD+1 tự động có ít hơn 2 nhãn.
- `DeviceId`: `bin`, `as_b64`, `is_new`, và `is_renew`; triển khai `Extract`.
- `DEVICE_ID_LEN`: độ dài byte của định danh thô.
