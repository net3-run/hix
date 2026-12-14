[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![license](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![영어](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![중국어 간체](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)의 CAPTCHA 재시도 자격 증명 추출기입니다.

콜이 CAPTCHA 상태를 반환한 후, 브라우저는 인증 자격 증명을 `c` 헤더에 담아 재시도합니다. 추출기는 해당 헤더를 `CaptchaToken`으로 디코딩하며, RPC 커널은 이 비즈니스 필드를 알 필요가 없습니다.

## 핵심 특징

- `c` 헤더를 패딩 없는 base64url 방식으로 디코딩하며, 패딩, 비표준 문자, 0이 아닌 마지막 비트를 거부합니다.
- 해당 헤더가 없으면 빈 토큰으로 추출합니다. 헤더가 존재하지만 비어 있거나 잘못된 경우 `State::ArgsInvalid`를 반환하므로 두 경우를 구분할 수 있습니다.
- `require`는 자격 증명이 없을 때 `State::Captcha`를 반환하며, 이 상태 오류는 `?`를 사용하여 임의의 비즈니스 결과로 변환할 수 있습니다.
- `CAPTCHA_HEADER`는 헤더 이름을 제공하여 CORS의 `allow_header` 및 테스트에 편리하게 사용할 수 있습니다.

## 사용법

아래 예시는 `examples/captcha.rs`에 해당합니다.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 배포기 데모
struct Api;

impl RpcHandler for Api {
  fn writes_head(&self, _func_id: u32) -> bool {
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    let _ = tx.reply(verify(&ctx).await).await;
  }
}

// 비즈니스 함수: `?`로 자격 증명 투명 전달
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

생성된 배포기는 `Ext<CaptchaToken>`을 통해 자격 증명을 비즈니스 함수에 전달합니다:

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`를 마운트할 때 `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`를 사용하여 재시도 요청 헤더를 허용합니다.

## 인터페이스

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some` 및 `require`를 제공하며 `Extract`를 구현합니다.
- `CAPTCHA_HEADER`: 요청 헤더 이름입니다.
