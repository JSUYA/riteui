# RiteUI CLI와 공통 스킬

[English](rite-cli.md) · **한국어**

사람과 에이전트가 같은 화면을 같은 입력으로 검증할 수 있게 세 가지 도구를 함께 제공합니다.

| 용도 | 도구 | 공유하는 내용 |
| --- | --- | --- |
| 앱 작성 | [`riteui` 스킬](../.agents/skills/riteui/SKILL.md) | API를 찾고, 조작할 요소에 `id`를 주고, 변경 전후를 확인하는 순서 |
| 개발과 CI | [`./rite`](../rite) | 프로젝트 생성, API 조회, 저장한 시나리오 실행, JSON 판정 |
| 대화 중 화면 조작 | `./rite mcp` | 세션 동안 A2UI 화면 상태를 유지합니다. CLI도 같은 MCP 도구로 검사합니다. |

## 위젯 세트 선택

소스 체크아웃에서 `widgetset/*/Cargo.toml`의 메타데이터를 읽습니다. 설치나 네트워크 접근 없이
아래 명령으로 [로컬 세트](../widgetset/README.ko.md)를 검색할 수 있습니다.

```sh
./rite widgets list --json
./rite widgets search InkBadge
./rite new reader --widget-set ink
./rite build -d linux reader --features agent --engine ../riteui-engine
./rite catalog --app target/linux/packages/shared/reader/bin/reader --json
```

기존 앱은 `./rite widgets add ink --app my-app --components button,badge --agent`로
선택한 기능만 의존성에 추가합니다. `--components`는 `list`의 기능 키를 받습니다.
생략하면 해당 패키지의 기본 기능을 사용합니다. `base`는 항상 포함됩니다.
소스 코드는 직접 [세트 등록 예제](../widgetset/README.ko.md#기존-앱에-포함)에 따라 연결합니다.
기존 앱이 `riteui/full`을 활성화한 경우 공유 엔진에는 전체 기능이 유지됩니다.

## 앱의 에이전트 카탈로그 조회

`./rite api guide`와 `./rite api schema`는 설치된 SDK의 기본 명세를 보여 줍니다.
위젯 세트를 지원하는 엔진으로 빌드한 앱은 다음 명령으로 조회합니다. 신뢰하는 실행 파일을
지정하세요. CLI가 창 없이 새 프로세스를 실행하고 앱의 `AgentUi`에 MCP `guide`를 요청합니다.

```sh
./rite catalog --app "$app" --json
./rite catalog --app "$app" --schema > active-catalog.json
```

`results[0]`에는 선택한 `widgetSet`, A2UI에서 사용할 수 있는 `components`와 이름별 변경 내용
`changes`가 있습니다. 값은 스타일 변경(`styled`), 추가(`added`), 교체(`replaced`)입니다.
두 옵션을 함께 사용하면 `results[0].schema`에서 전체 스키마도 확인할 수 있습니다.
앱이 조회를 지원하지 않으면 오류를 반환합니다. 위임된 MCP 연결에는 렌더링 권한이 필요합니다.

## 새 앱에서 시작하기

macOS 또는 Linux에서 Python 3.11 이상과 [Rust 및 SDL 빌드 환경](../README.ko.md#빠른-실행)을 준비합니다.
macOS에서 `brew install sdl2`로 설치하면 기본 Homebrew 경로를 자동으로 찾습니다.
별도 위치에 설치한 경우에만 `LIBRARY_PATH`에 `libSDL2.dylib`가 있는 디렉터리를 지정합니다.
RiteUI 저장소에서 다음을 실행합니다.

```sh
./rite new ../rite-start
cd ../rite-start
./rite check --steps steps.json --compact --json
./rite dev
```

새 디렉터리에 [카운터](../app/examples/counter.rs)와 다음 `steps.json`이 생깁니다.
처음에 0인지 확인하고 Add를 한 번 누른 뒤 1인지 확인합니다.
`check`는 창을 열지 않습니다. 첫 실행에서는 Cargo가 의존성을 내려받고 빌드합니다.
진행 상황은 표준 오류에 표시되고 `--json`을 쓰면 표준 출력에는 최종 JSON 한 건만 나옵니다.
성공하면 `ok`가 `true`이고 `act`에 `completed: 3`과 `expectations: 2`가 표시됩니다.
`./rite dev`는 창을 열고 저장한 코드 변경을 반영합니다.
앱과 핫 리로드를 함께 종료하려면 실행한 터미널에서 `q`를 한 번 누릅니다. Enter는 필요 없습니다.
`Ctrl+C`로도 종료할 수 있습니다. `./rite dev --features agent -- --headless`로 실행하거나 표준 입력을 파이프로 연결하면 `q`는 앱으로 전달됩니다.
일반 실행은 `cargo run`으로 할 수 있습니다.

```json
{"steps":[{"expect":{"id":"count","name":"0"}},{"click":"add"},{"expect":{"id":"count","name":"1"}}]}
```

[앱에 연결된 스킬](../.agents/skills/riteui/SKILL.md)을 읽을 수 있는 에이전트에는 “카운터에 초기화 버튼을 넣고 초기화 전후를 steps.json에 추가해서 검사해 줘”처럼 요청할 수 있습니다. 스킬을 지원하지 않는 환경에서는 같은 CLI 명령과 JSON을 사용합니다.

### 앱 아이콘 바꾸기

`./rite new`는 [원형 캐릭터](../brand/icons/round-512.png)를 새 프로젝트의 `assets/icon.png`에 복사합니다. 이 파일을 가로·세로 각각 1024px 이하인 PNG로 교체하면 됩니다. 정사각형 512×512px를 권장합니다. [다른 색상과 크기](../brand/icons/)도 있습니다.

`src/main.rs`에서 `App`의 `icon` 속성이 실행 파일에 PNG를 포함합니다. 파일을 옮겼다면 `main.rs`를 기준으로 경로를 바꿉니다.

```rust
let app = ui!(App {
    root: Counter,
    title: "Counter",
    size: (320, 200),
    icon: include_bytes!("../assets/icon.png"),
});
```

`cargo run`은 변경된 파일을 다시 빌드합니다. `./rite dev`는 아이콘이 바뀌면 앱을 재시작하므로 실행 중인 상태는 초기화됩니다. `icon` 줄을 지우면 시스템 기본값을 사용합니다. 기존 앱에는 이 속성을 직접 추가할 수 있습니다.

실행 중 아이콘은 SDL을 통해 macOS Dock과 X11 창에 설정합니다. 배포용 macOS 앱 번들, 데스크톱 실행기와 Tizen 패키지의 아이콘은 각 패키지에서 따로 설정합니다.

## 기존 앱 연결하기

기존 Rust 앱이 `../my-app`에 있다면 RiteUI 저장소에서 `./rite link ../my-app`을 실행합니다. 앱에 `rite`, `.agents/skills/riteui`, `.claude/skills/riteui` 상대 심볼릭 링크를 만듭니다.
대상 파일과 충돌하면 생성 전에 중단합니다. 기존 코드와 Cargo 설정, 전역 설정은 그대로 둡니다. 기존 앱에는 `steps.json`이 자동으로 추가되지 않습니다.
새 앱도 SDK의 `app/`을 상대 경로로 참조하므로 팀과 CI에서 두 저장소의 상대 위치를 유지합니다.

앱 안에서 `./rite api`로 [Rust API](../app/llms.txt)의 목차를 보고 `./rite api Rules TextField State "Every component"`로 필요한 부분만 읽습니다.
`./rite package src`는 소스에서 추론한 런타임 기능과 이유, 현재 디렉터리 기준의 Cargo 의존성 예시를 출력합니다. GPU 합성은 macOS에서 `--with metal`, GLES 3 환경에서 `--with gles`로 선택합니다.
`--build`는 SDK에 포함된 예제를 빌드합니다. SDK 루트에서 `./rite package app/examples/counter.rs --build counter --profile dev`로 실행 파일의 경로와 크기를 확인할 수 있습니다.

기본 `./rite check`는 앱에서 `cargo run --message-format=json --features agent -- --headless`를 실행합니다.
기존 프로젝트는 [카운터의 main](../app/examples/counter.rs)처럼 Cargo의 `[features]`에 `agent = ["riteui/agent"]`를 추가하고,
이 기능을 켠 빌드에서 `--headless`를 받으면 `app.headless().serve(None)`을 호출합니다.
이미 `agent` 기능으로 빌드했다면 `--app`에 실행 파일을 지정할 수 있습니다. 위에서 만든 카운터의 예는 `./rite check --app "${CARGO_TARGET_DIR:-target}/debug/rite-start" --steps steps.json`입니다.
신뢰하는 앱만 실행하고 MCP용 표준 출력과 로그용 표준 오류를 구분합니다.

## Rust 코드 없이 A2UI 검사하기

```sh
./rite check --messages - --size 360x640 --json <<'JSONL'
{"createSurface":{"surfaceId":"main","components":[{"id":"root","component":"Text","text":{"@path":"/title"}}]}}
{"updateDataModel":{"surfaceId":"main","path":"/title","value":"장바구니"}}
JSONL
```

기본 [호스트](../app/examples/surface.rs)는 `main` 화면 하나를 480×640으로 검사합니다. 파일을 쓸 때는 `--messages screen.jsonl --steps steps.json`을 함께 줄 수 있습니다.
한 번에 한 파일만 `-`로 표준 입력에서 받습니다. `./rite api guide`는 메시지 형식, `./rite api schema`는 표준 컴포넌트 배열의 스키마입니다.
앱 전용 컴포넌트는 `serve(Some(ui))`로 연결한 앱을 `--app`으로 지정합니다.

대화형 MCP 클라이언트에는 실행 파일로 이 저장소의 `rite` 절대 경로를, 인자로 `["mcp"]`를 설정합니다.
터미널에서 `./rite mcp`를 직접 실행하면 클라이언트의 요청을 기다립니다.
MCP의 `tools/list` 요청으로 도구 목록을 조회하고, `tools/call`로 `capabilities` 도구를 호출해 실행 모드를 확인합니다. `guide`와 `render`로 화면을 구성하고 `tree`, `observe`, `act`, `check`로 확인합니다. `act`의 인자를 그대로 `steps.json`에 저장하면 같은 동작을 CI에서 재현할 수 있습니다.
구조화된 결과를 읽는 클라이언트는 `structuredContent`에서 필요한 필드를 선택합니다. 텍스트만 읽는 클라이언트도 `content`의 첫 항목에서 결과를 확인할 수 있습니다. PNG가 필요할 때만 `["mcp","--render"]`로 연결해 이미지를 요청합니다.

## 필요한 노드만 조회하기

다음 예제와 캡처 명령은 생성한 카운터 앱의 디렉터리에서 실행합니다.

`./rite tree --limit 12 --json`은 앞에서 최대 12개 노드를 반환합니다. 다음 페이지는 `next` 값을
`--offset`에 넣어 받습니다. `./rite tree --id add --depth 1`은 Add 버튼과 바로 아래 항목만,
`./rite inspect --id count --steps steps.json --json`은 조작 뒤의 노드 하나만 읽습니다.
MCP에서는 `tree`에 `id`와 `depth: 0`을 전달하면 됩니다. `node`는 실행 중인 창에서만
유효합니다. 반복 실행에는 앱이 선언한 `id`를 사용합니다.

코어의 `Window::accessibility_tree()`와 `observe_accessibility`는 외부 독자 없이도
사용할 수 있습니다. 숨김·퇴장·접근성 제외 하위 트리는 건너뛰고 모달이 열리면 해당
범위만 조회합니다. AT-SPI2는 배경의 구조를 보존하면서 동작을 제한하고 텍스트 조각을
추가합니다. 가상 목록에는 현재 생성된 항목만 있습니다. 암호 값은 항상 마스킹합니다.

`./rite check --compact --json`은 마지막 화면 조회와 성공한 단계의 텍스트를 생략합니다. 오류가 나면
`code`와 `failedStep`, `completed`를 먼저 확인합니다. 기대값 오류는 `target`,
`field`, `expected`, `actual`과 가능한 경우 `source`를 제공합니다. 암호 검사는
두 값을 생략합니다. 중복 ID는 `candidates`에 최대 8개의 경로와 소스 위치를 돌려줍니다.

## 실제 화면 캡처

`./rite capabilities`로 실행 모드와 도구를 조회합니다. 기본 논리 검사는 그림을 그리지
않습니다. `--render`는 SDL 비표시 창에 그리고 `--window`는 창을 엽니다. 생성한 앱은
`--agent`로 실행하면 렌더링 MCP를 제공합니다. 기존 Rust 앱은 이 분기에서
`app.agent(None).run()`을 호출합니다. A2UI 서버는 `./rite mcp --render`로 시작합니다.

```sh
./rite screenshot --size 1920x1280 --output home.png --json
./rite screenshot --id add --output button.png
./rite screenshot --region 0 0 160 90 --window --output corner.png
```

MCP `screenshot`은 PNG 이미지와 `frameInfo`, 실제 자른 영역 `pixelRect`를 반환합니다.
요청한 영역과 트리의 위치는 창 기준 논리 좌표입니다. `scale`을 곱하면 출력 픽셀
좌표가 됩니다. 요소 캡처도 화면의 가림을 그대로 유지합니다. 한 번에 한 요청,
최대 16,777,216픽셀입니다. 비밀번호 입력 영역은 검게 가리고 `masked`에 기록합니다.
외부 표면이 있으면 `partial`과 `excluded`를 확인합니다. 일반 텍스트와 사진 속 정보는
자동으로 숨겨지지 않으므로 공유 전에 검토합니다.

## 실제 포인터 경로 검사

`click`은 접근성 활성화입니다. 마우스와 터치의 적중 검사, 누름과 취소는 렌더링
모드의 `act`로 검증합니다. 이 절부터 전환 시점 검사까지는 [Homi](../samples/iot-home/README.ko.md)의 `samples/iot-home` 디렉터리에서 실행합니다.
`./rite check --steps pointer.json --render --compact --json`으로 [전체 시나리오](../samples/iot-home/pointer.json)를 실행하거나, 아래처럼 표준 입력으로 무드등만 검사할 수 있습니다.

```sh
./rite check --steps - --render --compact --json <<'JSON'
{"steps":[{"hover":"spot-power-1"},{"press":"spot-power-1"},{"wait":90},
          {"screenshot":"target/pressed.png"},{"release":"spot-power-1"},
          {"expect":{"id":"watts","name":"현재 773 W"}}]}
JSON
```

각 포인터 단계는 ID 또는 `{"x":120,"y":300}`을 받습니다. `move`와 `release`에 다른 좌표를
지정하면 버튼 밖에서 놓기를 검증합니다. 터치는 `{"press":{"id":"add","touch":true}}`처럼
지정합니다. `{"leave":true}`는 마우스 이탈, `{"cancel":true}`는 진행 중인 입력 취소입니다.
`{"drag":{"id":"room-photos","dx":-630,"duration":180}}`은 180ms 동안 왼쪽으로 이동합니다.
`inputs`에는 적중 노드, 처리 대상, 눌림과 호버 상태가 남습니다. 다른 컨트롤이 가리면
`target_mismatch`로 중단합니다. 좌표와 함께 `frame`을 주면 오래된 입력을 거부합니다.
이 검사는 SDL 이벤트를 런타임의 포인터 처리기에 재생합니다. 장치 드라이버와 OS 입력
전달은 별도 검사 대상입니다. 한 호출에 최대 8개의 캡처를 요청할 수 있습니다.
MCP 서버는 이미지로 응답하고 CLI는 입력 파일에 적은 PNG 경로에 저장합니다.

## 프레임 성능 측정

Homi의 [profile.json](../samples/iot-home/profile.json)은 기기, 에너지, 비서, 홈 탭으로
이동합니다. 각 전환 뒤에 420ms를 관측합니다. 같은 창에서 반복하므로 처음 상태로
돌아오는 시나리오를 사용합니다. 캡처 단계는 별도 실행에 둡니다.

```sh
./rite profile --release --steps profile.json --size 1920x1280 --warmup 1 --repeat 3 --json
```

기본 측정은 비표시 창에서 진행합니다. 실제 창과 화면 배율을 확인하려면 `--window`를 추가합니다.
`--app`으로 실행 파일을 넘기면 해당 파일을 그대로 사용하므로 원하는 빌드로 미리 준비합니다.
[배율별 측정 예시](renderer-performance.ko.md)에서 두 경우를 비교할 수 있습니다.

MCP `profile`도 `steps`, `hz`, `warmup`, `repeat`, `idleMs`를 받습니다.
예열 횟수는 통계에서 제외합니다. `hz`는 프레임 예산을 정합니다. 기본 60Hz이면 약 16.67ms입니다.
시간 통계는 밀리초 단위이고 초과 비율은 0~1입니다. 유휴 관측과 Lottie만 갱신한 프레임은 처리 시간과 제출 간격 집계에서 빠집니다.
`./rite profile --steps pointer.json --json`으로 앞의 포인터 검사를 다시 측정할 수 있습니다.
이미지 캡처는 건너뛰고 그 번호를 `skippedCaptures`에 표시합니다. 전후 입력의 단계
번호는 유지되므로 `check`의 `captures`와 `profile`의 `inputs`를 대조할 수 있습니다.

- `work`는 SDL 대기에서 돌아온 다음부터 제출까지 소요된 경과 시간입니다. 컴파일과
  MCP 전송 시간은 제외합니다. GPU가 화면에 표시를 끝낸 시각은 측정하지 않습니다.
- `inputToSubmit`은 동작 시작부터 첫 제출까지의 시간입니다. 입력이 의도한 결과를
  냈는지는 `expect`로 확인합니다. `inputs`에 앞의 32개 단계 번호와 제출 시각 차이를 남깁니다.
- `submissionInterval`은 한 동작 뒤의 연속된 제출 간격입니다. 다음 입력까지 대기한
  시간은 제외합니다. 실측 디스플레이 FPS로 해석하지 않습니다.
- `idleFrames`는 시나리오가 끝난 뒤 기본 250ms 동안의 제출 수입니다. 마지막 전환의
  끝까지 재려면 그 시간을 `wait`에 넣습니다. `lottieOnlyFrames`는 별도의 모션이나
  다시 그리기 요청 없이 Lottie가 깨운 프레임 수입니다. 유휴 관측과 겹칠 수 있습니다.
- `frameInfo`에서 실제 출력 크기, 배율과 SDL 렌더러를 확인합니다. `gpuComposited`는 GPU 합성기가 그 프레임을 직접 제출했는지 표시합니다. 측정 중 크기가 바뀌거나
  10,000프레임을 초과하면 불완전한 측정으로 보고합니다.

### 느린 프레임의 소스 찾기

같은 빌드와 단계에서 기본 측정 후 `--components`를 붙여 한 번 더 실행합니다.
반복에 부작용이 없는 시나리오를 사용합니다. MCP `profile`에서는 `components: true`를
보냅니다. 상세 계측은 워밍업 뒤에 켜지고 유휴 관측 전에 끝납니다.
실행 중 나타나는 요소만 보고 싶으면 `--id progress-5 --id progress-6`처럼 최대 8개를
지정합니다. MCP에서는 `ids`를 사용합니다. ID 필터는 상세 계측을 켜고 결과 행을
좁힙니다. 화면 읽기 도구에서 숨긴 장식도 측정하며 관측하지 못한 ID는 `unobserved`에
남깁니다. 단계별 합계는 필터와 관계없이 전체 화면 기준입니다.

- `components.worstFrame`은 `worst.frame` 제출까지 해당 구간에서 자체 시간이 가장 긴
  노드 5개입니다. `components.top`은 전체 측정 중 자체 시간 상위 10개입니다.
  `node`는 실제 뷰이고 `target`은 자신 또는 가장 가까운 조상의 자동화 ID입니다.
  `sourceNode`가 다르면 `source`는 조상에 기록된 소스 위치입니다.
- `phases`는 재구성, 측정, 배치, 그리기, 이미지 처리, Lottie 처리의 호출 수와
  `selfMs`입니다. 중첩된 작업은 한 번씩 셉니다. `subtreeMs`는 처음 관측한 부모
  관계를 따라 하위 뷰의 시간까지 더한 값이므로 행 사이에 합산하지 않습니다.
- `measuredMs`는 UI 스레드에서 계측한 구간의 합입니다. 이미지 처리에는 동기
  리소스 갱신과 소프트웨어 이미지 그리기가 포함됩니다. 백그라운드 디코딩, 공용 캐시
  유지, GPU 실행, 화면 제출은 개별 뷰에 배분하지 않습니다. `bookkeepingMs`는 통계를
  기록한 시간입니다. 타이머와 실행 편차까지 포함한 차이는 기본 실행과 상세 실행의
  `work`를 비교해 확인합니다. 16,384개를 넘는 노드는 수집을 중단하고 실패합니다.

## 전환 중간 시점 확인

Homi에서 무드등을 끈 뒤 세 시점의 이미지와 위치를 기록합니다.

```sh
./rite timeline --steps - --frames 0,50,160 --id power-1 --output target/frames --json <<'JSON'
{"steps":[{"click":"power-1"}]}
JSON
```

`--output`을 생략하면 이미지 없이 노드 정보를 조회합니다. MCP `timeline`은 `steps`, `frames`, `ids`와 `images`를 받습니다.
각 시점은 같은 프레임의 `bounds`, 배율, 투명도, 선택 상태와 직전 표본 대비 초당 이동량
`velocity`를 담습니다. ID는 8개까지 지정할 수 있습니다. 손잡이처럼 별도 ID가 없는
요소를 위해 눈에 보이는 직계 자식도 앞에서부터 16개까지 반환합니다.

비표시 창에서는 앱 타이머, 내비게이션, 레이아웃 모션, 스크롤과 Lottie에 같은
가상 시각을 적용합니다. 외부 파일이나 네트워크의 완료 시각은 제어하지 않습니다.
실제 창이나 `--realtime`은 `requestedMs`와 실제 제출 기준 `observedMs`를 함께
기록합니다. 성능은 실시간으로 실행되는 별도 `profile`에서 확인합니다.
[Homi 자동 검사](../samples/iot-home/test_tools.py)는 스위치의 50ms 반전, 방 사진 이동,
에너지 목록 방향, 고정 화살표와 Lottie 프레임 번호를 확인합니다.

## 화면 변경 비교

앞에서 만든 카운터 디렉터리에서 기준 화면을 저장합니다. 수정 뒤 같은 입력을 사용해 비교합니다.

```sh
./rite snapshot --steps steps.json --output baseline --json
./rite diff --steps steps.json --baseline baseline --output comparison --json
```

처음 실행하면 `baseline.png`와 환경·앱 버전 또는 실행 파일 해시·동작 종류·대기 시점을
기록한 `baseline.json`을 만듭니다. 입력한 문자열은 기록하지 않습니다. 같은 경로에서
기준을 교체하려면 검토 후 `snapshot --update`를 실행합니다. 비교 결과는 별도 폴더에
기준 이미지 사본, `current.png`, 바뀐 픽셀을 빨간색으로 표시한 `diff.png`, `report.json`으로
저장합니다. 차이가 있으면 `visual_mismatch`로 실패하며 `comparison`에 변경 픽셀 수, 비율,
잘라낸 이미지 기준의 영역 `[x,y,width,height]`를 제공합니다.

양쪽에 같은 `--id` 또는 `--region`을 지정할 수 있습니다. 논리·실제 크기, 배율, 영역,
플랫폼, 기본 글꼴, 마스크 또는 렌더러가 다르면 비교를 거부합니다. `--tolerance 2`는
RGB 각 채널의 차이가 2 이하인 픽셀을 허용합니다. 기본값은 0입니다.
비표시 실행은 앱의 애니메이션 시계를 고정하고 `wait`만큼 전진합니다. Homi의 임의
대사도 고정됩니다. 보이는 이미지 로딩은 최대 5초 기다립니다. 외부 데이터와 시스템
폰트 파일은 실행 환경에서 맞춰야 합니다. `--window`는 실제 시간을 사용합니다.

MCP에서는 `snapshot`을 한 번 호출하면 같은 세션에서 `diff`로 비교할 수 있습니다.
다른 세션에서는 `baseline`에 `png`(Base64)와 `meta`(기준의 구조화된 결과)를 전달합니다.
서버는 클라이언트의 파일 경로를 열지 않습니다.

## 실패를 고칠 때

`check`는 매번 새 프로세스에서 최초 화면을 검사합니다. 문제가 있으면 조작 전에 멈춥니다.
시나리오가 있으면 모든 단계의 형식을 먼저 검증하고 순서대로 실행한 뒤 화면을 다시 검사합니다.
기본 출력은 성공 시 마지막 화면의 역할, 이름, `id`를 포함합니다. `--compact`를 지정하면 이 조회를 건너뜁니다.

- `--json`은 표준 출력에 `ok`와 실행 순서대로 정리한 `results`를 담습니다. 실행 자체가 실패하면 `error`도 제공합니다. 성공은 종료 코드 0, 실패는 0 이외의 값입니다.
- `build_failed`이면 조작은 실행되지 않았습니다. `error`에서 첫 Cargo 오류를 확인합니다. 진단 정보가 있으면 `rustCode`, `source`, `fix`에 컴파일러 오류 코드, 소스 위치, 수정 방법이 나옵니다.
- `runtime_failed`이면 앱이 오류로 종료됐습니다. 표준 Rust 패닉은 발생 위치와 메시지 첫 줄을 확인합니다. RiteUI가 감지한 오류는 `fix`에 수정 방법도 담을 수 있습니다. 전체 로그는 stderr로 출력합니다.
- 배치 오류는 `issues`의 `code`, `element`, `problem`, `fix`를 확인합니다. 측정할 수 있는 경우 `bounds`에 논리 픽셀 단위의 `[x, y, 너비, 높이]`가 나오고, 소스 위치를 알면 `source`에 표시합니다. `parent_clip`은 부모의 잘림 설정을, `empty_control`은 직접 지정한 크기를 확인합니다.
- A2UI 메시지가 거절되면 `issues`에서, 바인딩된 데이터에 문제가 생기면 `messages[].error`에서 `surfaceId`, `path`, `hint`를 확인합니다. 예시 값은 앱의 데이터 모델에 맞게 바꿔 적용합니다.
- `act` 실패 시 `failedStep`은 1부터 시작하는 실패 위치이고 `completed`는 이미 실행한 단계 수입니다. 완료한 단계의 `inputs`와 `captures`는 남고 CLI는 그 단계까지의 PNG만 저장합니다. 이전 동작의 외부 효과는 남을 수 있으므로 재시도 전에 확인합니다.
