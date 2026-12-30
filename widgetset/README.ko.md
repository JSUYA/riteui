# 로컬 위젯 세트

[English](README.md) · **한국어**

| 프로젝트 | 기본 구성 | 선택 빌드 |
| --- | --- | --- |
| [default](default/Cargo.toml) | 기존 Rust 컴포넌트와 전체 렌더러 | 기본 레이아웃과 텍스트에 필요한 기능을 추가 |
| [ink](ink/Cargo.toml) | InkBadge를 포함한 7개 | `standard`를 추가해 35개를 모두 사용하거나 기능별로 선택 |

각 폴더는 자체 Cargo 프로젝트이며 서로 의존하지 않습니다. 두 프로젝트 모두 `publish = false`입니다.
앱과 같은 `riteui/app`을 사용합니다. 고정 배포본 r5와 같은 소스로 빌드한 공유 엔진에서
모두 사용할 수 있습니다. [샘플 앱](../samples/widget-sets/README.ko.md)은 빌드할 때 선택한 세트의 위젯 전체를 한 화면에 보여줍니다.

[`./rite widgets list`와 `./rite new reader --widget-set ink`](../docs/rite-cli.ko.md#위젯-세트-선택)로 시작하세요.

## 기존 앱에 포함

SDK 내부 `samples/my-app`을 기준으로 한 예입니다. 경로는 앱의 Cargo.toml 기준으로 조정합니다.

```toml
[dependencies]
riteui = { path = "../../app", default-features = false, features = ["agent"] }
riteui-ink = { path = "../../widgetset/ink", default-features = false, features = ["button", "badge", "agent"] }
```

Rust 화면에서는 `App::new(Home).widget_set(riteui_ink::widget_set())`을 사용합니다.
에이전트를 사용하지 않으면 두 의존성의 `agent`를 생략합니다. 에이전트 화면에서는
같은 세트로 카탈로그와 앱을 구성합니다.

```rust
use riteui::{agent::AgentUi, prelude::*};

let set = riteui_ink::widget_set();
let ui = AgentUi::with_catalog(set.try_catalog()?, |_| ());
let app = ui.app(ui.surface("main"));
```

세트 라이브러리의 `agent` 기능도 켜세요. `try_catalog()`는 등록이 빠지면 오류를 반환합니다.
`ui.app(root)`가 카탈로그의 위젯 세트를 적용하므로 같은 앱에 다시 설치하지 않습니다.
수동 설치 시 같은 세트 값을 재사용하세요. 이름이 같아도 별도로 등록한 세트는 Agent가 거부합니다.

위 구성의 활성 카탈로그는 Column, Row, Text, Button, InkBadge입니다.
Ink 패키지는 작은 앱을 위해 기본값을 7개로 유지합니다. 기본 기능에 `standard`를 추가하면
공통 위젯 34개와 전용 배지까지 35개를 사용합니다. 기본 기능을 끈 경우 `standard`와 `badge`를 함께 켜세요.
Ink 전체 샘플은 SDK와 `riteui-ink`만 사용합니다.

Ink는 버튼, 스위치, 진행 표시줄, 선택 컨트롤, 대화상자, 토스트에 스타일을 적용합니다.
전체 Agent Catalog에는 스타일이 바뀐 계약 7개와 추가된 InkBadge가 표시됩니다.
샘플은 입력 필드에도 Ink 팔레트를 적용합니다. 기본 세트는
`riteui-default`와 `riteui_default::widget_set()`으로 같은 방식으로 사용합니다.
Rust 전용 위젯이 자동으로 A2UI에 공개되지는 않습니다.

## 용량과 배포 경계

- `--link shared`에서 앱이 `riteui` 기본 기능을 끄고 위젯 세트를 참조하면 CLI가 Cargo에서
  대상 플랫폼과 앱의 실행 의존성에 활성화된 기능을 읽습니다. 개발·빌드 전용 의존성과 다른 앱에서만
  사용하는 세트는 제외합니다. 엔진을 소스로 빌드할 때 창과 접근성은 유지합니다.
  실행 의존성이 `riteui/full`을 켜면 전체 엔진을 사용합니다.
- 두 세트 모두 `default-features = false`를 지정하면 `chart`, `markdown`, `webview`를 따로
  선택할 수 있습니다. 이 기능들을 끄면 차트 입력 처리, Markdown 파서, WebView 타입과 호스트 처리가
  각각 엔진에서 빠집니다. 기존 `media` 그룹은 `webview`도 켭니다. `markdown`은 작업 목록에 필요한
  `lottie`를 함께 켭니다. Markdown이 없는 빌드에서 A2UI 기본 카탈로그의 Text는 서식 기호를 그대로 표시합니다.
- 명시적으로 지정한 기존 공유 엔진은 그대로 사용합니다. `--link platform`은 플랫폼에 설치한
  공통 전체 엔진을 사용합니다. 세트별 스타일과 추가 위젯은 앱 실행 파일에 링크됩니다.
  기본 컨트롤 동작과 공통 스타일 기본값은 엔진에 남습니다. 카탈로그 필터는 노출 범위를 제한합니다.
- 전용 데이터는 기능별 모듈 안에서 `include_bytes!`나 `include_str!`으로 포함합니다.
  [배지 메시지](../samples/widget-sets/src/main.rs)가 예입니다. 앱의 `assets/`는 통째로 복사됩니다.
  위젯 세트의 폴더나 전체 레지스트리는 앱에 복사하지 않습니다.

## 세트 추가

`widgetset/<이름>/` 아래에 `riteui-<이름>` 라이브러리를 만듭니다. Ink의 Cargo.toml처럼
`[package.metadata.riteui]`에 `widgetset`과 기능별 `components`를 작성합니다.
`base`는 항상 포함되는 항목입니다. `widget_set() -> WidgetSet`에서 스타일을 등록하고
`agent` 기능을 켰을 때만 계약을 추가합니다. 공용 엔진에 새 세트 의존성을 추가할 필요가 없습니다.
