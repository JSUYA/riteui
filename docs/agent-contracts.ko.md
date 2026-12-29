# 에이전트의 화면 검증과 권한 위임

[English](agent-contracts.md) · **한국어**

조작 전제와 기대 결과를 한 시나리오에 저장하면 사람과 에이전트가 같은 검사를 반복할 수 있습니다. 아래 예제는 [RiteUI CLI](rite-cli.ko.md)와 앱이 제공하는 표준 입출력 MCP를 사용합니다.

## 실행 모드 선택

에이전트는 앱이나 [내장 A2UI 호스트](../app/examples/surface.rs)에 표준 입출력 MCP로 연결합니다. 어떤 모델을 사용할지, 어떤 작업을 요청할지는 클라이언트가 정합니다. 아래 앱 인자는 해당 진입점을 구현한 샘플에서 사용할 수 있습니다.

| 목적 | 시작 방법 | 확인할 수 있는 것 |
| --- | --- | --- |
| 창 없이 앱 상태 검사 | 카운터 `--headless` | `observe`로 현재 화면을 요약하고 `tree`로 노드의 상태를 읽습니다. `act`로 입력한 뒤 `check`로 배치 문제를 찾습니다. |
| Rust 빌드 없이 화면 구성 | `./rite mcp` | `guide`로 규칙을 읽고 `render`로 `main` 화면에 A2UI 메시지를 보냅니다. |
| 실제 입력 경로와 픽셀 검사 | 카운터 `--agent` 또는 `./rite mcp --render` | 포인터 입력, `screenshot`, `snapshot`, `diff`, `timeline`, `profile`을 사용합니다. |
| 앱이 허용한 작업만 실행 | [v3 데모](../samples/ai-native/README.ko.md) `--delegated` | 호스트가 부여한 권한으로 동작을 요청하고 결과를 조회합니다. Homi는 `render`를 제공하고 오픈 시네마는 제공하지 않습니다. |

연결할 때 `tools/list`로 인자 형식을 읽고 `capabilities`로 현재 모드와 도구를 확인합니다. 두 위임 데모에서 `profile`은 도구 목록에 없으며 직접 호출해도 `permission_denied`가 반환됩니다. `act`의 ID 기반 클릭에는 `ui.self`가, 좌표 입력에는 추가로 `input.inject`가 필요합니다. 호스트 정책은 개별 대상도 검사합니다.

## 재현 가능한 작업 순서

1. [공개 API](../app/llms.txt)에서 사용할 속성과 콜백을 확인하고, 입력 대상과 결과를 읽을 요소에 서로 다른 `id`를 부여합니다.
2. 앱 디렉터리에서 `./rite tree --limit 12 --json`으로 필요한 ID를 확인합니다. 이미 알고 있다면 `./rite inspect --id count --json`처럼 한 노드만 읽습니다.
3. `expect`로 조작 전제와 결과를 확인합니다. 성공한 화면 전체가 필요 없을 때는 `--compact`를 붙입니다.

[새로 만든 카운터](../README.ko.md#빠른-실행)에서 다음 명령을 실행합니다. 표준 입력의 JSON은 MCP `act`의 인자로도 사용할 수 있습니다.

```sh
./rite check --steps - --compact --json <<'JSON'
{"steps":[
  {"expect":{"id":"count","name":"0"}},
  {"click":"add"},
  {"expect":{"id":"count","name":"1"}}
]}
JSON
```

성공한 `act` 결과에는 `completed`가 3, `expectations`가 2로 표시됩니다. `click`은 접근성 동작입니다. 가려진 버튼, 호버와 누름, 손을 뗀 위치는 [렌더링 모드의 포인터 입력](rite-cli.ko.md#실제-포인터-경로-검사)으로 확인합니다.

## 어떤 값을 검사할지 고르기

| 조건 | 관찰하는 값 |
| --- | --- |
| `name` | 화면 읽기 도구에 노출되는 이름이나 레이블 |
| `value` | 입력 컨트롤의 접근성 값. 비밀번호는 마스킹된 값만 비교합니다. |
| `enabled` | 활성화 여부 |
| `checked` | 스위치나 체크 상자의 선택 여부 |
| `present` | 현재 접근성 트리에 해당 ID가 있는지 여부 |

한 단계에서 조건 하나를 검사합니다. 모달이 열리면 배경 요소가 대상에서 빠집니다. 가상 목록에서 아직 생성되지 않은 행도 조회되지 않습니다. `present: false`만으로 원본 데이터의 삭제 여부를 판단할 수 없습니다.

## 실패 지점에서 확인하기

- 단계 형식에 오류가 있으면 조작을 시작하기 전에 거부합니다. 실행 도중 기대값이 틀리면 이후 단계를 멈춥니다. `failedStep`은 1부터 세며 `completed`는 완료한 단계 수입니다.
- 대상이 중복되면 `candidates`로 위치를 좁혀 ID를 수정합니다. 기대값 오류는 `field`, `expected`, `actual`과 소스 위치를 확인합니다. 비밀번호 관련 오류에서는 비교값을 생략합니다.
- 앞서 실행한 동작의 외부 효과는 남을 수 있습니다. `./rite check`는 호출마다 새 앱을 실행하므로 저장이나 전송을 다시 요청하기 전에 결과를 확인합니다.
- 전환 도중의 위치는 [타임라인](rite-cli.ko.md#전환-중간-시점-확인), 화면의 픽셀 변화는 [이미지 비교](rite-cli.ko.md#화면-변경-비교)로 검사합니다. 캡처에는 일반 텍스트와 이미지 속 정보가 남을 수 있습니다.

## Rust 테스트와 메시지 기반 화면

앱 테스트에서는 `Act::Expect("count".into(), Expect::Name("1".into()))`처럼 같은 조건을 표현합니다. [입력 예제](../app/examples/agent.rs)의 `note`처럼 편집 가능한 필드는 `Expect::Value`를 사용합니다.

[A2UI 메시지](../app/agent-guide.md)는 `root`부터 자식 ID를 참조합니다. 모든 조각을 보낸 뒤 `check`로 누락된 참조를 확인하고 `updateComponents`로 보완합니다. `updateDataModel`에는 `path`와 `value`가 모두 필요합니다. 빈 경로는 모델 전체를 교체하고 명시적 `null`은 값을 삭제합니다.

Rust에서는 `AgentUi::unresolved()`로 미해결 참조를, `Harness::check()`로 화면 배치와 접근성 문제를 검사합니다. 앱 전용 컴포넌트는 `#[derive(Contract)]`로 필드에 대응하는 카탈로그 항목을 만들 수 있습니다. [기본 카탈로그](../app/agent-catalog.json)의 항목과 실제 앱이 등록한 항목은 다를 수 있습니다.

## 앱별 검증 규칙

카탈로그가 필드 이름과 타입, 필수값을 검사합니다. 별점은 0~5 사이의 정수여야 한다는 조건처럼 타입만으로 표현하기 어려운 규칙은 컴포넌트 등록 시 추가합니다.

```rust
let rating = Entry::of::<Rating>().validate(|name, value| {
    if name == "stars" && !value.as_u64().is_some_and(|n| n <= 5) {
        return Err(("expected 0 to 5 whole stars", r#"use "stars": 3"#));
    }
    Ok(())
});
let catalog = Catalog::standard().with(rating);
```

메시지에 별점을 직접 잘못 입력하면 해당 메시지를 거절하고 이전 화면을 유지합니다. 바인딩한 데이터가 나중에 범위를 벗어나면 해당 컴포넌트는 값이 수정될 때까지 표시하지 않습니다. 에이전트는 `messages[].error`에서 필드 경로와 원인, 수정 예시를 확인할 수 있습니다.

저장소 루트에서 [에이전트 회귀 테스트](../app/tests/agent.rs)를 실행합니다. 누락된 참조, 거절된 수정, 기대값 불일치 시 중단, 위 별점 규칙을 확인합니다.

```sh
cargo test --locked -p riteui --features agent --test agent
```

## 실행 중인 앱에 권한 위임하기

**v3 미리보기**에는 버전이 맞는 Rust SDK와 위임을 설정한 앱이 필요합니다. 현재 `./rite setup`으로 설치하는 r2에는 이 API가 없습니다. v3 SDK에서 `./rite api PolicyGate Lease PiP Contract`로 관련 API를 조회할 수 있습니다.

### Homi에서 결과까지 확인하기

[데모를 빌드](../samples/ai-native/README.ko.md)한 뒤 `iot-home --delegated`에 연결합니다. 다음 표는 같은 세션에서 순서대로 보낼 MCP `tools/call`의 `name`과 `arguments`입니다. 예시의 `264`는 첫 요청이 반환한 `structuredContent.window` 값으로 바꾸세요.

| name | arguments | 확인할 결과 |
| --- | --- | --- |
| `present` | `{"role":"assistant","action":"open"}` | 호스트가 화면에 맞게 조정한 `bounds`와 창 ID를 반환합니다. |
| `tree` | `{"id":"power-1","depth":0}` | 기본 창의 무드등이 `checked: true`입니다. |
| `act` | `{"window":264,"steps":[{"click":"lamp-toggle"}]}` | 보조 창에서 조명을 끕니다. |
| `act` | `{"steps":[{"expect":{"id":"power-1","checked":false}}]}` | 기본 창에도 결과가 반영돼 기대값 검사가 통과합니다. |
| `act` | `{"steps":[{"click":"power-2"}]}` | 에어컨 제어는 `permission_denied`로 거부되고 스위치는 켜진 상태입니다. |
| `present` | `{"role":"assistant","action":"close","window":264}` | 닫은 창 ID를 다시 조회하면 `unknown_window`가 반환됩니다. |

`window`를 생략하면 위의 `tree`와 `act`는 기본 창을 대상으로 합니다. 도어록 ID `power-7`에 대한 클릭 요청은 대상 탐색 전에 `confirmation_required`로 중단됩니다. 데모는 이 요청에 대해 승인 창을 띄우거나 잠금을 해제하지 않습니다. Homi는 가상 기기를 사용합니다.

### 임시 변경과 창의 수명

`lease`에는 `ui.overlay` 권한이 필요합니다. `ttlMs`로 지속 시간(1~60,000ms)을 정하고, 같은 대상과 속성에 `value: null`을 보내면 조기에 해제할 수 있습니다.

- **제안과 편집** — 데이터 제안에는 `ui.render`도 필요합니다. Homi의 `note` 화면에서 `/text`에 제안이 표시되는 동안 입력한 값은 해제 후에도 남습니다. 목록이 재정렬되는 문서에는 `AgentUi::replace_document_preserving_edits`를 사용합니다. 이전·새 목록 모두에서 문자열이나 숫자 `id`가 유일하고 값의 타입이 같아야 편집이 해당 항목을 따라갑니다.
- **화면 효과** — 두 데모는 `dim`으로 화면 일부를 어둡게 했다가 해제하거나 만료시킨 뒤 `diff`로 기준 화면과 다른 픽셀이 0개인지 검사합니다.
- **창 선택** — `App::presentation`은 역할당 한 창을 등록합니다. 오픈 시네마는 `App::presentations`로 PiP를 두 개까지 허용합니다. 세 번째 창을 요청하면 `presentation_limit`, 두 창 중 어느 것을 닫을지 지정하지 않으면 `window_required`가 반환됩니다. 두 데모는 `LocalDisplay`로 앱이 지정한 영역 안에 창을 배치합니다. 다른 앱의 창을 조작할 수 있는 OS 권한은 부여하지 않습니다.
- **동시에 들어온 요청** — 같은 요소의 `bounds`나 같은 데이터 경로에 여러 제안이 겹치면 호스트가 정한 우선순위를 따릅니다. 높은 우선순위의 제안이 해제되면 아직 유효한 다음 제안이 표시됩니다.
- **음량 조절** — `AudioService`를 연결한 앱에서는 `media.session` 권한을 추가로 받아 `duck`으로 해당 세션의 음량을 일시적으로 낮출 수 있습니다. 데모 영상은 무음입니다.
- **회수** — 위임이 만료되거나 철회되면 해당 연결의 임시 효과와 보조 창을 정리합니다. 이미 실행한 명령의 결과는 남습니다. 예를 들어 임시 제안을 해제해도 앞서 끈 조명은 꺼진 상태입니다.

### 제품에서 호스트가 맡는 일

[샘플 정책](../samples/ai-native/host.rs)은 데모를 실행한 프로세스에 5분간 권한을 줍니다. 제품에서는 호스트가 호출자를 인증하고 `InvocationContext`를 발급해 `App::delegated_agent`에 전달합니다. `PolicyGate::verify`로 대상과 동작을 검사하고, 조건이 바뀌면 `active`가 읽는 상태를 갱신한 뒤 `Revocation::notify()`로 대기 중인 요청을 깨웁니다. 사용자 확인과 최종 명령 승인도 호스트에서 처리합니다. [Homi 명령 검사](../samples/iot-home/src/ui/delegated.rs)는 `InvocationContext::current()`로 호출자를 확인합니다.

`#[derive(Contract)]`로 정의한 컴포넌트에는 `#[contract(Overlay)]`처럼 추가 권한을 지정할 수 있습니다. 이 경우 화면을 작성하는 권한만 가진 연결은 해당 컴포넌트를 만들 수 없습니다. 화면 캡처에는 별도의 `screen.capture` 권한이 필요합니다. [검증 스크립트](../samples/ai-native/verify.py)는 도구 목록과 실제 호출 권한이 일치하는지도 확인합니다.
