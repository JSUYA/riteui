# 기본 세트와 Ink 비교

[English](README.md) · **한국어**

| 기본 세트 | Ink |
| --- | --- |
| ![파란색 버튼과 스위치가 있는 독서 목표 화면](default.png) | ![짙은 녹색 버튼과 민트색 배지가 있는 같은 화면](ink.png) |

기본 세트는 [기존 Rust 위젯](../../README.ko.md#지원-컴포넌트)을 그대로 제공합니다.
[Ink 라이브러리](../../widgetset/ink/src/lib.rs)는 버튼, 스위치, 진행 표시줄에 기본 스타일을 적용하고
`InkBadge`를 추가합니다. [같은 A2UI 화면](src/reading.json)을 열고 Ink에서만
[배지 하나](src/badge.json)를 교체합니다. 세트 이름과 에이전트 컴포넌트 수는 앱이 카탈로그에서 읽습니다.

## 빌드와 조회

`feat/widget-sets` 브랜치의 두 저장소를 나란히 두고 SDK 루트에서 실행합니다.
`./rite setup`에 고정된 r5 바이너리에도 이 API가 있습니다. 아래 공유 빌드에는 엔진 체크아웃이 필요합니다.
[Linux 공유 엔진 빌드 환경](../../docs/shared-engine.ko.md)을 사용합니다.

```sh
./rite build -d linux samples/widget-sets --engine ../riteui-engine
app=target/linux/packages/shared/widget-sets/bin/widget-sets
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

## 한 세트만 빌드

기본 비교 앱에는 두 세트가 들어갑니다. 같은 출력 경로에 Ink 전용 앱을 빌드하려면 다음을 실행합니다.

```sh
./rite build -d linux samples/widget-sets --engine ../riteui-engine --no-default-features --features ink
./rite catalog --app "$app" --json
python3 samples/widget-sets/test_tools.py "$app" --single ink
```

| Cargo 기능 | 활성 카탈로그 | 비고 |
| --- | --- | --- |
| `standard` | 기본 20개 | Ink 의존성 제외 |
| `ink` | 7개 | 레이아웃과 텍스트 3종, 컨트롤 3종, 배지 |
| `ink-controls` | 6개 | 배지 구현과 JSON도 제외 |

빌드 명령의 `--features`와 테스트의 `--single`에 같은 값을 사용합니다.
Tizen에도 동일한 옵션을 붙일 수 있습니다. 빌드에서 빠진 세트는 환경 변수로 활성화할 수 없습니다.
[세트별 패키지와 앱 연동](../../widgetset/README.ko.md)을 참고하세요.

Linux에서 공유 엔진을 소스로 빌드한 경우 테스트에 `--check-engine`을 붙이세요.
`nm`으로 전체 빌드에 Markdown 파서, 차트, WebView 심볼이 있고 두 Ink 전용 빌드에서
빠졌는지 확인합니다. 미리 빌드한 전체 엔진은 카탈로그를 제한해도 이 모듈들을 포함할 수 있어
그 경우에는 이 옵션을 생략합니다.
