[![crates.io](https://img.shields.io/crates/v/hio_api_cookie.svg)](https://crates.io/crates/hio_api_cookie) [![docs.rs](https://img.shields.io/docsrs/hio_api_cookie)](https://docs.rs/crate/hio_api_cookie) [![라이선스](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![영어](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/README.md) [![간체 중국어](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/cookie/i18n/zh/README.md)

# hio_api_cookie

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)용 디바이스 쿠키 미들웨어 및 `DeviceId` 추출기입니다.

디바이스는 로그인하지 않아도 안정적인 무작위 식별자를 얻습니다. 미들웨어는 라우팅 전에 식별자를 확인하고, 발급 후 경과 기간이 갱신 주기를 초과하면 재발급하며, 추출기가 읽을 수 있도록 그 결과를 요청 속성에 기록합니다.

## 핵심 기능

- 단일 `i` 쿠키를 사용하며, 쿠키 값은 16바이트 식별자와 그 뒤에 오는 3바이트 발급일을 구분자 없이 패딩 없는 base64url로 인코딩한 값입니다. 값은 항상 26자이며, 갱신 시에도 식별자 접두사는 변경되지 않으므로 에지 프록시가 디바이스를 동일한 백엔드에 고정할 수 있습니다.
- 식별자가 없거나 유효하지 않으면 무작위 바이트로 대체합니다. 발급일이 없거나 손상된 경우에는 식별자를 보존하고 재발급만 수행하므로, 끝부분이 손상되어도 기존 식별자는 유지됩니다.
- 쿠키는 `HttpOnly`, `Secure`, `Path=/`, `Partitioned` 속성과 함께 400일간 유효합니다. 갱신 주기 내에는 응답 헤더를 작성하지 않고 쿠키를 재사용합니다.
- 도메인 정책은 자동 eTLD+1, 검증된 고정 도메인, 호스트 전용 방식을 지원합니다.
- `DeviceId`는 `hio_api_core::Extract`를 구현하여 `Ctx::attr`을 통해 식별자와 플래그를 읽습니다. 미들웨어가 마운트되지 않은 경우 새 식별자를 생성하며, 클라이언트가 제공한 쿠키는 신뢰하지 않습니다.

## 사용법

다음 예제는 `examples/cookie.rs`에 해당합니다.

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

생성된 디스패처는 `Ext<DeviceId>`를 통해 비즈니스 함수에 값을 전달하며, `Ext`는 추출자로 역참조됩니다:

```rust
use hio_api_core::{Ext, Result};

pub async fn who(device: Ext<hio_api_cookie::DeviceId>) -> Result<String> {
  Ok(device.as_b64())
}
```

## API

- `CookieI`: `new`, `with_name`, `with_domain`, `with_fixed_domain`, `with_renew_sec`, `with_tld_level`; `hio_srv::Layer` 구현.
- `CookieDomain`: `AUTO_TLD`, `HOST_ONLY`, `fixed`; 이름이 유효하지 않으면 `CookieErr::BadDomain` 반환.
- `CookieErr`: 이름 또는 도메인이 유효하지 않거나, 자동 eTLD+1이 2개 미만의 레이블을 가질 경우 발생.
- `DeviceId`: `bin`, `as_b64`, `is_new`, `is_renew`; `Extract` 구현.
- `DEVICE_ID_LEN`: 원시 식별자의 바이트 길이.
