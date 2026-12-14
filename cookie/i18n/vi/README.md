[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Tiếng Anh](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![Tiếng Trung giản thể](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

Middleware Cookie thiết bị và bộ trích xuất `DeviceId` của [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Thiết bị có thể nhận được một danh tính ngẫu nhiên ổn định ngay cả khi chưa đăng nhập. Middleware phân tích danh tính trước khi định tuyến, phát hành lại khi ngày phát hành đã vượt quá khoảng thời gian gia hạn, và ghi kết quả vào thuộc tính yêu cầu để bộ trích xuất đọc.

## Các tính năng cốt lõi

- Chỉ sử dụng một Cookie `i`, có giá trị là mã base64url không đệm của định danh 16 byte, theo sau là 3 byte ngày phát hành, không có ký tự phân tách. Giá trị luôn cố định 26 ký tự, tiền tố định danh được giữ nguyên khi gia hạn, nhờ đó proxy biên có thể gắn một thiết bị vào cùng một backend.
- Nếu định danh thiếu hoặc không hợp lệ, sẽ được thay thế bằng byte ngẫu nhiên. Nếu ngày phát hành thiếu hoặc bị hỏng, định danh vẫn được giữ lại và chỉ kích hoạt phát hành lại; lỗi hỏng ở phần đuôi không làm mất danh tính.
- Cookie có thời hạn 400 ngày, kèm theo `HttpOnly`, `Secure`, `Path=/` và `Partitioned`. Trong khoảng thời gian gia hạn, cookie được tái sử dụng mà không ghi vào header phản hồi.
- Chính sách tên miền hỗ trợ tên miền chính tự động, tên miền cố định đã được xác minh và chỉ host.
- `DeviceId` triển khai `hio_api_core::Extract`, đọc định danh và các cờ thông qua `Ctx::attr`; khi middleware chưa được gắn, nó sẽ tạo danh tính mới và không tin cậy Cookie từ phía client.

## Cách sử dụng

Ví dụ dưới đây tương ứng với `examples/cookie.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Trình phân phối minh họa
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

Trình phân phối được tạo ra sẽ truyền giá trị đến hàm nghiệp vụ thông qua `Ext<DeviceId>`, trong đó `Ext` sẽ giải tham chiếu đến bộ trích xuất:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## Giao diện

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec` và `with_tld_level`; triển khai `hio_srv::Layer`.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY` và `fixed`; trả về `CookieErr::BadDomain` nếu tên không hợp lệ.
- `CookieErr`: Tên hoặc tên miền không hợp lệ, hoặc số lượng nhãn của tên miền chính tự động nhỏ hơn 2.
- `DeviceId`: `bin`, `as_b64`, `is_new` và `is_renew`; triển khai `Extract`.
- `DEVICE_ID_LEN`: Độ dài byte của định danh gốc.
