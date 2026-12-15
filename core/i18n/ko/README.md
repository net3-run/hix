# hio_api_core

hio 단일 코어 런타임과 [icode](https://atomgit.com/i18n-site/rs/tree/main/icode)의 스트리밍 배치 RPC 커널을 기반으로 하며, [hio_srv](https://atomgit.com/net3/hio/tree/main/http/srv) 위에 구축되었습니다.

단일 PUT 요청은 icode로 인코딩된 호출 배치 하나를 포함합니다. 서버는 연결을 수락한 코어에서 모든 하위 호출을 병렬로 실행하고, 완료 순서대로 명시적으로 프레임된 응답 스트림에 결과를 기록합니다. 개별 호출은 데이터를 지속적으로 푸시할 수도 있습니다. 배치에 응답 헤더를 작성하는 호출이 포함된 경우, 헤더는 마지막 헤더 작성 호출이 완료될 때까지 대기한 후 한꺼번에 전송됩니다.

## 주요 기능

- 요청 본문은 `CallLi`이며, 병렬 리스트가 각각 호출 순서 번호, 함수 ID, icode로 인코딩된 입력 인수를 제공합니다. 디코딩 시에는 각 리스트의 길이가 일치하는지, 호출 순서 번호가 0이 아니고 고유한지, 배치 개수 및 바이트 제한이 준수되는지 검증합니다. 제한을 초과하는 요청 본문은 열 기반 디코딩이 메모리를 할당하기 전에 거부됩니다.
- 응답 스트림은 HTTP 청크드 본문 내에서 명시적 프레밍을 사용합니다: `[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]`. 호출 순서 번호는 1부터 시작하며, 0은 배치 수준 프로토콜 오류에 예약됩니다. 파싱은 전송 계층 패킷 경계에 의존하지 않습니다. 가변 길이 정수는 압축 LEB128을 사용하며, 정수 비트 폭을 초과하거나 불필요한 바이트를 사용하는 비최소 인코딩은 프로토콜 오류로 거부됩니다.
- 프레임 파싱은 페이로드를 복사하지 않고 응답 버퍼를 직접 빌려 사용하여, 호출자가 도착 순서대로 프레임을 읽을 수 있도록 합니다. 디코딩 실패 시 호출자의 커서는 이동하지 않습니다.
- 상태 코드는 성공, 스트리밍 진입, 스트리밍 종료, 비즈니스 오류, 인증 코드, 인증되지 않음, 권한 없음, 속도 제한, 함수를 찾을 수 없음, 유효하지 않은 입력, 배치 제한 초과, 내부 오류, 미들웨어 오류를 포함합니다.
- 오류 모델은 프레임워크 상태와 강력 타입화된 비즈니스 오류를 구분합니다. 비즈니스 오류는 `?`로 자동 변환할 수 있으며, 상태 코드는 단독으로 반환되거나 인코딩된 페이로드를 포함할 수 있습니다. 추출기에 의해 반환된 상태도 모든 비즈니스 오류 타입으로 변환할 수 있습니다.
- 동일한 배치 내의 동시 하위 호출은 요청 컨텍스트를 공유합니다. 사용자 정의 추출기는 유형별로 캐시됩니다: 여러 하위 호출이 동일한 유형을 동시에 추출할 경우 `from_ctx`는 한 번만 실행되고 나머지는 결과를 재사용하기 위해 대기합니다. 실패도 마찬가지로 공유됩니다. 추출 작업이 취소되면 대기 중인 작업들은 무한정 정지하는 대신 오류를 받게 됩니다.
- `Ctx::attr`는 미들웨어에 의해 마운트된 요청 속성을 노출하므로, 외부 `Extract` 구현은 커널이 비즈니스 필드를 인지하지 않아도 이를 읽을 수 있습니다. 장치 쿠키, 인증 코드, 신뢰할 수 있는 클라이언트 IP는 각각 [hio_api_cookie](https://atomgit.com/net3/hio_api/tree/main/cookie), [hio_api_captcha](https://atomgit.com/net3/hio_api/tree/main/captcha), [hio_srv_mw](https://atomgit.com/net3/hio/tree/main/http/srv_mw)에서 제공됩니다.
- 헤더 쓰기 장벽은 시그니처를 통해 컴파일 시점에 표시됩니다. 배지에 헤더를 쓰는 호출이 없으면 응답 헤더는 즉시 전송됩니다. 헤더를 쓰는 호출이 있는 경우, 먼저 모든 하위 호출이 동시 실행되고 일반 호출의 결과 프레임은 보류됩니다. 마지막 헤더 쓰기 호출이 완료되면 헤더가 병합되어 한꺼번에 전송됩니다. 장벽은 호출 송신자의 `Drop`에 의해 해소되므로, 헤더 쓰기 호출이 패닉하거나 취소되더라도 헤더는 여전히 전송됩니다.
- 호출은 종료 프레임 이후에 닫히며, 이후의 중복 전송은 무시됩니다.
- 서버 측 스트리밍 인터페이스는 `StreamTx`를 통해 항목을 지속적으로 전송합니다. 클라이언트 연결이 끊겨 기본 채널이 닫히면 전송은 즉시 오류를 반환하여 비즈니스 작업이 종료될 수 있도록 합니다.
- 모든 상태는 `Rc`, `Cell`, `RefCell`을 사용합니다. 코어 간 잠금, 원자 연산, 박스화된 퓨처는 도입되지 않습니다.

## 사용법

아래 예시는 `examples/rpc.rs`에 해당합니다.

```rust
use core::str::from_utf8;
use std::rc::Rc;

use hio::rt::{Runtime, current_net_core};
use hio_api_core::{Ctx, Extract, FrameTx, Result, RpcHandler, RpcService, SetCookie, State};
use hio_srv::{Router, Server};

// 디스패처를 시연합니다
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
        let _ = tx.ok(&"로그인 완료").await;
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

// 배치당 한 번씩 로그인한 사용자를 추출합니다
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

// 비즈니스 오류를 보여줍니다
#[derive(Debug, icode::Encode)]
enum BizErr {
  Locked,
}

// 비즈니스 함수: `?`가 추출기 상태를 `Result<_, BizErr>`로 전파합니다
async fn profile(ctx: &Ctx) -> Result<String, BizErr> {
  let user = ctx.extract::<AuthUser>().await?;
  if user.name.is_empty() {
    return Err(BizErr::Locked.into());
  }
  Ok(user.name.clone())
}

// UTF-8 매개변수를 다시 반환합니다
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

`Extract::from_ctx`는 크레이트의 `Result`를 반환하며, `Ctx::extract`는 `StatusErr`를 반환합니다. 두 변환 모두 비즈니스 함수가 `?` 연산자로 오류를 직접 전파할 수 있게 합니다. `Result<T>` 또는 `Result<T, BizErr>`를 반환하는 경우 모두 적용됩니다.

## 인터페이스

- `RpcHandler`: `writes_head` 및 `call`; 생성된 코드는 각 함수 그룹에 대한 디스패치를 구현합니다.
- `RpcService`: `new`, `with_cfg`, `with_batch_limit`; `Handler`를 구현하며, 추가 미들웨어 계층을 쌓아 `Router::put`에 직접 마운트할 수 있습니다.
- `Ctx`: `peer`, `ip`, `attr`, `attr_li`, `method`, `method_str`, `version`, `path`, `target`, `query`, `head`, `header`, `body`, `extract`.
- `Extract` 및 `Ext`: 사용자 정의 추출기의 계약 및 비즈니스 함수를 위한 래퍼 타입입니다.
- `SetHeader`: 응답 헤더를 추가하고 상태 코드를 재정의합니다. `SetCookie`: 쿠키를 추가합니다.
- `FrameTx`: `send_state`, `send_status`, `ok`, `reply`, `reply_stream`, `stream_tx`.
- `StreamTx`: `StreamItem` 프레임을 전송하는 `send`.
- `State`, `ApiErr`, `StatusErr`, `Result`: 상태 코드, 오류 컨테이너, 추출기 상태 및 결과 별칭입니다.
- `Frame`, `FrameRef`, `FrameReader`, `FrameErr` 및 `decode_frame_li`: 응답 프레임 인코딩/디코딩. `FrameRef`는 제로 카피로 소스 버퍼를 참조합니다.
- `CallLi` 및 `RpcCfg`: 호출 횟수, 길이 및 원시 요청 본문 크기에 대한 제한이 있는 요청 배치입니다.
