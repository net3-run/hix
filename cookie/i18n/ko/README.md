[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![영어](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![중국어(간체)](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)의 디바이스 쿠키 미들웨어와 `DeviceId` 추출기입니다.

장치는 로그인하지 않은 상태에서도 안정적인 랜덤 신원을 얻을 수 있습니다. 미들웨어는 라우팅 전에 신원을 파싱하고, 발급일이 갱신 간격을 초과하면 재발급하며, 결과를 요청 속성에 기록하여 추출기가 읽을 수 있도록 합니다.

## 핵심 특징

- `i` 쿠키 하나만 사용합니다. 값은 16바이트 식별자를 패딩 없이 base64url로 인코딩한 뒤 3바이트 발급일을 붙인 형태이며 구분자가 없습니다. 값은 고정 26자이며, 식별자 접두사는 갱신 시에도 변경되지 않아 엣지 프록시는 이를 통해 하나의 장치를 동일한 백엔드에 고정합니다.
- 식별자가 없거나 유효하지 않으면 랜덤 바이트로 대체합니다. 발급일이 없거나 손상된 경우 식별자는 유지하고 재발급만 트리거하며, 끝부분 손상으로 신원이 유실되지 않습니다.
- 쿠키 유효기간은 400일이며 `HttpOnly`, `Secure`, `Path=/`, `Partitioned` 속성을 포함합니다. 갱신 간격 내에는 재사용하므로 응답 헤더를 쓰지 않습니다.
- 도메인 정책은 자동 최상위 도메인, 검증된 고정 도메인, 호스트 전용 모드를 지원합니다.
- `DeviceId`는 `hio_api_core::Extract`를 구현하며, `Ctx::attr`를 통해 식별자와 플래그를 읽습니다. 미들웨어가 마운트되지 않은 경우 클라이언트 쿠키를 신뢰하지 않고 새 신원을 생성합니다.

## 사용법

아래 예시는 `examples/cookie.rs`에 해당합니다.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_cookie::{CookieDomain, CookieI, DeviceId};
use hio_api_core::{Ctx, FrameTx, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 데모 디스패처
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

생성된 디스패처는 `Ext<DeviceId>`를 통해 값을 비즈니스 함수에 전달하며, `Ext`는 추출기로 역참조됩니다:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## 인터페이스

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, `with_tld_level`을 제공하며 `hio_srv::Layer`를 구현합니다.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, `fixed`를 제공하며, 이름이 유효하지 않으면 `CookieErr::BadDomain`을 반환합니다.
- `CookieErr`: 이름 또는 도메인이 유효하지 않거나, 자동 최상위 도메인의 레이블 수가 2 미만일 때 발생합니다.
- `DeviceId`: `bin`, `as_b64`, `is_new`, `is_renew`를 제공하며 `Extract`를 구현합니다.
- `DEVICE_ID_LEN`: 원본 식별자의 바이트 길이입니다.
