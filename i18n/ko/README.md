# hio_api

hio 스레드 로컬 비동기 런타임과 [icode](https://atomgit.com/i18n-site/rs/tree/main/icode) 열 기반 바이너리 코덱을 기반으로 구축된 통합 HTTP(HTTP/1.1, HTTP/2, HTTP/3), 동적 인증서 캐싱 및 스트리밍 배치 처리 프레임워크입니다.

모든 RPC 요청은 PUT을 일관되게 사용하며, 입력, 출력 및 비즈니스 오류는 모두 icode로 인코딩됩니다. 단일 요청은 다중화된 동시 호출과 서버 측 스트리밍 푸시를 지원하며, 순수한 관례 기반 매크로 없는 스캐닝을 통해 증분 열거형과 브라우저 측 호출 모듈이 자동으로 생성됩니다.

## 설계 목표

- 통합 멀티 프로토콜 서버: HTTP/1.1이 기본적으로 제공되며, TLS, HTTP/2(전적으로 자체 개발한 QUIC), HTTP/3는 피처를 통해 필요에 따라 활성화되어 일관된 라우팅 및 스트리밍 응답 추상화를 노출합니다.
- 스레드 로컬 락 프리 아키텍처: hio의 코어별 전용 이벤트 루프 모델을 상속받습니다. 핫 패스에는 코어 간 락, 원자적 연산 또는 동적 디스패치 박싱이 전혀 포함되지 않으며, 미들웨어 체인은 컴파일 시점에 모노모르피스화됩니다.
- 그룹화된 배치 처리 및 다중화 스트리밍: 라우트에 독립적인 미들웨어를 마운트할 수 있습니다. 동일한 라우트에 대한 동시 호출은 단일 PUT으로 패킹되며, 서버는 이를 동시 실행하고 명시적인 프레임 구분 스트리밍을 통해 완료 순서대로 다시 기록합니다. 또한 단일 호출에 대한 지속적인 서버 측 푸시도 지원합니다.
- 쓰기 헤더 배리어 메커니즘: 코드 생성기는 컴파일 시점에 인터페이스 시그니처를 스캔하여 SetCookie 또는 SetHeader를 찾고 RpcHandler::writes_head를 생성합니다. 서버는 모든 쓰기 헤더 호출이 완료될 때까지 응답 헤더 플러싱을 지연한 다음, 헤더를 병합하고 스트리밍 출력을 재개합니다.
- 단일 코어 락 프리 동적 인증서 캐시: SNI에 의해 필요에 따라 로드되고 동시 요청을 통합하며, 와일드카드 공유 및 만료 콜백을 지원합니다. 동일한 캐시 인스턴스는 ALPN에 따라 각각 TCP 및 QUIC 서버 구성을 생성합니다.
- 순수 관례 기반, 매크로 없는 코드 생성: Rust 구문 파싱을 사용하여 관례 디렉터리와 공개 비동기 함수를 스캔하고, 재사용되지 않는 ID를 가진 함수 열거형과 디스패처를 증분으로 유지 관리하며, [icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js)에 맞춰 트리 셰이킹이 가능한 JS 모듈과 전체 타입 선언을 필요에 따라 생성합니다.
- 원활한 자동 배치 처리 및 CAPTCHA 재시도: 브라우저 런타임은 경로별로 마이크로태스크를 자동으로 배치 처리하며, 서버 측 스트리밍 호출은 독립적으로 전송되고 취소 기능을 지원합니다. CAPTCHA 상태 코드가 발생하면 팝업이 병합되지 않고, 각 호출은 요청 헤더를 통해 반환된 자격 증명을 사용하여 개별적으로 재시도됩니다.
- 중단 없는 재시작 및 정상적인 종료: 드레인 작업을 위한 ShutdownFlag 신호를 통합하고, systemd와 연동하여 Linux에서 패킷 손실 없는 핫 리스타트 흐름을 제공합니다. 이는 TCP 마이그레이션 및 DCID 인코딩 기반의 커널 수준 QUIC 라우팅을 포함합니다.

## 모듈 레이아웃

이 작업 공간에는 상위 수준의 RPC 제품군만 포함됩니다.

- core (hio_api_core): icode 기반 스트리밍 배치 처리 커널로, 명시적인 응답 프레이밍, State 상태 코드, Ctx 요청 컨텍스트 및 속성 액세스, 배치별 추출기 캐싱, RpcHandler::writes_head 쓰기 헤드 배리어 및 StreamTx를 정의합니다.
- cookie (hio_api_cookie): 디바이스 쿠키 미들웨어 및 DeviceId 추출기입니다. 단일 i 쿠키는 고정 길이의 식별자와 발급일을 포함합니다.
- captcha (hio_api_captcha): CAPTCHA 재시도 자격 증명 추출기로, c 헤더의 패딩 없는 base64url을 디코딩합니다.
- gen (hio_api_gen / hio-api-gen): clap_args를 통해 인수를 파싱하고 점진적으로 안정적인 Func 열거형, 서버 측 디스패처, 프런트엔드 코덱 모듈 및 타입 선언을 생성하는 Rust 구문 스캔 및 코드 생성 CLI 도구입니다.
- js: 브라우저 측 런타임 _.js로, 마이크로태스크 기반 자동 병합 배치 큐, 스트리밍 프레임 파싱, 독립적인 CAPTCHA 재시도 및 상태 코드 훅을 제공합니다.

## 백엔드 인체공학

### 순수 컨벤션, 매크로 없는 인터페이스 정의

[hpc](https://github.com/i18n-site/hpc)의 디렉터리 컨벤션을 따라, 루트 아래의 공개 하위 모듈이 스캔되어 경로 그룹에 대응합니다. 하위 모듈 내의 공개 async 함수는 비즈니스 함수에 절차적 매크로 주석을 추가할 필요 없이 인터페이스로 직접 노출됩니다.

예를 들어, 디렉터리 매핑은 다음과 같습니다.

- api/mod.rs의 pub mod pub_api는 라우팅 모듈 gen::pub_api로 노출됩니다.
- api/auth.rs의 pub async fn signin은 해당 그룹 아래의 인터페이스로 노출됩니다.

매개변수는 구문 파싱 시 타입에 따라 자동으로 분류됩니다.

- &Ctx, SetCookie, SetHeader, StreamTx를 포함한 프레임워크 기본 요소 및 핸들은 프런트엔드 매개변수 목록에 포함되지 않습니다.
- 추출자는 Ext를 통해 일관되게 선언합니다. 예: Ext(user): Ext<AuthUser>; 비즈니스 타입은 전체 경로를 사용합니다. 예: Ext<hio_srv_mw::Ip>, Ext<hio_api_cookie::DeviceId>, 서버 측 컨텍스트에서 자동으로 추출됩니다.
- 나머지 모든 매개변수는 선언 순서대로 프런트엔드 호출 인수에 매핑되며, 전체 페이로드는 icode로 전송됩니다.

비즈니스 함수 예시:

```rust
use hio_api_core::{Ext, Result, SetCookie, State, StreamTx};
use icode::{Decode, Encode};

#[derive(Encode, Decode)]
pub struct User {
  pub id: u64,
  pub name: String,
}

#[derive(Encode, Decode)]
pub enum SigninErr {
  BadPassword,
  Locked,
}

// 단항 호출: 사용자 지정 오류 타입이 필요하지 않으면 두 번째 제네릭 매개변수를 생략합니다.
pub async fn info(id: u64) -> Result<User> {
  Ok(User {
    id,
    name: "demo".into(),
  })
}

// 사용자 정의 추출기와 강타입 비즈니스 오류.
pub async fn profile(
  user: Ext<AuthUser>,
  ip: Ext<hio_srv_mw::Ip>,
) -> Result<User, SigninErr> {
  let _ = ip;
  Ok(User {
    id: user.id,
    name: user.name,
  })
}

// 쓰기 헤드 인터페이스: 시그니처에 SetCookie 또는 SetHeader가 포함되면 생성된 writes_head에서 true로 표시됩니다
pub async fn signin(
  device: Ext<hio_api_cookie::DeviceId>,
  token: Ext<hio_api_captcha::CaptchaToken>,
  cookie: SetCookie,
  mail: String,
  pwd: String,
) -> Result<User, SigninErr> {
  let _ = device;
  if token.as_ref().is_none() {
    // 선택적 챌린지 페이로드와 함께 CAPTCHA 상태 코드를 반환합니다.
    return Err(State::Captcha.with(&gen_challenge().await?));
  }
  if pwd.len() < 6 {
    // 비즈니스 오류는 ?를 통해 강타입 오류 프레임으로 자동 변환됩니다.
    Err(SigninErr::BadPassword)?;
  }
  cookie.set_max("sid", "token_val");
  Ok(User { id: 1, name: mail })
}

// 서버 측 스트리밍 푸시: StreamTx를 통해 항목을 지속적으로 내보냅니다.
pub async fn complete(
  tx: StreamTx<String>,
  prompt: String,
) -> Result<()> {
  for token in run_infer(&prompt) {
    // 클라이언트 연결이 끊기면 send가 오류를 반환합니다. 즉시 종료하고 업스트림 작업을 해제합니다.
    if tx.send(&token).await.is_err() {
      break;
    }
  }
  Ok(())
}
```

### 추출기와 배치 내 캐싱

같은 배치의 동시 호출은 요청 컨텍스트 Ctx를 공유합니다. 사용자 정의 추출기가 Extract를 구현하면 해당 배치 내 스레드 로컬 컨텍스트에 TypeId별로 캐시되므로, 여러 동시 하위 호출이 로그인 상태나 데이터베이스를 중복 조회하는 것을 방지합니다.

```rust
use hio_api_core::{Ctx, Extract, Result, State};

pub struct AuthUser {
  pub id: u64,
  pub name: String,
}

impl Extract for AuthUser {
  async fn from_ctx(ctx: &Ctx) -> Result<Self> {
    let device = ctx.extract::<hio_api_cookie::DeviceId>().await?;
    let Some(user) = load_session(device.bin()).await? else {
      // 현재 서브 호출을 프레임워크 상태 코드로 직접 중단합니다.
      return Err(State::NeedSignin.into());
    };
    Ok(user)
  }
}
```

### Write-Header 배리어 및 동시 실행

HTTP 응답 헤더는 첫 번째 본문 청크보다 앞서 전송되어야 하며, 그렇지 않으면 서버가 더 이상 Set-Cookie를 출력할 수 없습니다.

코드 생성기는 비즈니스 함수 시그니처를 기반으로 RpcHandler::writes_head(&self, func_id: u32) -> bool을 생성하며, 서버는 배치에 write-head 호출이 포함되는지에 따라 출력 모드를 전환합니다:

- write-head 인터페이스가 없는 일반 배치의 경우, 가장 바깥쪽 미들웨어는 HTTP 응답 헤더를 작성한 직후 즉시 플러시합니다. 서브 호출은 동시적으로 실행되며 완료 순서대로 프레임을 기록합니다.
- 배치에 write-head 인터페이스가 포함된 경우, 모든 서브 호출은 여전히 동시적으로 시작하지만 HTTP 응답 헤더 플러시는 모든 write-head 호출이 완료될 때까지 지연됩니다. 먼저 완료된 일반 호출의 프레임은 메모리 버퍼에 스테이징됩니다. 마지막 write-head 호출이 완료되거나 조기에 종료되면, 응답 헤더가 병합되어 즉시 전송되고, 버퍼가 배출되며, 직접 스트리밍 출력이 재개됩니다.

### 라우팅, 미들웨어, 시작

라우팅은 체인 기반 제네릭 조립을 사용하여 일반 HTTP 경로와 그룹별 배치 처리 경로의 공존을 지원합니다. 모든 경로와 미들웨어는 컴파일 시점에 모노모포이즈되어 동적 디스패치 오버헤드가 없습니다. 레이어는 등록 순서대로 안쪽에서 바깥쪽으로 감싸며, 나중에 등록된 레이어는 바깥쪽에 위치하여 요청을 먼저 받습니다.

```rust
use hio::srv::Server;
use hio_api_captcha::CAPTCHA_HEADER;
use hio_api_cookie::CookieI;
use hio_srv::{Response, Router};
use hio_srv_mw::{BodyLimit, Cors, CorsOrigin, RealIp, TraceLog};

#[path = "gen/mod.rs"]
mod r#gen;

pub async fn run() -> hio::IoResult<()> {
  // 공개 그룹: 디바이스 식별자 Cookie 미들웨어 마운트
  let pub_route = Router::new()
    .put("/pub", r#gen::pub_api::service())
    .layer(CookieI::new());

  // 인증 그룹: 메인 경로에 병합하기 전에 독립 미들웨어를 선택적으로 첨부
  let auth_route = Router::new()
    .put("/auth", r#gen::auth_api::service())
    .layer(CookieI::new());

  let app = Router::new()
    // 일반 HTTP 경로.
    .get("/health", || async { Response::ok("ok") })
    .merge(pub_route)
    .merge(auth_route)
    // 공유 외부 미들웨어.
    .layer(RealIp::new().trusted())
    .layer(
      Cors::new()
        .with_origin(CorsOrigin::Fixed(vec!["https://example.com".to_owned()]))
        // 교차 출처 장치 쿠키는 자격 증명이 명시적으로 활성화되어야 합니다
        .with_credential(true)
        // 캡차 재시도 헤더는 명시적 허용 목록 등록이 필요합니다
        .allow_header(CAPTCHA_HEADER),
    )
    .layer(BodyLimit::new(1024 * 1024))
    .layer(TraceLog::new());

  Server::bind("0.0.0.0:443")?
    .with_tls(tls_cfg)
    .with_ctrl_c()
    .serve(app)
    .await
}
```

기저의 hio_srv::Server는 드라이버에 명시된 진입점인 Server::on(core, addr)와 Server::with_listener(listener)를 제공합니다. h3 기능이 활성화된 경우, with_alt_svc와 serve_h3(app, h3_cfg)를 통해 동일한 포트에서 HTTP/1.1, HTTP/2, HTTP/3를 동시에 서비스할 수 있으며, 동일한 라우팅, 미들웨어, 종료 플래그를 공유합니다.

### 미들웨어 및 요청 유틸리티

[set_cookie](https://atomgit.com/i18n-site/rs/tree/main/set_cookie)와 [x_real_ip](https://atomgit.com/i18n-site/rs/tree/main/x_real_ip)에서 추출하여 스레드 로컬 미들웨어 및 추출기로 구성했습니다. 장치 쿠키는 `hio_api_cookie`, 범용 HTTP 미들웨어는 `hio_srv_mw`, 캡차 자격 증명은 `hio_api_captcha`에서 제공합니다:

- CookieI: 단일 i 쿠키를 사용하며, 그 값은 16바이트 장치 식별자와 고정 4자 발급 날짜로 구성됩니다. 쿠키가 없거나 형식이 잘못된 경우 무작위 바이트를 생성하여 base64url 인코딩된 형태로 전달하며, HttpOnly, Secure, Path=/, Partitioned 속성과 최대 400일 만료 기간을 설정합니다.
- 자동 갱신: 발급 날짜가 기본 약 12일 갱신 간격을 초과하거나 미래 날짜인 경우, 동일한 i를 갱신된 발급 날짜와 함께 재발급합니다. 간격 내 요청에는 응답 헤더를 작성하지 않습니다. 에지 프록시는 처음 22개 문자를 안정적인 라우팅 키로 사용합니다.
- 도메인 정책: 기본값은 CookieDomain::AUTO_TLD로, 요청 Host에서 후방 공용 접미사 레이블을 추출합니다(with_tld_level을 통해 조정 가능). 지정된 고정 도메인을 위한 CookieDomain::fixed와 현재 Host 범위로 한정하는 CookieDomain::HOST_ONLY도 지원합니다.
- RealIp: 프록시 헤더는 기본적으로 신뢰되지 않습니다. .trusted() 호출 후, 클라이언트의 실제 주소는 CF-Connecting-IP, X-Real-IP, X-Forwarded-For 순서로 해결되며, 헤더가 일치하지 않거나 신뢰가 비활성화된 경우 피어 연결 주소로 대체합니다.
- CaptchaToken: 재시도 헤더 c에서 base64url 캡차 자격 증명을 읽어 API 검증을 위해 컨텍스트에 주입합니다.
- Cors: CorsOrigin::Any, CorsOrigin::Echo, CorsOrigin::Fixed를 지원합니다; OPTIONS 프리플라이트 요청을 자동으로 중간 처리하여 204를 반환합니다; 기본적으로 content-type만 허용되며, 캡처 헤더는 allow_header(hio_api_captcha::CAPTCHA_HEADER)을 통해 추가됩니다.
- BodyLimit: 미들웨어 단계에서 요청 바디의 바이트 길이 제한을 검증하며, 초과 시 413 Payload Too Large를 반환합니다.
- TraceLog: 해당 Info 로그 대상이 활성화된 경우, 각 요청의 메서드, 경로, 상태 코드, 피어 주소, 마이크로초 단위 소요 시간을 기록합니다.

## 와이어 프로토콜 및 상태 코드

### 요청 및 응답 프레임 구성

요청 메서드는 PUT로 고정됩니다; 바디는 단일 icode 인코딩된 CallLi입니다:

- id_li: 호출 시퀀스 번호 목록; 시퀀스 번호는 동일한 배치 내에서 고유합니다.
- func_li: 함수 열거형 오더널 목록
- arg_li: 해당 인수에 대한 icode 인코딩된 바이트 페이로드 목록

응답은 HTTP 200을 반환하며, HTTP/1.1의 Transfer-Encoding: chunked 또는 HTTP/2 및 HTTP/3의 DATA 스트림 내에서 명시적인 길이 기반 프레임 구성을 사용합니다; 파싱은 전송 계층의 분할 경계와 무관합니다:

```text
[uvarint call_id][u8 state][uvarint payload_len][payload_bytes]
```

동일한 배치 내에서 서로 다른 call_id는 실제 완료 순서대로 기록됩니다; 서버 측 스트리밍 엔드포인트는 동일한 call_id에 대해 여러 개의 연속 StreamItem 프레임을 내보낸 후 StreamEnd 또는 오류 프레임을 보냅니다. call_id가 0인 경우, 이는 디코딩 실패, 카운트 오버플로우, 크기 제한 초과와 같은 배치 수준 프레임 오류를 나타냅니다.

### 상태 코드 정의

기저 표현은 개별 호출 상태에 u8을 사용합니다; 프레임워크는 다음 의미론을 예약합니다:

- Ok: 단일 호출 성공; 페이로드는 반환값의 icode 바이트입니다
- StreamItem: 단일 스트리밍 데이터 항목; 페이로드는 항목 유형의 icode 바이트입니다
- StreamEnd: 스트리밍이 정상적으로 완료됨; 페이로드는 비어 있음
- Err: 비즈니스 계층 오류 반환; 페이로드는 엔드포인트 오류 유형의 icode 바이트입니다
- Captcha: 인간 인증 필요; 페이로드는 선택적 캡처 챌린지 데이터입니다
- NeedSignin: 로그인되지 않거나 세션 만료
- NoPermission: 권한 부족
- RateLimit: 속도 제한 발생
- MissFunc: 함수 오더널을 찾을 수 없거나 폐기됨
- ArgsInvalid: 요청 바디, 입력 인수 또는 캡처 요청 헤더 디코딩 실패.
- BatchLimit: 배치당 호출 수 또는 페이로드 크기가 제한 초과
- Internal: 예상치 못한 내부 서버 오류
- MiddlewareErr: 미들웨어가 거부하거나 실행에 실패함

### 캡차 재시도 메커니즘

동시 여러 하위 호출이 캡차를 동시에 트리거할 경우, 프론트엔드는 캡차 프롬프트를 병합하지 않고 각 call_id에 대해 사용자가 등록한 비동기 캡차 함수를 독립적으로 호출한 뒤, base64url 자격 증명을 HTTP 요청 헤더 `c`에 담아 단일 PUT 요청을 서버로 직접 재전송합니다.

## 코드 생성 및 점진적 진화

### 스캔 및 CLI 인자

CLI 도구는 clap_args를 통해 인자를 파싱하고 지정된 소스 디렉터리 하위의 공개 모듈 및 함수를 스캔합니다:

```sh
hio-api-gen src/api --rs src/gen --js web/src/api
```

- 위치 인자: Rust API 소스 디렉터리 경로(mod.rs 또는 lib.rs 포함).
- --rs: 생성된 Rust 열거형, 라우트 바인딩 및 디스패처의 출력 디렉터리
- --js: 생성된 프론트엔드 코덱, 엔드포인트 함수 및 타입 선언의 출력 디렉터리
- --runtime: 생성된 코드에서 프론트엔드 런타임의 임포트 경로; 기본값은 ./_.js
- --icode-pkg: 생성된 코드에서 icode 기본 런타임의 임포트 패키지 이름; 기본값은 @i18n.site/icode.
- --bigint-type: 지정된 타입 별칭을 BigInt 코덱(u64n 또는 i64n)에 매핑; 쉼표로 구분된 값 또는 반복 플래그를 지원합니다.

### 점진적 안정 열거형 및 인자 구조체 생성

각 스캔은 먼저 기존 생성 파일을 읽고 함수 전체 이름 기준으로 번호를 정렬합니다. 새 함수에는 다음 순차 번호가 할당되고, 삭제된 함수는 번호를 주석 플레이스홀더로 유지하며 절대 재사용되지 않고, 동일한 이름의 함수가 복원되면 원래 번호를 그대로 사용하여 그레이 릴리스 및 핫 리스타트 시 버전 간 프로토콜 호환성을 보장합니다:

```rust
// 편집 금지, hio_api_gen에 의해 생성됨

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Func {
  PubInfo = 1,
  // PubLegacy = 2,
  AuthSignin = 3,
  AuthComplete = 4,
}
```

비즈니스 함수 인자(프레임워크 파라미터 제외)에 대해 다음 규칙이 자동으로 적용됩니다:

- 비즈니스 인자 0개: 빈 페이로드를 직접 전송하며 구조체는 생성되지 않습니다.
- 이미 사용자 정의 구조체인 단일 비즈니스 인자: 해당 구조체를 직접 재사용합니다.
- 단일 스칼라, 컨테이너 또는 열거형 입력 파라미터 및 다중 파라미터 함수의 경우, 생성된 파일에 icode 메타데이터 트레일링 주석을 담기 위한 숨겨진 입력 구조체가 자동으로 합성되어 생성되며, 이를 통해 기존 클라이언트 호환성을 깨뜨리지 않고 나중에 선택적 파라미터를 맨 뒤에 추가하기 쉬워집니다.
- 비즈니스 함수가 &str 또는 &[u8] 인수를 허용하는 경우, 생성된 인수 구조체는 자동으로 생명력 매개변수를 포함하며 제로 카피 디코딩을 통해 요청 버퍼에서 데이터를 빌로우합니다. 끝의 연속 Option 매개변수에는 자동으로 icode 기본값 마커가 추가됩니다.

### 타입 도달 가능성 추적 및 검증

스캐너는 각 라우트가 노출하는 루트 인터페이스 타입에서 시작하여 인수, 반환 값, StreamTx 항목, 비즈니스 오류를 통해 하위로 추적하며, 모듈과 워크스페이스에 걸쳐 참조되는 사용자 정의 구조체, 열거형, 타입 별칭을 추적합니다:

- 인터페이스에서 실제로 도달 가능한 타입만 생성되며, 내부 프라이빗 데이터 구조체는 프론트엔드에 노출되지 않습니다.
- 제네릭 구조체는 인터페이스 타입 인수별로 모노모르프화되며, 타입 별칭은 투명하게 해석됩니다.
- 필드 수준의 skip 및 const 기본값 속성이 동기화됩니다. 기본값이 정적 측면에서 평가할 수 없는 복잡한 표현식을 포함하면, 스캔 시점에 오류가 보고됩니다.
- 64비트 정밀도가 필요한 정수 타입의 경우, --bigint-type으로 지정된 별칭을 BigInt 코덱에 매핑하여 브라우저 이중 정밀도 부동소수점의 정밀도 손실을 방지합니다.
- 도달 가능한 사용자 정의 타입에 icode Encode 또는 Decode derive가 없는 경우, 스캔 단계에서 정확한 파일 경로가 포함된 오류가 보고됩니다.

### JS 아티팩트 구조 및 주석 패스스루

[icode.js](https://atomgit.com/i18n-site/rs/tree/main/icode.js)의 정적 컴파일 스타일을 따르며, 프론트엔드 코드 생성은 호스트 Node 또는 Bun 런타임에 의존하지 않는 순수 Rust로 구현됩니다:

- 구조체와 튜플은 컴팩트한 포지셔널 배열 표현을 유지합니다. 컴파일 시점에 반복적으로 사용되는 네이티브 조합기는 공유 _e.js와 _d.js로 추출됩니다. 동일한 와이어 시그니처를 가진 타입은 재사용을 위해 자동으로 재수출되며, 번들러에 의한 온디맨드 트리 셰이킹이 가능합니다.
- 각 구조체와 동기적으로 필드 인덱스 상수 객체가 생성되며, 배열 디스트럭처링과 인덱스 상수를 통한 이름 기반 필드 접근을 모두 지원하고 객체 래핑 오버헤드는 없습니다.
- 페이로드가 없는 열거형은 이름이 지정된 정수 상수 객체를 생성하며, 페이로드를 포함하는 열거형은 판별 튜플 유니언을 생성합니다. 비즈니스 오류 열거형과 구조체는 해당하는 호출의 오류 디코더에 자동으로 바인딩됩니다.
- 각 인터페이스 파일은 ./_.js에서 기본 호출 프리미티브를 가져오며, 함수 ID, 입력 인코더, 출력 디코더, 오류 디코더를 자동으로 바인딩합니다.
- .d.ts 선언 파일도 동기적으로 완전하게 생성하며, TypeScript 네임드 튜플을 사용하여 모든 필드 이름, 필드 인덱스 상수 유형 및 열거형 변형 정의를 보존합니다.
- Rust 소스에서 문서 주석을 추출하여 생성된 .js 및 .d.ts 파일의 함수, 매개변수, 구조체, 필드 및 열거형 변형으로 자동 전달합니다.

## 프론트엔드 사용성

### 런타임 구성

프론트엔드 런타임 ./_.js는 State, StatusError 및 다음 환경 구성 후크를 내보냅니다.

```js
import { onStatus, setBase, setBatchCfg, setCaptcha, State } from './_.js'

// API 기본 주소 또는 경로 접두사를 설정합니다.
setBase('/api')

// 선택 사항: 배치 제한을 조정합니다(기본값: 배치당 최대 64개 항목 및 256KiB).
setBatchCfg({ maxLen: 64, maxBytes: 256 * 1024 })

// 비동기 CAPTCHA 팝업 로직을 등록합니다. 각 트리거는 병합 없이 별도로 호출됩니다.
setCaptcha(async (challenge) => {
  const token = await openCaptchaModal(challenge)
  return token
})

// 전역 상태 코드 후크를 등록합니다. 반환값을 사용하여 구독을 취소할 수 있습니다.
const off = onStatus(State.NeedSignin, () => {
  location.href = '/login'
})
```

### 비즈니스 호출 및 자동 배치

생성된 프런트엔드 함수는 일반 비동기 함수와 동일하게 동작합니다. 런타임은 각 경로별로 대기열을 유지하며, 선택적인 후행 매개변수를 통해 신호 및 헤더를 전달할 수 있습니다:

```js
import { info, profile, User } from './pub.js'
import { complete, signin, SigninErr } from './auth.js'

// 동일한 이벤트 루프 내에서 동일한 경로에 대한 호출은 마이크로태스크를 통해 자동으로 하나의 PUT 요청으로 병합됩니다.
const [user, userProfile] = await Promise.all([
  info(1),
  profile(),
])
// 필드는 구조 분해 또는 구조 인덱스 상수를 통해 접근할 수 있으며, 추가적인 래퍼 객체는 없습니다.
const [uid, name] = user
console.log(uid, name, user[User.name])

// 강력하게 타입 지정된 비즈니스 오류는 자동으로 디코딩된 후 발생합니다.
try {
  await signin('a@example.com', '123')
} catch (err) {
  if (err === SigninErr.BadPassword) {
    console.log('비밀번호가 잘못되었습니다')
  }
}

// 서버 측 스트리밍 푸시는 AsyncIterable을 반환하며, AbortSignal을 통해 활성 취소를 지원합니다.
const ac = new AbortController()
for await (const chunk of complete('Hello', { signal: ac.signal })) {
  processChunk(chunk)
}
```

배치 및 직접 전송 규칙:

- 동일한 경로에 대한 단일 호출은 대기열에 추가되며, 첫 번째 항목에 마이크로태스크가 예약되어 대기열을 일괄적으로 비웁니다. 대기열 항목 수 또는 인코딩된 바이트 수가 제한에 도달하면 배치가 즉시 전송됩니다.
- 캡차 헤더 c를 포함하는 재시도 호출, 단일 배치 바이트 임계값을 초과하는 과대 페이로드, 서버 측 스트리밍 호출은 자동으로 배치 큐를 우회하여 독립적인 PUT 요청을 발행합니다. 이를 통해 프런트엔드에서 스트리밍 요청을 취소하더라도 동일한 배치에 있는 짧은 호출이 의도치 않게 중단되는 것을 방지합니다.

## 동적 인증서 캐시

멀티 도메인 TLS 및 QUIC 시나리오를 위해 인증서 로드 계약과 단일 코어 락 프리 캐시를 제공합니다:

- 분리된 스토리지 어댑테이션: hio_cert_trait::CertLoader는 Send 바인딩을 요구하지 않으므로, 하위 계층이 스레드 로컬 연결 풀을 직접 보유할 수 있습니다. load는 선택적 SNI를 허용하며(SNI가 없는 경우 CertScope::Default를 반환), Exact 및 Wildcard 범위를 지원합니다.
- 동시 병합 및 퇴출: hio_cert::CertStore는 코어별 Rc를 통해 공유됩니다. 동일한 도메인에 대한 동시 콜드 로드는 타임아웃 제어가 있는 단일 업스트림 페치로 병합됩니다. S3-FIFO 및 LRU 퇴출 정책, 빈 결과와 오류에 대한 부정적 캐싱, 그리고 백그라운드 주기적 정리를 지원합니다.
- 만료 안전 제거: 만료된 인증서가 감지되면, 리프 인증서의 SHA-256 핑거프린트를 포함하는 ExpiredCert가 CertLoader::remove에 전달되어, 동시 갱신 시 새로 발급된 인증서가 실수로 삭제되는 것을 방지합니다.
- 프로토콜 간 재사용: 동일한 CertStore는 구성된 ALPN 목록에 따라 resolve_tcp 및 resolve_quic를 통해 TCP와 QUIC 서버 구성을 생성하고 캐시하며, TLS 핸드셰이크와 직접 통합을 위해 SniResolve 인터페이스를 구현합니다.

## 정상 종료 및 중단 없는 재시작

### 종료 신호 및 연결 드레인

서버는 hio_signal::ShutdownFlag(Server::with_shutdown_flag 또는 파사드 Server::with_ctrl_c)를 통해 인터럽트 및 종료 신호를 모니터링합니다:

- 신호 수신 시 즉시 새로운 연결 수락을 중단하고, 유휴 상태의 장수명 연결을 깨워 닫습니다. 동시에 활성 HTTP/2 및 HTTP/3 연결에 GOAWAY 프레임을 보내 클라이언트에게 이전을 알림합니다.
- drain_timeout 창 내에서 진행 중인 요청과 활성 스트림이 자연스럽게 완료되기를 기다린 후, 남은 연결을 정상적으로 회수하고 타임아웃 시 프로세스를 종료합니다.

### Linux 핫 재시작 및 systemd 통합

Linux 코어별 독립 이벤트 루프 아키텍처를 목표로, hio_restart와 hio_quic_dcid가 협력하여 패킷 손실 없는 핫 재시작을 구현합니다:

- 커널 수준 트래픽 분할 및 TCP 마이그레이션: 각 워커 코어는 SO_REUSEPORT를 통해 해당 포트에서 리스닝합니다. Linux 환경에서 KernelRouter는 공유 맵을 생성하고 BpfProg(BPF_PROG_TYPE_SK_REUSEPORT)을 연결합니다. 새 인스턴스가 준비되면 active_gen 세대가 전환되어 새 연결을 새 프로세스로 라우팅하며, net.ipv4.tcp_migrate_req는 accept에 의해 아직 수신되지 않은 핸드셰이크 연결을 마이그레이션합니다.
- DCID 기반 QUIC 라우팅: QUIC 서버는 마직 버전, 세대 번호, 워커 코어 ID를 대상 연결 식별자인 DcidRoute에 인코딩합니다. 업그레이드 기간 동안 eBPF 프로그램은 긴 헤더 핸드셰이크 패킷을 새 세대로 라우팅하고, 이전 세대를 포함하는 짧은 헤더 데이터 패킷은 이전 프로세스의 해당 코어로 되돌려 보냅니다. 해당 코어는 HTTP/3 GOAWAY를 발행하여 클라이언트 마이그레이션을 유도함으로써 협력합니다.
- systemd 조정 흐름: 서비스 유닛은 Type=notify 모드를 사용합니다. SdNotify가 Ready, Reloading, Stopping 상태를 systemd에 보고하고, 이전 인스턴스에 드레인 알림을 보내기 전에 BPF 맵 파일 디스크립터를 Unix 도메인 소켓을 통해 전달합니다.
- 개발 머신 및 제한된 환경 폴백: macOS이거나 CAP_BPF / CAP_NET_ADMIN 권한이 없는 환경에서는 시스템이 Unix 도메인 소켓 SCM_RIGHTS(handoff_listener)를 통해 리스닝 파일 디스크립터를 전달하는 방식으로 자동으로 다운그레이드되며, GOAWAY와 연동하여 연결 드레인을 완료합니다.

## 이 워크스페이스 빌드하기

크레이트들은 레지스트리 `version` 옆에 `path` 의존성으로 런타임에 의존하므로, [hio](https://atomgit.com/net3/hio) 체크아웃본은 이 리포지토리 옆에 있어야 합니다. `cargo publish`는 path를 제거하고 version 의존성만 유지하므로, 로컬 레이아웃이 릴리스 산출물에 영향을 주지 않습니다.
