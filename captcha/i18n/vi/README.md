[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![English](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Tiếng Trung giản thể](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Bộ trích xuất thông tin xác thực thử lại captcha của [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Sau khi lệnh gọi trả về trạng thái captcha, trình duyệt đặt thông tin xác thực xác minh vào tiêu đề `c` để thử lại. Bộ trích xuất giải mã tiêu đề này thành `CaptchaToken`, nhân RPC không cần hiểu trường nghiệp vụ này.

## Đặc điểm cốt lõi

- Giải mã tiêu đề `c` theo base64url không có phần đệm, từ chối phần đệm, ký tự khác biệt và các bit cuối khác không.
- Khi thiếu tiêu đề này, bộ trích xuất trả về một token rỗng; nếu tiêu đề tồn tại nhưng rỗng hoặc không hợp lệ, trả về `State::ArgsInvalid`, hai trường hợp này có thể phân biệt được.
- `require` trả về `State::Captcha` khi không có thông tin xác thực, lỗi trạng thái này có thể được chuyển đổi sang bất kỳ kết quả nghiệp vụ nào bằng `?`.
- `CAPTCHA_HEADER` cung cấp tên tiêu đề, thuận tiện cho `allow_header` của CORS và sử dụng trong kiểm thử.

## Cách sử dụng

Các ví dụ sau đây tương ứng với `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Trình phân phối minh họa
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Hàm nghiệp vụ: truyền thông tin xác thực qua bằng `?`
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  Ok(token.require()?.to_vec())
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

Trình phân phối được tạo ra giao thông tin xác thực cho hàm nghiệp vụ dưới dạng `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Khi gắn `hio_srv_mw::Cors`, hãy dùng `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` để cho phép tiêu đề yêu cầu thử lại.

## Giao diện

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` và `require`; triển khai `Extract`.
- `CAPTCHA_HEADER`: Tên tiêu đề yêu cầu.
