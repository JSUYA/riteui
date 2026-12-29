# 기본 세트와 Ink 비교

[English](README.md) · **한국어**

| 기본 세트 | Ink |
| --- | --- |
| ![파란색 버튼과 스위치가 있는 독서 목표 화면](default.png) | ![짙은 녹색 버튼과 민트색 배지가 있는 같은 화면](ink.png) |

기본 세트는 [기존 Rust 위젯](../../README.ko.md#지원-컴포넌트)을 그대로 제공합니다.
[Ink 라이브러리](src/lib.rs)는 버튼, 스위치, 진행 표시줄에 기본 스타일을 적용하고
`InkBadge`를 추가합니다. [같은 A2UI 화면](src/reading.json)을 열고 Ink에서만
[배지 하나](src/badge.json)를 교체합니다. 세트 이름과 에이전트 컴포넌트 수는 앱이 카탈로그에서 읽습니다.

## 빌드와 조회

`feat/widget-sets` 브랜치의 두 저장소를 나란히 두고 SDK 루트에서 실행합니다.
일반 `./rite setup`에 고정된 r3 바이너리에는 이 API가 없습니다.
[Linux 공유 엔진 빌드 환경](../../docs/shared-engine.ko.md)을 사용합니다.

```sh
./rite build -d linux samples/widget-sets --engine ../riteui-engine
app=target/linux/packages/shared/riteui-ink/bin/riteui-ink
./rite catalog --app "$app" --json
RITEUI_WIDGET_SET=ink ./rite catalog --app "$app" --json
RITEUI_WIDGET_SET=ink ./rite catalog --app "$app" --schema > ink.json
python3 samples/widget-sets/test_tools.py "$app"
```

창을 열려면 `"$app"` 또는 `RITEUI_WIDGET_SET=ink "$app"`을 실행합니다.
`RITEUI_WIDGET_SET`은 이 샘플이 시작할 때 읽는 값입니다. 지정하지 않으면 `default`입니다.
테스트는 두 세트에 [같은 입력](steps.json)을 보내고 세 컨트롤을 개별 캡처해 비교합니다.
기본 세트에서 전용 배지를 거부하는지도 검사합니다.

Tizen 11 x86_64 에뮬레이터용 빌드에는 Core Wayland가 포함된 SDK가 필요합니다.

```sh
./rite build -d tizen samples/widget-sets --arch x86_64 --engine ../riteui-engine --no-sign
```

## 다른 앱에 포함

앱의 Cargo 의존성에 `riteui-ink = { path = "../widget-sets" }`를 추가합니다.
경로는 SDK의 다른 샘플에서 참조할 때의 예입니다. Rust 화면은
`App::new(Home).widget_set(riteui_ink::ink())`로 시작합니다.
에이전트 화면은 [샘플](src/main.rs)처럼 카탈로그에서 동일한 세트를 가져옵니다.

```rust
let ui = AgentUi::with_catalog(riteui_ink::ink().catalog(), |_| ());
let app = App::new(ui.surface("main")).widget_set(ui.catalog().widget_set());
```

MCP `guide`가 보고하는 항목은 해당 빌드와 앱이 A2UI에 공개한 계약입니다.
미디어 호스트 등 Rust 전용 위젯은 포함하지 않습니다. `styled`는 기존 계약을 유지하고
`added`와 `replaced`는 각각 추가와 교체를 표시합니다. 스키마를 함께 받으려면
`{"schema":true}`를 전달합니다. 위임된 연결에는 렌더링 권한이 필요합니다.
