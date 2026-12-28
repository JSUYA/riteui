# 에이전트가 화면 동작을 검증하는 방법

[English](agent-contracts.md) · **한국어**

조작 전제와 기대 결과를 한 시나리오에 저장하면 사람과 에이전트가 같은 검사를 반복할 수 있습니다. 아래 예제는 [RiteUI CLI](rite-cli.ko.md)와 앱이 제공하는 표준 입출력 MCP를 사용합니다.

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
- 앞서 실행한 동작의 외부 효과는 남을 수 있습니다. `check`는 호출마다 새 앱을 실행하므로 저장이나 전송을 다시 요청하기 전에 결과를 확인합니다.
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
