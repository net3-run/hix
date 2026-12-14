# hio_api_core

Dựa trên thời gian chạy đơn nhân hio và nhân RPC xử lý theo lô dạng luồng của [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), được xây dựng trên [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Một yêu cầu PUT duy nhất mang theo một lô các lệnh gọi được mã hóa bằng icode. Phía máy chủ thực thi đồng thời tất cả các lệnh gọi con trên nhân đã chấp nhận kết nối, và ghi kết quả vào luồng phản hồi được phân khung rõ ràng theo thứ tự hoàn tất; một lệnh gọi đơn lẻ cũng có thể liên tục đẩy dữ liệu. Khi trong lô có lệnh gọi ghi tiêu đề phản hồi, tiêu đề phản hồi sẽ được gửi đồng loạt sau khi lệnh gọi ghi tiêu đề cuối cùng kết thúc.

## Các đặc điểm cốt lõi

- Thân yêu cầu là `CallLi`, danh sách song song lần lượt cung cấp số thứ tự lệnh gọi, mã hàm và tham số đầu vào được mã hóa bằng icode. Khi giải mã, hệ thống kiểm tra độ dài phải khớp, số thứ tự lệnh gọi khác 0 và không trùng lặp, cùng giới hạn số lượng lô và số byte; thân yêu cầu vượt giới hạn sẽ bị từ chối trước khi giải mã dạng cột cấp phát bộ nhớ.
- Luồng phản hồi sử dụng khung rõ ràng `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` bên trong phân đoạn HTTP; số thứ tự lệnh gọi bắt đầu từ 1, còn 0 được dành riêng cho lỗi giao thức cấp lô. Việc phân tích không phụ thuộc vào ranh giới phân mảnh của lớp truyền tải; số nguyên biến độ dài sử dụng LEB128 cô đọng, các mã hóa không tối giản như vượt quá độ rộng số nguyên hoặc sử dụng byte dư thừa đều bị từ chối dưới dạng lỗi giao thức.
- Việc phân tích khung trực tiếp mượn bộ đệm phản hồi mà không sao chép vùng dữ liệu, bên gọi có thể đọc từng khung theo thứ tự đến; khi giải mã thất bại, con trỏ của bên gọi không bị di chuyển.
- Các mã trạng thái bao gồm thành công, mục luồng, kết thúc luồng, lỗi nghiệp vụ, mã xác minh, chưa đăng nhập, không có quyền, giới hạn tốc độ, hàm không tồn tại, tham số đầu vào sai, lô vượt giới hạn, lỗi nội bộ và lỗi middleware.
- Mô hình lỗi phân biệt giữa trạng thái framework và lỗi nghiệp vụ có kiểu mạnh; lỗi nghiệp vụ có thể tự động chuyển đổi bằng `?`, mã trạng thái có thể trả về trực tiếp hoặc đi kèm vùng dữ liệu đã mã hóa, trạng thái trả về từ bộ trích xuất cũng có thể chuyển đổi sang bất kỳ loại lỗi nghiệp vụ nào.
- Các lệnh gọi con đồng thời trong cùng một lô chia sẻ ngữ cảnh yêu cầu. Bộ trích xuất tùy chỉnh được lưu vào bộ nhớ đệm theo kiểu; khi nhiều lệnh gọi con cùng trích xuất một kiểu, chỉ thực hiện `from_ctx` một lần, các lệnh gọi còn lại chờ và tái sử dụng kết quả; trường hợp thất bại cũng được tái sử dụng, khi tác vụ trích xuất bị hủy, các bên đang chờ sẽ nhận được lỗi thay vì bị treo vĩnh viễn.
- `Ctx::attr` cung cấp các thuộc tính yêu cầu được gắn bởi middleware, các triển khai `Extract` bên ngoài có thể đọc thuộc tính dựa vào đó mà nhân không cần biết bất kỳ trường nghiệp vụ nào. Cookie thiết bị, mã xác minh và IP máy khách đáng tin cậy lần lượt nằm trong [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) và [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Rào cản ghi tiêu đề được đánh dấu bằng chữ ký tại thời điểm biên dịch: khi lô không chứa lệnh gọi ghi tiêu đề, tiêu đề phản hồi được gửi ngay lập tức; khi có lệnh gọi ghi tiêu đề, tất cả các lệnh gọi con được thực thi đồng thời trước, các khung kết quả của lệnh gọi thông thường được tạm lưu, và khi lệnh gọi ghi tiêu đề cuối cùng kết thúc, tiêu đề phản hồi được hợp nhất và phát đi một lần. Rào cản được xử lý bởi `Drop` của bên gửi lệnh gọi, ngay cả khi lệnh gọi ghi tiêu đề bị panic hoặc bị hủy, tiêu đề phản hồi vẫn được phát đi.
- Lệnh gọi được đóng sau khung kết thúc, các lần gửi lặp lại sau đó sẽ bị bỏ qua.
- Giao diện luồng phía máy chủ liên tục gửi các mục thông qua `StreamTx`; khi máy khách ngắt kết nối khiến kênh bên dưới bị đóng, lệnh gửi sẽ trả về lỗi ngay lập tức, cho phép tác vụ nghiệp vụ thoát ra.
- Tất cả các trạng thái đều sử dụng `Rc`, `Cell` và `RefCell`, không đưa vào khóa đa nhân, thao tác nguyên tử hay future được đóng gói.

## Sử dụng

Ví dụ sau đây tương ứng với `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Trình bày bộ phân phối
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, func_id: u32) -> bool {
    func_id == 2
  }

  async fn call(
    &self,
    ctx: Rc<Ctx>,
    func_id: u32,
    _call_id: u32,
    arg: Vec<u8>,
    tx: FrameTx,
  ) {
    match func_id {
      1 => {
        let _ = tx.reply(echo(&arg)).await;
      }
      2 => {
        SetCookie::new(Rc::clone(&ctx)).set_max("sid", "token");
        let _ = tx.ok(&"signed in").await;
      }
      3 => {
        let stream = tx.stream_tx::<u32>();
        for item in [1, 2, 3] {
          if stream.send(&item).await.is_err() {
            return;
          }
        }
        let _ = tx.reply_stream::<()>(Ok(())).await;
      }
      4 => {
        let _ = tx.reply(profile(&ctx).await).await;
      }
      _ => {
        let _ = tx.send_status(State::MissFunc).await;
      }
    }
  }
}

// Mỗi lô trích xuất người dùng đã đăng nhập một lần
struct AuthUser {
  name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let Some(name) = ctx.header("x-user") else {
      return Err(State::NeedSignin.into());
    };
    Ok(Self {
      name: name.to_owned(),
    })
  }
}

// Trình bày lỗi nghiệp vụ
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Hàm nghiệp vụ: `?` truyền trạng thái của bộ trích xuất sang `Result<_, BizErr>`
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// Echo lại một tham số UTF-8
fn echo(arg: &[u8]) -> Result<String> {
  Ok(from_utf8(arg).unwrap_or_default().to_owned())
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

`Extract::from_ctx` trả về `Result` của crate, còn `Ctx::extract` trả về `StatusErr`; hai chỗ chuyển đổi này cho phép hàm nghiệp vụ dù trả về `Result<T>` hay `Result<T, BizErr>` đều có thể trực tiếp dùng `?` để truyền đi.

## Giao diện

- `RpcHandler`: `writes_head` và `call`, được triển khai bởi mã được tạo ra để phân phối cho từng nhóm hàm.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; triển khai `Handler`, có thể gắn trực tiếp vào `Router::put` và tiếp tục chồng thêm các lớp middleware.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` và `Ext`: hợp đồng cho bộ trích xuất tùy chỉnh và kiểu bao bọc cho các hàm nghiệp vụ.
- `SetHeader`: thêm tiêu đề phản hồi và ghi đè mã trạng thái. `SetCookie`: thêm Cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, gửi khung `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: mã trạng thái, vùng chứa lỗi, trạng thái bộ trích xuất và các bí danh kết quả.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` và `decode_frame_li`: mã hóa và giải mã khung phản hồi, trong đó `FrameRef` mượn bộ đệm nguồn mà không sao chép.
- `CallLi` và `RpcCfg`: lô yêu cầu cùng các giới hạn về số lượng, độ dài và thân yêu cầu gốc.
