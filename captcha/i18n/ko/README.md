[![crates.io](https://img.shields.io/crates/v/hio_api_captcha.svg)](https://crates.io/crates/hio_api_captcha) [![docs.rs](https://img.shields.io/docsrs/hio_api_captcha)](https://docs.rs/crate/hio_api_captcha) [![라이선스](https://img.shields.io/badge/license-MulanPSL--2.0-blue.svg)](https://license.coscl.org.cn/MulanPSL2)

[![영어](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/en.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/README.md) [![간체 중국어](https://fastly.jsdelivr.net/npm/@i18n.site/svg@2.2.2/zh.svg)](https://atomgit.com/net3/hio_api/blob/main/captcha/i18n/zh/README.md)

# hio_api_captcha

[hio_api_core](https://atomgit.com/net3/hio_api/tree/main/core)를 위한 CAPTCHA 재시도 자격 증명 추출기입니다.

호출이 CAPTCHA 상태를 반환하면, 브라우저는 `c` 헤더에 포함된 인증 자격 증명을 사용하여 재시도합니다. 추출기는 해당 헤더를 `CaptchaToken`으로 디코딩하므로, RPC 커널은 이 비즈니스 필드를 인식할 필요가 없습니다.

## 핵심 기능

- `c` 헤더를 패딩 없는 base64url로 디코딩하며, 패딩, 이종 문자, 0이 아닌 끝자리 비트를 거부합니다.
- 헤더가 없는 경우 추출 결과는 none 마커를 반환하고, 헤더가 존재하지만 비어 있거나 형식이 잘못된 경우 `State::ArgsInvalid`를 반환합니다. 두 경우는 구별 가능합니다.
- `require`는 자격 증명이 없는 경우 `State::Captcha`를 반환합니다. 이 상태 오류는 `?`를 통해 임의의 비즈니스 결과로 변환할 수 있습니다.
- `CAPTCHA_HEADER`는 CORS `allow_header` 및 테스트에서 사용할 헤더 이름을 제공합니다.

## 사용법

아래 예시는 `examples/captcha.rs`에 해당합니다.

```rust
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_captcha::CaptchaToken;
use hio_api_core::{Ctx, FrameTx, Result, RpcHandler, RpcService};
use hio_srv::{Router, Server};

// 데모 디스패처
Api 구조체 정의;

Api에 대한 RpcHandler 구현;
  writes_head 함수 정의;
    false
  }

  async fn call(&self, ctx: Rc<Ctx>, _func_id: u32, _call_id: u32, _arg: Vec<u8>, tx: FrameTx) {
    tx.reply를 통해 응답을 보냅니다;
  }
}

// 비즈니스 함수: `?`를 통해 자격 정보를 전달합니다;
async fn verify(ctx: &Ctx) -> Result<Vec<u8>> {
  let token = ctx.extract::<CaptchaToken>().await?;
  유효한 토큰을 반환합니다;
}

main 함수 정의;
  Runtime 인스턴스를 생성합니다;
  비동기 코드를 동기식으로 실행합니다;
    라우터를 구성하고 /rpc 경로를 설정합니다;
    서버를 시작합니다;
      라우터를 서버에 연결합니다;
      비동기 작업을 완료합니다;
  })
}
```

생성된 디스패처는 `Ext<CaptchaToken>`을 통해 자격 정보를 비즈니스 함수에 전달합니다;

```rust
use hio_api_core::{Ext, Result};

pub async fn verify(token: Ext<hio_api_captcha::CaptchaToken>) -> Result<Vec<u8>> {
  Ok(token.require()?.to_vec())
}
```

`hio_srv_mw::Cors`를 마운트할 때 `.allow_header(hio_api_captcha::CAPTCHA_HEADER)`를 사용하여 재시도 요청 헤더를 허용합니다.

## API

- `CaptchaToken`: `from_head`, `none`, `as_ref`, `is_some`, `require`를 제공하며 `Extract`를 구현합니다.
- `CAPTCHA_HEADER`: 요청 헤더 이름입니다.
