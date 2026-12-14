# hio_api_core

hio 단일 코어 런타임과 [icode](https://atomgit.com/i18n-site/rs/tree/main/icode)의 스트리밍 배치 RPC 커널을 기반으로 하며, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) 위에 구축되었습니다.

단일 PUT 요청에는 icode로 인코딩된 호출 한 묶음이 포함됩니다. 서버는 연결을 수락한 코어에서 모든 하위 호출을 병렬로 실행하고, 완료 순서에 따라 결과를 명시적으로 프레임이 나뉜 응답 스트림에 기록합니다. 단일 호출도 데이터를 지속적으로 푸시할 수 있습니다. 배치에 응답 헤더를 쓰는 호출이 포함된 경우, 응답 헤더는 마지막 헤더 쓰기 호출이 끝날 때까지 기다렸다가 한 번에 전송됩니다.

## 핵심 특징

- 요청 본문은 `CallLi`이며, 병렬 목록에는 각각 호출 시퀀스 번호, 함수 번호 및 icode로 인코딩된 입력 매개변수가 제공됩니다. 디코딩 시에는 길이 일치 여부, 호출 시퀀스 번호가 0이 아니고 중복되지 않는지, 배치 수 및 바이트 상한이 검증됩니다. 상한을 초과하는 요청 본문은 열형 디코딩으로 메모리를 할당하기 전에 거부됩니다.
- 응답 스트림은 HTTP 청크 본문 내에서 명시적으로 프레임이 나뉜 `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]` 형식을 사용합니다. 호출 시퀀스 번호는 1부터 시작하며 0은 배치 수준 프로토콜 오류를 위해 예약됩니다. 파싱은 전송 계층의 패킷 경계에 의존하지 않습니다. 가변 정수는 압축된 LEB128을 사용하며, 정수 너비를 초과하거나 불필요한 바이트를 사용하는 비최소 인코딩은 모두 프로토콜 오류로 거부됩니다.
- 프레임 파싱은 응답 버퍼를 직접 참조하여 페이로드를 복사하지 않으므로, 호출 측에서는 도착 순서에 따라 프레임을 하나씩 읽을 수 있습니다. 디코딩에 실패해도 호출 측의 커서는 이동하지 않습니다.
- 상태 코드는 성공, 스트리밍 항목, 스트림 종료, 비즈니스 오류, 인증 코드, 미로그인, 권한 없음, 속도 제한, 함수 부재, 입력 매개변수 오류, 배치 상한 초과, 내부 오류 및 미들웨어 오류를 포함합니다.
- 오류 모델은 프레임워크 상태와 강력한 유형의 비즈니스 오류를 구분합니다. 비즈니스 오류는 `?`로 자동 변환할 수 있으며, 상태 코드는 단독으로 반환되거나 인코딩된 페이로드를 함께 가질 수 있습니다. 추출기가 반환하는 상태도 모든 비즈니스 오류 유형으로 변환할 수 있습니다.
- 동일한 배치의 병렬 하위 호출은 요청 컨텍스트를 공유합니다. 사용자 정의 추출기는 유형별로 캐시되며, 여러 하위 호출이 동시에 동일한 유형을 추출할 때 `from_ctx`는 한 번만 실행되고 나머지는 결과를 기다려 재사용합니다. 실패 시에도 동일하게 재사용되며, 추출 작업이 취소되면 기다리던 작업들은 계속 대기하지 않고 오류를 받습니다.
- `Ctx::attr`은 미들웨어가 마운트한 요청 속성을 노출하여 외부 `Extract` 구현이 이를 통해 속성을 읽을 수 있도록 하며, 커널은 어떠한 비즈니스 필드도 알 필요가 없습니다. 장치 쿠키, 인증 코드 및 신뢰할 수 있는 클라이언트 IP는 각각 [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw)에 있습니다.
- 헤더 쓰기 배리어는 컴파일 시점에 서명으로 표시됩니다. 배치에 헤더 쓰기 호출이 없는 경우 응답 헤더를 즉시 전송합니다. 헤더 쓰기 호출이 포함된 경우 먼저 모든 하위 호출을 병렬로 실행하고 일반 호출의 결과 프레임은 잠시 저장했다가 마지막 헤더 쓰기 호출이 끝날 때 응답 헤더를 병합하여 한 번에 방출합니다. 배리어는 호출 송신자의 `Drop`에 의해 정산되며, 헤더 쓰기 호출이 panic하거나 취소되더라도 응답 헤더는 여전히 방출됩니다.
- 호출은 종료 프레임 이후에 닫히며, 이후의 중복 전송은 무시됩니다.
- 서버 측 스트리밍 인터페이스는 `StreamTx`를 통해 항목을 지속적으로 전송합니다. 클라이언트가 연결을 끊어 하위 채널이 닫히면 전송은 즉시 오류를 반환하며 비즈니스 작업은 종료될 수 있습니다.
- 모든 상태는 `Rc`, `Cell`, `RefCell`을 사용하며, 코어 간 락, 원자적 작업 또는 박스화된 future를 도입하지 않습니다.

## 사용법

다음 예시는 `examples/rpc.rs`에 해당합니다.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// 디스패처 데모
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

// 각 배치마다 로그인 사용자를 한 번 추출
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

// 비즈니스 오류 데모
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// 비즈니스 함수: `?`는 추출기 상태를 `Result<_, BizErr>`로 투명하게 전달
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 매개변수 하나를 에코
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

`Extract::from_ctx`는 crate의 `Result`를 반환하고, `Ctx::extract`는 `StatusErr`를 반환합니다. 이 두 변환을 통해 비즈니스 함수가 `Result<T>` 또는 `Result<T, BizErr>`를 반환하더라도 `?`를 사용하여 투명하게 전달할 수 있습니다.

## 인터페이스

- `RpcHandler`: `writes_head`와 `call`로, 생성된 코드가 각 함수 그룹의 분발을 구현합니다.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`으로, `Handler`를 구현하여 `Router::put`에 직접 마운트할 수 있으며, 미들웨어 계층을 계속 중첩할 수 있습니다.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` 및 `Ext`: 사용자 정의 추출기 계약 및 비즈니스 함수용 래퍼 유형.
- `SetHeader`: 응답 헤더 추가 및 상태 코드 덮어쓰기. `SetCookie`: 쿠키 추가.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `send`, `StreamItem` 프레임 전송.
- `State`, `ApiErr`, `StatusErr`, `Result`: 상태 코드, 오류 페이로드, 추출기 상태 및 결과 별칭.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` 및 `decode_frame_li`: 응답 프레임 인코딩/디코딩. 이 중 `FrameRef`는 소스 버퍼를 복사 없이 참조합니다.
- `CallLi` 및 `RpcCfg`: 요청 배치 및 수량, 길이, 원본 요청 본문 상한.
