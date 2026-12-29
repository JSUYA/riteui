# Homi · IoT 홈 대시보드

[English](README.md) · **한국어**

거실, 침실, 다용도실, 현관의 기기 8대를 조작하는 터치 패널 예제입니다. 화면과 한국어 비서가 같은 기기 상태를 사용합니다. 센서와 사용 이력은 샘플 데이터이며 앱을 닫으면 등록과 조작 결과가 초기화됩니다.

조명 제어와 임시 메모를 검증하는 [위임형 MCP 데모](../ai-native/README.ko.md)

![방 사진 위의 기기 버튼과 오늘의 에너지 사용량을 보여 주는 홈 화면](preview.png)

## 실행

[공통 빌드 환경](../../README.ko.md#빠른-실행)을 준비하고 저장소 루트에서 실행합니다.

```sh
cd samples/iot-home
./rite dev
```

Tizen에서는 에뮬레이터의 전체 화면으로 실행합니다. 1920×1080(16∶9)에서 하단 시스템 버튼 위로 조작부를 배치합니다.

데스크톱 기본 창은 1920×1280포인트입니다. 다른 크기에서도 3∶2 비율을 유지합니다. Rust 파일을 저장하면 변경 사항을 반영합니다. 실행한 터미널에서 `q` 또는 `Ctrl+C`로 종료합니다. 아래 명령은 모두 `samples/iot-home`에서 실행합니다.

```sh
cargo run --locked --release -- --fullscreen
```

실행 파일을 다른 곳으로 옮길 때는 [assets/](assets/)도 그 옆에 복사합니다. [이미지와 애니메이션 출처](ASSETS.ko.md)

## Tizen 빌드 및 실행

Tizen 패키징에 필요한 파일은 [`tizen/`](tizen/) 아래에 있습니다.

- [`tizen/tizen-manifest.xml`](tizen/tizen-manifest.xml) — 패키지 ID(`org.riteui.iothome`), 실행 파일(`iot-home`), 앱 이름, 런처 아이콘 설정
- [`tizen/project_def.prop`](tizen/project_def.prop) — 기본 타깃 설정(`ARCH`, `API_VERSION`, `PROFILE`)
- [`tizen/shared/res/ic_launcher.png`](tizen/shared/res/ic_launcher.png) — 홈스크린 앱 아이콘
- [`tizen/.gitignore`](tizen/.gitignore) — `tizen/build/`의 중간 파일과 생성된 `.tpk` 제외

Linux x86-64 사전 준비:

- Tizen Core Wayland 루트스트랩이 포함된 Tizen 11 이상 SDK(`~/tizen-studio` 또는 `~/.tizen-extension-platform/server/sdktools/data` 외 경로에 설치한 경우 `TIZEN_SDK` 설정) 및 서명 프로필
- 대상 아키텍처용 Rust 타깃(`rustup target add aarch64-unknown-linux-gnu`, 32비트 ARM은 `armv7-unknown-linux-gnueabi`, 에뮬레이터는 `x86_64-unknown-linux-gnu`)
- 형제 경로의 RiteUI 엔진 소스 체크아웃(또는 `RITEUI_ENGINE_DIR` 설정)

`samples/iot-home`에서 실행합니다.

```sh
# TPK 빌드 및 서명 (출력: tizen/build/org.riteui.iothome-arm64.tpk)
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
sdb install tizen/build/org.riteui.iothome-arm64.tpk
sdb shell app_launcher -s org.riteui.iothome
```

Tizen 11 이상에서 Tizen Core Wayland(`libtizen-core-wl`)와 EGL/OpenGL ES 3을 사용합니다. 시스템 태스크바 Back(`XF86Back`)과 `Escape` 키로 하위 `NavigationStack` 화면에서 뒤로 이동하거나 홈 화면에서 앱을 정상 종료합니다.

## 직접 해 보기

| 조작 | 확인할 결과 |
| --- | --- |
| 처음 열린 거실 사진에서 무드등 전원을 끕니다. | 아래 카드도 꺼지고 집 전체의 현재 전력이 783 W에서 773 W로 줄어듭니다. |
| 사진 빈 곳을 옆으로 밀거나 **확대 → 사진만 보기**로 이동합니다. | 방이 바뀝니다. **기기 표시**를 누르면 보고 있는 방의 기기를 조작할 수 있습니다. |
| 현관의 홈 카메라를 다시 연결하고 모니터링을 켭니다. | 홈의 연결 수가 8대로 늘어납니다. |
| 침실에서 **기기 등록**을 열고 스피커를 선택합니다. | 공간이 침실로 채워집니다. 이름을 입력하거나 추천받은 뒤 등록하고 음량을 조절해 보세요. |
| **AI 비서**에서 “에어컨 23도로 맞춰 줘”를 누릅니다. | 활동 기록과 기기 상세 화면에서 같은 설정을 확인할 수 있습니다. |
| **에너지**에서 오늘과 최근 7일을 전환하고 막대를 누릅니다. | 구간 사용량을 표시합니다. 누적 사용량(kWh)은 저장된 이력에서 계산합니다. |

**샘플 음성 실행**은 마이크 없이 예시 명령을 선택합니다. 직접 텍스트를 입력할 수도 있습니다. **답변 읽기**는 기본으로 꺼져 있으며 macOS의 `say`와 Yuna 음성 또는 Linux의 `espeak-ng -v ko`를 사용합니다. `--headless`로 상태를 검사할 때는 음성을 출력하지 않습니다.

## 구현 살펴보기

- [기기 모델](src/model.rs)과 [서비스 인터페이스](src/api.rs)를 [데모 서비스](src/demo.rs)에 연결합니다. [비서](src/assistant.rs)는 질문과 현재 상태를 읽어 답변과 필요한 명령을 만듭니다.
- [방 사진](src/ui/room.rs)과 [기기 목록](src/ui/devices.rs)이 기기 ID를 공유합니다. [버튼 스타일](src/ui/kit.rs)은 호버와 누름 상태를 표시합니다.
- [모션 코드](src/ui/motion.rs)에서 SVG와 [Lottie](ASSETS.ko.md#lottie-애니메이션)를 전환합니다. 청소와 세탁 중 보이는 링은 진행 중임을 나타냅니다. 기기 API는 완료율을 제공하지 않습니다.

## 에이전트로 검증

```sh
cargo build --locked --features agent
app="${CARGO_TARGET_DIR:-target}/debug/iot-home"
./rite check --app "$app" --steps steps.json --compact --json
./rite check --app "$app" --render --steps pointer.json --compact --json
python3 test_tools.py "$app" -v
cargo test --locked --features agent
```

- [상태 검사](steps.json)는 54단계에서 23개 조건을 확인합니다. 비서의 답변이 달라져도 활동 기록과 기기 설정을 기준으로 판정합니다.
- [포인터 검사](pointer.json)는 누른 화면을 `target/homi-pressed.png`에 저장하고 전력 변화와 사진 확대 후 드래그를 확인합니다. [렌더링 테스트](test_tools.py)는 전환 도중 방향을 바꾸는 스위치와 Lottie, 화면 비교를 검사합니다.
- [AI 개발 기록](AI-DEVELOPMENT.ko.md), [Rust 테스트](src/tests.rs), Ubuntu AT-SPI2 검사에서 재현 과정과 검사 범위를 볼 수 있습니다.

### Retina 창의 전환 성능

![왼쪽은 1배율 캡처를 두 배로 확대한 Homi 로고이고 오른쪽은 2배율로 그린 결과입니다.](preview-retina.png)

2배율에서 기본 창의 출력은 3840×2560픽셀입니다. 실제 2배율 화면에서 다음 명령으로 무드등과 확대 사진의 포인터 좌표를 확인합니다. `RITEUI_TEST_SCALE`은 검사할 배율을 지정하며 디스플레이의 배율을 바꾸지 않습니다.

```sh
cargo build --locked --features agent
RITEUI_TEST_SCALE=2 python3 test_tools.py "${CARGO_TARGET_DIR:-target}/debug/iot-home" -v Motion.test_power_and_zoomed_drag
```

[기기 → 에너지 → AI 비서 → 홈](profile.json) 전환을 측정하려면 [Retina 측정 방법과 결과](../../docs/renderer-performance.ko.md)를 참고하세요.
