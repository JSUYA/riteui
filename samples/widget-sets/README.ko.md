# 위젯 세트 갤러리

[English](README.md) · **한국어**

앱을 빌드할 때 위젯 세트 하나를 선택합니다. Tizen 11 에뮬레이터에서는 1920 × 1080 전체 화면으로 열립니다.
하단 내비게이션 바 위로 모든 위젯이 한 번에 보입니다. 목록처럼 스크롤을 지원하는 위젯 안에서만 스크롤됩니다.

| Cargo 기능 | 표시 위젯 수 | Agent Catalog 항목 수 | Tizen 화면 |
| --- | ---: | ---: | --- |
| `standard` (기본값) | 34 | 20 | [Default](default.png) |
| `ink` | 35 | 21 | [Ink](ink.png) |
| `ink-controls` | 6 | 6 | 레이아웃, 텍스트와 컨트롤 3개 |

Default와 Ink는 공통 위젯 34개를 7열 5행의 같은 위치에 배치합니다. Ink의 마지막 칸에는 `InkBadge`가 추가됩니다.
샘플의 `ink`는 [Ink 패키지](../../widgetset/README.ko.md)의 `standard` 기능을 켭니다.
경량 빌드인 `ink-controls`에는 Column, Row, Text, Button, Switch, ProgressIndicator만 포함됩니다.
Agent Catalog에는 A2UI 계약이 있는 위젯만 등록됩니다. Ink는 앱과 같은 카탈로그를 통해
[텍스트](src/reading.json)를 [배지](src/badge.json)로 교체합니다.

대화상자와 토스트는 축소된 미리보기를 누르면 실제로 열립니다.
플랫폼 위젯은 [로컬 샘플 호스트](../ui_gallery/src/demos/hosts.rs), 동영상용 이미지 시퀀스,
앱에서 만든 미디어 프레임, 요청 시 렌더링하는 GL 표면을 사용합니다. 외부 서비스 연결은 필요 없습니다.

## 빌드와 조회

[공유 엔진 빌드 환경](../../docs/shared-engine.ko.md)과 SDK 버전에 맞는 엔진 소스를 준비하고 SDK 루트에서 실행합니다.
Tizen은 Core Wayland가 포함된 SDK를 사용합니다. 다시 빌드하면 같은 경로에 결과가 덮어써집니다.

```sh
./rite build -d tizen samples/widget-sets --arch x86_64 --engine ../riteui-engine --no-sign
./rite build -d tizen samples/widget-sets --arch x86_64 --engine ../riteui-engine --no-sign --no-default-features --features ink
```

Linux에서 창을 열려면 `"$app"`을 실행합니다. 다음 빌드를 시작하기 전에 현재 앱을 검증합니다.

```sh
./rite build -d linux samples/widget-sets --engine ../riteui-engine
app=target/linux/packages/shared/widget-sets/bin/widget-sets
./rite catalog --app "$app" --json
python3 samples/widget-sets/test_tools.py "$app" --check-engine

./rite build -d linux samples/widget-sets --engine ../riteui-engine --no-default-features --features ink
./rite catalog --app "$app" --schema
python3 samples/widget-sets/test_tools.py "$app" --single ink --check-engine
```

`ink-controls`를 확인할 때는 `--features`와 `--single` 값을 모두 바꿉니다.
테스트는 `./rite widgets list`와 화면의 위젯 목록을 대조하고 한 프레임에서 타일의 경계와 겹침,
카탈로그, [공통 컨트롤](steps.json)과 [선택 및 대화상자 동작](gallery-steps.json)을 검사합니다. Linux에서 공유 엔진을 소스로 빌드할 때
`--check-engine`을 추가하면 `nm`으로 선택 모듈의 포함 여부도 확인합니다. 미리 빌드한 전체 엔진에서는 이 옵션을 생략합니다.
