# hio_api_core

Được xây dựng trên nền runtime đơn nhân hio và nhân RPC batch truyền phát từ [icode](https://atomgit.com/i18n-site/rs/tree/main/icode), đặt trên [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv).

Một yêu cầu PUT duy nhất mang theo một batch các lệnh gọi được mã hóa bằng icode. Máy chủ đồng thời thực thi tất cả các lệnh gọi con trên nhân đã chấp nhận kết nối và ghi kết quả vào một luồng phản hồi được định khung rõ ràng theo thứ tự hoàn tất; các lệnh gọi riêng lẻ cũng có thể liên tục đẩy dữ liệu. Khi batch chứa các lệnh gọi ghi tiêu đề phản hồi, các tiêu đề này được giữ lại cho đến khi lệnh gọi ghi tiêu đề cuối cùng kết thúc, sau đó mới gửi đi cùng lúc.

## Các tính năng chính

- Cơ thể yêu cầu là `CallLi`; các danh sách song song tương ứng cung cấp số thứ tự lệnh gọi, ID hàm và các đối số đầu vào được mã hóa bằng icode; trong quá trình giải mã, cần xác thực rằng độ dài của chúng khớp nhau, số thứ tự lệnh gọi khác không và duy nhất, đồng thời tuân thủ số lượng batch và giới hạn byte; cơ thể yêu cầu vượt quá giới hạn sẽ bị từ chối trước khi giải mã dạng cột cấp phát bộ nhớ.
- Luồng phản hồi sử dụng định khung rõ ràng bên trong thân chunked của HTTP: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`; số thứ tự lệnh gọi bắt đầu từ 1, với 0 dành riêng cho lỗi giao thức ở cấp độ batch; việc phân tích không phụ thuộc vào ranh giới gói tin của lớp truyền tải; các số nguyên độ dài biến đổi sử dụng LEB128 cô đọng, và các cách mã hóa không tối thiểu vượt quá độ rộng số nguyên hoặc dùng byte dư thừa sẽ bị từ chối dưới dạng lỗi giao thức.
- Việc phân tích khung sử dụng trực tiếp bộ đệm phản hồi mà không sao chép payload, cho phép bên gọi đọc các khung theo thứ tự đến. Khi giải mã thất bại, con trỏ của bên gọi không được di chuyển tới.
- Các mã trạng thái bao gồm thành công, bắt đầu truyền phát, kết thúc truyền phát, lỗi nghiệp vụ, mã xác minh, chưa xác thực, không được ủy quyền, bị giới hạn tốc độ, không tìm thấy hàm, đầu vào không hợp lệ, vượt quá giới hạn batch, lỗi nội bộ và lỗi middleware.
- Mô hình lỗi phân biệt giữa trạng thái của framework và các lỗi nghiệp vụ có kiểu mạnh. Lỗi nghiệp vụ có thể được tự động chuyển đổi bằng `?`; các mã trạng thái có thể được trả về trực tiếp hoặc mang theo một payload được mã hóa. Trạng thái do các bộ trích xuất trả về cũng có thể được chuyển đổi thành bất kỳ loại lỗi nghiệp vụ nào.
- Các lệnh gọi con đồng thời trong cùng một lô chia sẻ ngữ cảnh yêu cầu. Các bộ trích xuất tùy chỉnh được lưu vào bộ nhớ đệm theo loại: khi nhiều lệnh gọi con trích xuất cùng một loại đồng thời, `from_ctx` chỉ chạy một lần và các lệnh gọi còn lại chờ để tái sử dụng kết quả. Lỗi cũng được chia sẻ tương tự; nếu tác vụ trích xuất bị hủy, các lệnh chờ sẽ nhận được lỗi thay vì treo vô thời hạn.
- `Ctx::attr` cung cấp các thuộc tính yêu cầu được gắn bởi middleware, nhờ đó các triển khai `Extract` bên ngoài có thể đọc chúng mà không cần biết về bất kỳ trường nghiệp vụ nào. Cookie thiết bị, mã xác minh và IP máy khách đáng tin cậy lần lượt được cung cấp bởi [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha) và [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw).
- Rào cản ghi tiêu đề được đánh dấu tại thời điểm biên dịch thông qua chữ ký: nếu lô không chứa lệnh gọi nào ghi tiêu đề, tiêu đề phản hồi sẽ được gửi ngay lập tức. Nếu có, tất cả các lệnh gọi con trước tiên được thực thi đồng thời, các khung kết quả từ các lệnh gọi thông thường được giữ lại, và khi lệnh gọi ghi tiêu đề cuối cùng hoàn tất, các tiêu đề được hợp nhất và phát hành trong một lần. Rào cản này được giải quyết khi đối tượng gửi lệnh gọi bị `Drop`, do đó tiêu đề vẫn được phát hành ngay cả khi một lệnh gọi ghi tiêu đề bị panic hoặc bị hủy.
- Một lệnh gọi được đóng sau khung kết thúc của nó; các lần gửi trùng lặp sau đó sẽ bị bỏ qua.
- Giao diện truyền phát phía máy chủ liên tục gửi các mục thông qua `StreamTx`; khi một máy khách ngắt kết nối làm đóng kênh bên dưới, lệnh gửi sẽ trả về lỗi ngay lập tức, cho phép tác vụ nghiệp vụ thoát ra.
- Tất cả trạng thái đều sử dụng `Rc`, `Cell` và `RefCell`; không có khóa đa lõi, thao tác nguyên tử hay các future được đóng hộp nào được đưa vào.

## Cách sử dụng

Ví dụ dưới đây tương ứng với `examples/rpc.rs`.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// Minh họa bộ điều phối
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

// Lấy người dùng đã đăng nhập một lần cho mỗi lô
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

// Minh họa các lỗi nghiệp vụ
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// Hàm nghiệp vụ: `?` truyền trạng thái của bộ trích xuất đến `Result<_, BizErr>`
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

`Extract::from_ctx` trả về `Result` của crate; `Ctx::extract` trả về `StatusErr`. Cả hai phép chuyển đổi đều cho phép một hàm nghiệp vụ sử dụng `?` để truyền trực tiếp lỗi, dù hàm đó trả về `Result<T>` hay `Result<T, BizErr>`.

## Giao diện

- `RpcHandler`: `writes_head` và `call`; mã được tạo ra sẽ triển khai việc phân phối cho mỗi nhóm hàm.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; triển khai `Handler` và có thể được gắn trực tiếp vào `Router::put` với các lớp middleware bổ sung được xếp chồng lên trên.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` và `Ext`: hợp đồng cho các bộ trích xuất tùy chỉnh và một kiểu bao bọc cho các hàm nghiệp vụ.
- `SetHeader`: thêm các tiêu đề phản hồi và ghi đè mã trạng thái. `SetCookie`: thêm một cookie.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, gửi một khung `StreamItem`.
- `State`, `ApiErr`, `StatusErr`, `Result`: các mã trạng thái, các đối tượng chứa lỗi, trạng thái của bộ trích xuất và các bí danh kết quả.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr`, và `decode_frame_li`: mã hóa/giải mã khung phản hồi, trong đó `FrameRef` mượn bộ đệm nguồn mà không sao chép.
- `CallLi` và `RpcCfg`: lô yêu cầu với các giới hạn về số lượng cuộc gọi, độ dài và kích thước thân yêu cầu thô.
