# 오픈 시네마

[English](README.md) · **한국어**

영화와 시리즈 9편을 둘러보고 그중 4편의 짧은 클립을 재생하는 RiteUI 예제입니다. 배너, 작품 목록, 검색과 내 리스트를 이용할 수 있습니다. 라이브 탭에서는 로컬 영상으로 방송을 모의합니다.

PiP 재생과 탐색을 검증하는 [위임형 MCP 데모](../ai-native/README.ko.md)

![신텔 배너, 영화와 시리즈 탭, 두 줄의 작품을 보여 주는 오픈 시네마 홈](preview.png)

## 데스크톱 실행

[공통 빌드 환경](../../README.ko.md#빠른-실행)을 준비합니다. 영상 재생에는 `PATH`에서 실행할 수 있는 FFmpeg가 필요합니다. macOS에서는 `brew install ffmpeg`, Ubuntu에서는 `sudo apt install ffmpeg xdg-utils`로 설치할 수 있습니다. 저장소 루트에서 실행합니다.

```sh
cd samples/open-cinema
./rite dev
```

Tizen에서는 에뮬레이터의 전체 화면으로 실행합니다. 1920×1080(16∶9)에서 하단 시스템 버튼 위로 조작부를 배치합니다.

데스크톱 기본 창은 1440×900포인트입니다. Rust 파일을 저장하면 변경 사항을 반영합니다. 실행한 터미널에서 `q` 또는 `Ctrl+C`로 종료합니다. 아래 명령은 모두 `samples/open-cinema`에서 실행합니다.

```sh
cargo run --locked --release -- --fullscreen
```

## Tizen 빌드 및 실행

[Tizen MM Player](src/player/tizen.rs)가 MP4와 MPEG-TS를 디코딩합니다. 프레임 콜백에서 `libSDL2` 없이 순수 Rust로 패딩 없는 I420/NV12를 RGBA로 변환하고 UI 스레드에서 최신 프레임을 `MediaSurface`에 전달합니다. Tizen에서는 FFmpeg가 필요 없습니다. 아래 표의 HLS 두 항목은 Tizen에서 `bunny.ts`를 직접 엽니다. 라이브는 현재 시각에 맞춰 시작하고 28초마다 반복합니다.

Tizen 패키징에 필요한 파일은 [`tizen/`](tizen/) 아래에 있습니다.

- [`tizen/tizen-manifest.xml`](tizen/tizen-manifest.xml) — 패키지 ID(`org.riteui.opencinema`), 실행 파일(`open-cinema`), 앱 이름, 런처 아이콘 설정
- [`tizen/project_def.prop`](tizen/project_def.prop) — 기본 타깃 설정(`ARCH`, `API_VERSION`, `PROFILE`)
- [`tizen/shared/res/ic_launcher.png`](tizen/shared/res/ic_launcher.png) — 홈스크린 앱 아이콘
- [`tizen/.gitignore`](tizen/.gitignore) — `tizen/build/`의 중간 파일과 생성된 `.tpk` 제외

Linux x86-64 사전 준비:

- Tizen Core Wayland 루트스트랩이 포함된 Tizen 11 이상 SDK(`~/tizen-studio` 또는 `~/.tizen-extension-platform/server/sdktools/data` 외 경로에 설치한 경우 `TIZEN_SDK` 설정) 및 서명 프로필
- 대상 아키텍처용 Rust 타깃(`rustup target add aarch64-unknown-linux-gnu`, 32비트 ARM은 `armv7-unknown-linux-gnueabi`, 에뮬레이터는 `x86_64-unknown-linux-gnu`)
- 형제 경로의 RiteUI 엔진 소스 체크아웃(또는 `RITEUI_ENGINE_DIR` 설정)

`samples/open-cinema`에서 실행합니다.

```sh
# TPK 빌드 및 서명 (출력: tizen/build/org.riteui.opencinema-arm64.tpk)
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
sdb install tizen/build/org.riteui.opencinema-arm64.tpk
sdb shell app_launcher -s org.riteui.opencinema
```

Tizen 11 이상에서 Tizen Core Wayland(`libtizen-core-wl`)와 EGL/OpenGL ES 3을 사용합니다. 시스템 태스크바 Back(`XF86Back`) 또는 `Escape` 키를 누르면 재생 종료 → 상세 화면 닫기 → 홈 탭 복귀 순으로 이동하고 홈 화면에서 앱을 정상 종료합니다.

## 직접 해 보기

1. 홈의 화살표 또는 점을 눌러 추천작을 바꿉니다. **재생**으로 바로 보거나 **상세 정보**에서 줄거리와 이용 조건을 확인합니다.
2. 영화와 시리즈 탭에서 포스터를 선택합니다. 시리즈 상세에서는 다른 에피소드로 이동할 수 있습니다. 돋보기에서 한글 제목, 영문 제목, 장르로 검색합니다.
3. **+**를 누르면 내 리스트에 담깁니다. 체크 표시를 누르면 빠집니다. 게스트 목록은 앱을 닫을 때까지만 유지됩니다.
4. **라이브 → 실시간 시청**을 누르면 로컬 테스트 방송의 현재 구간부터 재생합니다. 생방송에는 일시 정지와 탐색 기능을 표시하지 않습니다.

| 재생 방식 | 작품 | 동작 |
| --- | --- | --- |
| 로컬 MP4 | 신텔, 강철의 눈물, 카미난데스 3 | 28초 무음 발췌 |
| HLS VOD | 빅 벅 버니 | 1초 단위로 탐색할 수 있는 28초 무음 발췌 |
| HLS LIVE | 버니 라이브 | 같은 영상을 반복 송출하며 5초 분량의 재생 목록을 매초 교체 |
| 공식 상영 페이지 | 스프링, 스프라이트 프라이트, 카미난데스 2, 윙 잇!, 커피 런 및 위 4편 | 버튼을 눌렀을 때 기본 브라우저에서 제작사 페이지를 엽니다. 인터넷이 필요합니다. |

로컬 주문형 영상에서는 재생 막대를 누르거나 드래그해 이동합니다. 스페이스로 일시 정지와 재생을 전환하고 좌우 화살표로 10초씩 이동합니다. 왼쪽 위 화살표나 Esc로 돌아갑니다.

[작품 정보](src/catalog.rs)와 [미디어 출처 및 라이선스](ASSETS.ko.md)에서 원작자와 사용 범위를 확인할 수 있습니다. 예제 클립과 이미지는 저장소에 포함됩니다. 앱은 [빌드한 샘플의 `assets/` 경로](src/catalog.rs)에서 파일을 읽습니다. 로컬 재생은 오프라인으로 동작하며 공식 상영 페이지를 열 때 인터넷이 필요합니다.

## 구현 살펴보기

데스크톱 [디코더](src/media.rs)는 FFmpeg가 읽을 수 있는 프로토콜을 `file`로 제한합니다. [플레이어](src/player.rs)는 최대 두 프레임을 대기시키고 24fps를 기준으로 RGBA 영상을 `MediaSurface`에 전달합니다. 탐색하거나 재생 화면을 닫으면 기존 디코더를 회수합니다.

## 화면 속 화면 (Picture-in-Picture, PiP)

오픈 시네마는 `App::presentations`와 `present` 도구(`role: "pip"`)로 독립적인 PiP 재생 창을 최대 두 개까지 열 수 있으며, `DisplayArbiter`(`LocalDisplay`)가 앱 작업 영역에 맞게 크기와 위치를 조정합니다.

- 각 PiP 창은 고유 `window` ID로 제어되므로 한 영상을 멈추거나 탐색하는 동안 다른 영상을 독립적으로 재생할 수 있으며, 기본 창의 재생을 종료해도 PiP 재생이 유지됩니다.
- 세 번째 PiP 창을 요청하면 `presentation_limit`이 반환되고, 두 창이 열린 상태에서 ID 없이 닫기를 요청하면 `window_required`가 반환됩니다.
- Linux x86_64에서 `./rite setup`으로 엔진 r3를 설치한 뒤 [위임형 MCP 데모 안내](../ai-native/README.ko.md)에 따라 앱을 빌드하고 `--pip-only`로 검증합니다.

## 에이전트로 검증

```sh
cargo build --locked --features agent
app="${CARGO_TARGET_DIR:-target}/debug/open-cinema"
./rite check --app "$app" --steps steps.json --compact --json
./rite check --app "$app" --render --steps pointer.json --compact --json
python3 test_tools.py "$app" -v
cargo test --locked --features agent -- --test-threads=1
```

- [상태 검사](steps.json)는 36단계에서 15개 조건을 확인합니다. [포인터 검사](pointer.json)는 누름과 해제, 드래그를 재생합니다.
- [렌더링 테스트](test_tools.py)는 FFmpeg로 실제 영상 픽셀 변화와 일시 정지, 탐색, 디코더 오류 복구를 확인합니다. 라이브 검사는 한 주기를 넘겨 약 32초간 실행합니다. 공식 상영 페이지는 열지 않습니다.
- [에이전트 작업 기록](AGENT_LOG.ko.md)에 입력과 화면을 대조해 찾은 문제를 정리했습니다. [목록 스크롤](scroll.json)과 [화면 전환](profile.json)은 [성능 측정](../../docs/renderer-performance.ko.md)에 사용합니다.

### Retina 화질과 재생 위치

![오픈 시네마 로고와 탭. 왼쪽은 1배율 캡처를 두 배로 확대한 결과이고 오른쪽은 2배율 렌더링입니다.](preview-retina.png)

2배율에서 기본 창은 2880×1800픽셀로 그립니다. 글자와 SVG는 출력 크기에 맞춰 그리며 포스터와 영상의 선명도는 원본 해상도에 따라 달라집니다. 아래 검사는 실제 2배율 화면에서 창 크기와 재생 막대 드래그를 확인합니다. `RITEUI_TEST_SCALE`은 테스트가 기대하는 배율입니다.

```sh
cargo build --locked --features agent
RITEUI_TEST_SCALE=2 python3 test_tools.py "${CARGO_TARGET_DIR:-target}/debug/open-cinema" -v \
  OpenCinema.test_agent_and_pointer_scenarios OpenCinema.test_hls_seek_while_paused_then_replay_in_resized_window
```

[Retina 측정 결과](AGENT_LOG.ko.md#retina-창에서-다시-확인한-결과)와 같은 크기에서 다시 측정하려면 [1920×1280포인트 창의 측정 명령](../../docs/renderer-performance.ko.md#실제-창에서-다시-측정하기)을 사용합니다.
