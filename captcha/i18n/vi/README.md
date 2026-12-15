[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![Tiếng Anh](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![Tiếng Trung giản thể](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

Bộ trích xuất thông tin xác thực thử lại captcha cho [hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core).

Sau khi một lệnh gọi trả về trạng thái captcha, trình duyệt sẽ thử lại bằng thông tin xác thực xác minh trong tiêu đề `c`. Bộ trích xuất giải mã tiêu đề đó thành một `CaptchaToken`, nhờ đó nhân RPC không cần nhận biết về trường nghiệp vụ này.

## Các tính năng cốt lõi

- Giải mã tiêu đề `c` dưới dạng base64url không có phần đệm, đồng thời từ chối các ký tự đệm, ký tự không hợp lệ và các bit cuối khác không.
- Khi tiêu đề không có mặt, việc trích xuất sẽ trả về một dấu hiệu không có giá trị; khi tiêu đề có mặt nhưng trống hoặc bị định dạng sai, nó sẽ trả về `State::ArgsInvalid` — hai trường hợp này có thể phân biệt được.
- `require` trả về `State::Captcha` khi không có thông tin xác thực; lỗi trạng thái này có thể được chuyển đổi thành bất kỳ kết quả nghiệp vụ nào thông qua `?`.
- `CAPTCHA_HEADER` cung cấp tên tiêu đề để sử dụng với `allow_header` của CORS và trong các bài kiểm tra.

## Cách sử dụng

Các ví dụ dưới đây tương ứng với `examples/captcha.rs`.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// Trình điều phối demo
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// Hàm nghiệp vụ: chuyển tiếp thông tin xác thực qua `?`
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

Trình điều phối được tạo ra sẽ chuyển thông tin xác thực đến hàm nghiệp vụ thông qua `Ext<CaptchaToken>`:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

Khi gắn `hio_srv_mw::Cors`, hãy dùng `.allow_header(hio_api_captcha::CAPTCHA_HEADER)` để cho phép header của yêu cầu thử lại.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, và `require`; triển khai `Extract`.
- `CAPTCHA_HEADER`: tên header của yêu cầu.
