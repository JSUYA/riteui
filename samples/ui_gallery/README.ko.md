# RiteUI Gallery

[English](README.md) · **한국어**

RiteUI의 [공개 위젯 33종](../../app/llms.txt)을 한곳에서 살펴볼 수 있습니다. 이 중 24종은 카드에 실제 위젯을 표시합니다. 카드를 열면 위젯을 조작하고 이벤트와 실행 중인 Rust 함수의 소스 코드를 확인할 수 있습니다. 화면 전환, 대화상자 두 종류, 토스트, 미디어와 플랫폼 위젯 5종은 상세 화면에서만 실행합니다.

**API 활용 예제**에는 `List::grid`, 배치, 입력 이벤트, 모션 등 6개 예제를 따로 모았습니다. 카테고리 탐색과 예제별 코드 보기는 [Flutter Gallery](https://github.com/flutter-team-archive/gallery)를 참고했습니다. 그림과 Lottie 파일은 이 샘플에 포함되어 있습니다.

![왼쪽 카테고리와 카드에 표시된 RiteUI 위젯 미리보기](preview.png)

## 실행

[공통 빌드 환경](../../README.ko.md#빠른-실행)을 준비하고 저장소 루트에서 실행합니다.

```sh
cd samples/ui_gallery
./rite dev
```

Tizen에서는 전체 화면으로 실행합니다. 처음에는 **전체 보기**에 포커스가 있고, 상세 화면의 입력란을 누르면 화면 키보드가 열립니다. 이전 버전의 Tizen 11 에뮬레이터 화면은 [검증 기록](AGENT_LOG.ko.md#tizen-11)에서 볼 수 있습니다.

Rust 파일을 저장하면 다시 빌드합니다. 실행한 터미널에서 `q` 또는 `Ctrl+C`로 종료합니다. 데스크톱 기본 창은 1360×900포인트입니다. 2배율 Retina 화면에서는 같은 창을 2720×1800픽셀로 렌더링합니다. [넓은 창](preview.png)에서는 왼쪽에 카테고리가 표시되고, [폭이 1000포인트 미만인 창](preview-compact.png)에서는 위쪽으로 이동합니다. 전체 화면은 `./rite dev -- --fullscreen`으로 엽니다.

아래 명령은 모두 `samples/ui_gallery`에서 실행합니다.

## Tizen 빌드 및 실행

Tizen 패키징에 필요한 파일은 [`tizen/`](tizen/) 아래에 있습니다.

- [`tizen/tizen-manifest.xml`](tizen/tizen-manifest.xml) — 패키지 ID(`org.riteui.gallery`), 실행 파일(`ui_gallery`), 앱 이름, 런처 아이콘 설정
- [`tizen/project_def.prop`](tizen/project_def.prop) — 기본 타깃 설정(`ARCH`, `API_VERSION`, `PROFILE`)
- [`tizen/shared/res/ic_launcher.png`](tizen/shared/res/ic_launcher.png) — 홈스크린 앱 아이콘
- [`tizen/.gitignore`](tizen/.gitignore) — `tizen/build/`의 중간 파일과 생성된 `.tpk` 제외

Linux x86-64 사전 준비:

- Tizen Core Wayland 루트스트랩이 포함된 Tizen 11 이상 SDK(`~/tizen-studio` 또는 `~/.tizen-extension-platform/server/sdktools/data` 외 경로에 설치한 경우 `TIZEN_SDK` 설정) 및 서명 프로필
- 대상 아키텍처용 Rust 타깃(`rustup target add aarch64-unknown-linux-gnu`, 32비트 ARM은 `armv7-unknown-linux-gnueabi`, 에뮬레이터는 `x86_64-unknown-linux-gnu`)
- 형제 경로의 RiteUI 엔진 소스 체크아웃(또는 `RITEUI_ENGINE_DIR` 설정)

`samples/ui_gallery`에서 실행합니다.

```sh
# TPK 빌드 및 서명 (출력: tizen/build/org.riteui.gallery-arm64.tpk)
./rite build -d tizen

# 연결된 Tizen 기기·에뮬레이터에 빌드·설치·실행
./rite run -d tizen

# 아키텍처, API 버전, 프로필, 서명, 기기 시리얼 지정 예시
./rite build -d tizen --arch arm64 --api 11.0 --sign platform
./rite build -d tizen --arch arm --api 11.0 --profile common
./rite build -d tizen --arch x86_64 --api 11.0
./rite run -d tizen -s <device-serial>
```

생성된 TPK를 수동으로 설치하고 실행하려면 다음 명령을 사용합니다.

```sh
sdb install tizen/build/org.riteui.gallery-arm64.tpk
sdb shell app_launcher -s org.riteui.gallery
```

Tizen 11 이상에서 Tizen Core Wayland(`libtizen-core-wl`)와 EGL/OpenGL ES 3을 사용합니다. 시스템 태스크바 Back(`XF86Back`)과 `Escape` 키로 열린 대화상자를 닫거나 예제 화면에서 목록으로 돌아가고, 카탈로그 루트 화면에서는 앱을 정상 종료합니다.

## 직접 해 보기

1. **카테고리**를 선택해 예제를 둘러보세요. 카드의 북마크를 누르면 앱을 닫을 때까지 즐겨찾기에 저장됩니다.
2. **TextField**에서 **지우기**를 누르고 `한글 입력`을 입력해 보세요. 공백을 포함해 `5 / 24`가 표시되고, 이벤트 기록의 `on_change`에서 입력한 문구를 확인할 수 있습니다.
3. **PageView**에서 그림을 옆으로 밀어 보세요. **이벤트**에 최근 기록 32개가 최신순으로 표시됩니다. 연속으로 들어오는 같은 종류의 스크롤, 호버, 레이아웃 값은 마지막 값으로 갱신합니다. 드래그가 관성 없이 끝날 때는 `on_scroll_end`에서 이동 거리를 확인할 수 있습니다.
4. **소스 코드**에서 지금 실행 중인 예제의 Rust 함수를 읽어 보세요. 공통 스타일과 보조 함수는 [src](src/)에 있습니다. 예제의 상태를 그대로 두고 기록만 비우려면 휴지통을, 처음부터 다시 실행하려면 **초기화**를 누릅니다.
5. 오른쪽 위의 화살표는 전체 예제 등록 순서로 이동합니다. **목록으로**를 누르면 이전 카테고리와 스크롤 위치로 돌아갑니다.

| TextField · 한글 입력 | PageView · 두 번째 그림 |
| --- | --- |
| [![한글 입력 문구와 5 / 24 표시, on_change 이벤트](preview-text-field.png)](preview-text-field.png) | [![두 번째 그림으로 넘긴 뒤의 페이지 번호와 스크롤 이벤트](preview-events.png)](preview-events.png) |

| 분류 | 예제 | 확인할 동작 |
| --- | --- | --- |
| [입력과 선택](src/demos/controls.rs) | Button, IconButton, Checkbox, Switch, Radio, RadioGroup, ProgressIndicator | 길게 누르기, 비활성화, 다중 선택, 연속·구간·대기 표시 |
| [텍스트](src/demos/text.rs) | Text, TextField, TextEditor, Markdown | 링크 클릭, 커서와 선택, `#` 입력 거부, 글자 수 제한, 원문 편집 |
| [레이아웃](src/demos/layout.rs) | Row, Column, Flex, Grid, ZStack, Place | 정렬, 간격, 줄바꿈, 셀 병합, 쌓는 순서와 위치 변경 |
| [목록과 탐색](src/demos/lists.rs) | List, GridList, Section, ScrollView, PageView, NavigationStack | 1,000행에서 500번으로 이동, 가로 넘기기, 화면 진입과 이탈 |
| [알림과 대화상자](src/demos/feedback.rs) | Dialog, AlertDialog, Toast | 선택, 취소, 바깥 클릭, 뒤로 가기, 자동 숨김 |
| [이미지와 그래픽](src/demos/visual.rs) | Image, AnimatedImage, Lottie, Canvas, Chart | 확대, 로드 실패, 프레임 이동, 다시 그리기, 6가지 차트와 범례 선택 |
| [미디어와 플랫폼](src/demos/platform.rs) | MediaSurface, VideoPlayer, WebView, AppWidget, GlSurface | 프레임 전송, 재생 명령, 웹 페이지 입력과 콜백, 위젯 오류와 재시도, GL 렌더 요청 |
| [동작과 이벤트](src/demos/events.rs) | PointerEvents, DragDrop, Motion | 호버, 누름, 휠, 포커스와 키 입력, 타일 끌어 놓기, 전환 도중 방향 바꾸기 |

## 플랫폼 예제의 범위

- `MediaSurface`에는 앱이 생성한 RGBA 프레임을 보냅니다. `VideoPlayer`는 로컬 재생 객체로 준비 신호와 재생·일시 정지·정지 명령을 확인합니다. 실제 재생 상태에 따라 Lottie 미리보기가 움직이거나 멈춥니다. 영상 디코딩과 HLS 재생은 [오픈 시네마](../open-cinema/README.ko.md)에서 볼 수 있습니다.
- macOS에서 `WebView`를 열면 [Swift 도우미](src/demos/webkit.swift)가 WebKit으로 [로컬 HTML](assets/button.html)을 그립니다. Xcode 또는 Command Line Tools의 `/usr/bin/swift`가 필요합니다. 페이지의 버튼을 누르면 JavaScript가 보낸 횟수와 새 그림이 표시됩니다. 페이지를 닫으면 도우미도 종료됩니다. 이 예제는 버튼 하나로 구성된 로컬 페이지에 한정됩니다.
- 웹뷰 아래쪽 버튼은 모든 플랫폼에서 [로컬 호스트](src/demos/hosts.rs)로 웹 이벤트를 개별 시험합니다. 외부 사이트에 접속하지 않으며 **위치 요청**은 거부합니다. macOS 외 플랫폼에서는 이 이벤트 테스트만 제공됩니다.
- `AppWidget`은 로컬 공급자를 사용합니다. 위젯 자체를 눌러 연결하고 다시 눌러 그림을 바꿉니다. **오류**나 **중단**을 누른 뒤 위젯 또는 **재시도**를 누르면 다시 연결됩니다. 설치된 Tizen 위젯은 사용하지 않습니다.
- `GlSurface`는 렌더 요청과 호스트의 콜백 횟수를 보여 줍니다. 별도 셰이더는 사용하지 않습니다.

## 에이전트로 검증

```sh
cargo build --locked --features agent
app="${CARGO_TARGET_DIR:-target}/debug/ui_gallery"
./rite check --app "$app" --steps steps.json --compact --json
./rite check --app "$app" --render --steps pointer.json --compact --json
python3 test_tools.py "$app" -v
cargo test --locked --features agent -- --test-threads=1
```

- [상태 검사](steps.json)는 카테고리, 즐겨찾기, 초기화, 입력과 웹 메시지 등 36단계에서 12개 조건을 확인합니다. [포인터 검사](pointer.json)는 버튼을 눌렀다 놓고 페이지를 밀어 `2 / 3`이 표시되는지 확인합니다.
- [Rust 테스트](src/tests.rs)는 [공개 API](../../app/llms.txt)에서 컴포넌트와 콜백을 읽어 빠진 항목을 찾습니다. [렌더링 테스트](test_tools.py)는 접근성 트리에서 이벤트 기록을 읽고 링크, 저장 버튼과 애니메이션을 검사합니다.

## AI 에이전트로 문제 재현하기

스위치의 최종 값이 맞아도 전환 도중 손잡이가 튈 수 있습니다. 아래 명령은 손을 뗀 뒤 다섯 시점에서 가상 시계로 위치를 읽습니다.

```sh
./rite timeline --id toggle --frames 0,40,90,180,350 --steps - --json <<'JSON'
{"steps":[{"click":"open-Switch"},{"wait":260},{"press":"toggle"},{"release":"toggle"}]}
JSON
```

`results[0].samples`에서 각 시점의 `nodes[0].children[1].bounds[0]`이 손잡이의 x좌표입니다. 이 시나리오에서는 왼쪽으로 계속 이동해야 합니다. 다음 명령은 실제 창에서 스위치만 캡처합니다.

```sh
./rite screenshot --window --size 1920x1280 --id toggle --output target/toggle.png --steps - --json <<'JSON'
{"steps":[{"click":"open-Switch"},{"wait":350}]}
JSON
```

`frameInfo.logicalSize`는 창 크기이고 `pixelSize`는 그린 픽셀 수입니다. 2배율 화면에서 1920×1280포인트 창을 열면 3840×2560픽셀입니다. [검증 기록](AGENT_LOG.ko.md)에 스위치의 제출 간격과 페이지 드래그, 웹뷰·위젯의 화면 변화도 기록했습니다.

### 39개 예제 포인터 검사와 프레임 측정

```sh
cargo build --release --locked --features agent
app="${CARGO_TARGET_DIR:-target}/release/ui_gallery"
python3 verify_gallery.py "$app" target/gallery-offscreen
python3 verify_gallery.py "$app" target/gallery-window --window --size 1920x1280
```

[전체 검사](verify_gallery.py)는 카테고리와 각 카드를 포인터로 누릅니다. 첫 번째 Python 명령은 SDL 비표시 창에서, 두 번째는 실제 창에서 검사합니다. 실제 창 검사 중에는 창 크기를 유지하고 다른 입력을 보내지 마세요. 예제 누락이나 입력·상태·이벤트·배치 검사 실패 시 종료 코드가 0이 아닙니다.

출력 폴더에 예제별 PNG 두 장과 JSON을 남깁니다. `start`는 카드 진입, `action`은 예제 조작 구간입니다. 캔버스와 위젯 등은 조작 버튼을 제외한 영역의 그림이 바뀌었는지도 확인합니다. `work`와 `submissionInterval`의 해석은 [프레임 측정 안내](../../docs/rite-cli.ko.md#프레임-성능-측정)를 참고하세요.
