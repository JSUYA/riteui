<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/logo/reverse.svg">
    <img src="brand/logo/main.svg" alt="RiteUI" width="528">
  </picture>
</h1>

<p align="center">
  <a href="https://github.com/riteui/riteui/actions/workflows/sdk.yml?query=branch%3Amain+event%3Apush">
    <img src="https://github.com/riteui/riteui/actions/workflows/sdk.yml/badge.svg?branch=main&amp;event=push" alt="main 브랜치 빌드 및 테스트 상태">
  </a>
</p>

[English](README.md) · **한국어** · [기여와 업그레이드](.github/CONTRIBUTING.ko.md)

RiteUI는 데스크톱과 임베디드 앱을 위한 **Rust 선언형 UI 프레임워크**입니다. `ui!`로 화면을 선언하고 `./rite`로 입력과 렌더링 결과를 검증합니다.

[엔진 설치](#엔진-설치) · [빠른 실행](#빠른-실행) · [Agentic UI](#agentic-ui) · [샘플](#샘플) · [아키텍처](#아키텍처) · [AI 에이전트](#ai-에이전트로-riteui-앱-만들기) · [컴포넌트](#지원-컴포넌트)

## 엔진 설치

SDK를 복제한 뒤 `./rite setup`을 실행하면 [`engine.lock.json`](engine.lock.json)에 지정된 버전의 엔진을 `engine/`에 설치합니다.
[riteui/riteui 릴리스](https://github.com/riteui/riteui/releases)에서 현재 플랫폼용 바이너리를 받아 SHA-256을 검증합니다.
공개 릴리스는 GitHub 로그인 없이 내려받을 수 있습니다. 저장소에는 SDK, CLI, 예제 소스가 포함됩니다. UI 런타임, 렌더러, 매크로는 바이너리로 제공합니다.

Git과 Python 3.11 이상을 준비합니다. Rust 앱을 개발하려면 rustup도 설치합니다. MCP 호스트만 실행할 때는 아래 MCP 단독 설치 안내를 참고하세요.

| 지원 환경 | 빌드 도구와 라이브러리 |
| --- | --- |
| Apple Silicon Mac | Xcode Command Line Tools 설치 후 `brew install sdl2` 실행 |
| glibc 기반 x86_64·ARM64 Linux (Ubuntu 24.04에서 검증) | Ubuntu에서 `sudo apt install build-essential libsdl2-dev libfontconfig-dev fonts-noto-cjk` 실행 |

이미 SDK를 복제했다면 SDK 루트에서 `rustup` 명령부터 실행합니다.

```sh
git clone https://github.com/riteui/riteui.git
cd riteui
rustup toolchain install 1.99.0 --profile minimal
./rite version --json
./rite setup
./rite doctor --json
```

설치 전에는 `installed`가 `null`이어도 정상입니다. 설치 후 `Verified` 뒤의 태그와 플랫폼이 `version`의 `pinned`, `target`과 일치하는지 확인합니다.
Apple Silicon, Linux ARM64, Linux x86_64 모두 [r5](https://github.com/riteui/riteui/releases/tag/engine-v0.1.0-r5)를 설치합니다. `./rite api`는 해당 플랫폼의 API를 표시합니다.
`doctor` 결과의 최상위 `"ok": true`는 모든 검사를 통과했다는 뜻입니다.

<details>
<summary>MCP 단독 설치, 오프라인 설치, 업데이트와 문제 해결</summary>

아래 명령은 SDK 루트에서 실행합니다. 설치를 건너뛰어도 `./rite new`, Cargo 빌드, MCP 첫 실행 시 필요한 엔진을 자동으로 받습니다.

| 작업 또는 증상 | 조치 |
| --- | --- |
| Rust 없이 MCP만 사용 | 새로 복제한 SDK에서 `./rite setup --only ai`로 MCP와 라이선스를 `.engine-ai/`에 설치한 뒤 `./rite doctor --json`으로 확인합니다. Rust 앱이 필요해지면 `./rite setup`을 실행합니다. |
| 다운로드 실패 또는 404 | `./rite version`에 표시된 태그와 플랫폼용 파일을 [릴리스](https://github.com/riteui/riteui/releases)에서 확인합니다. 접근이 제한된 프리뷰에서 404가 발생하면 로그인된 GitHub CLI를 통해 다시 시도할 수 있습니다. |
| `no verified build` | `target`을 `engine.lock.json`의 `packages` 목록과 비교하고 목록에 있는 환경에서 실행합니다. |
| Rust 버전 또는 대상 불일치 | 앱 디렉터리에서 `./rite doctor --json`을 실행하고 앱의 `rust-toolchain.toml`, `RUSTUP_TOOLCHAIN`, `RUSTC`, `CARGO_BUILD_TARGET`을 확인합니다. 실행 대상과 같은 호스트 환경에서 빌드합니다. |
| 진단 실패 | `./rite doctor --json`의 `detail`과 `fix`를 확인합니다. 엔진 다운로드 없이 설치 파일과 MCP 응답을 검사하며, 전체 설치에서는 빌드 도구도 검사합니다. |
| 설치 파일 손상 | `./rite setup --repair`를 실행합니다. MCP만 복구하려면 `--only ai`를 추가합니다. 새 파일 검증 후 기존 폴더를 `.engine-backup-*`에 보관합니다. |
| SDK와 엔진 업데이트 | 변경 사항이 없는 SDK `main`에서 `./rite upgrade`로 `origin/main`까지 갱신하고 지정된 엔진을 설치합니다. 현재 버전은 `./rite setup`으로 다시 검사합니다. |

**오프라인 설치** — 지정된 릴리스에서 `riteui-engine-<target>.tar.gz`를 받아 오프라인 환경으로 복사합니다.
Apple Silicon에서 압축 파일을 `~/Downloads`에 두었다면 압축을 풀지 않고 다음과 같이 실행합니다.

```sh
RITEUI_ENGINE_ARCHIVE="$HOME/Downloads/riteui-engine-aarch64-apple-darwin.tar.gz" CARGO_NET_OFFLINE=true ./rite setup
```

MCP만 설치할 때는 `riteui-mcp-<target>.tar.gz`를 지정하고 `--only ai`를 추가합니다. `CARGO_NET_OFFLINE=true`는 엔진 다운로드를 차단합니다.
직접 지정한 파일은 공유 캐시보다 우선합니다.
캐시 경로는 `$XDG_CACHE_HOME/riteui/archives`이며 기본값은 `~/.cache/riteui/archives`입니다. `./rite cache clean`은 설치된 엔진을 유지하고 캐시만 비웁니다.

[기존 C API 사용 앱의 이전 안내](docs/packages/README.ko.md#기존-c-api-사용-앱)

</details>

## 빠른 실행

SDK 루트에서 카운터 앱을 만들고 동작을 확인합니다.

```sh
./rite new ../rite-start
cd ../rite-start
./rite check --steps steps.json --compact --json
./rite dev
```

저장하면 앱에 변경이 반영됩니다. 종료는 `q` 또는 `Ctrl+C`입니다.

### 컴파일러 호환성

사전 컴파일된 Rust API는 `engine/rust/rustc.txt`에 기록된 컴파일러와 호스트가 필요합니다. `./rite new`는 SDK의 [도구 모음 설정](rust-toolchain.toml)을 앱에 복사합니다. 기존 앱을 업그레이드할 때는 두 파일을 비교한 뒤 버전을 맞추세요. MCP 단독 실행에는 Rust 설치가 필요 없습니다.

### 공유 엔진으로 앱 빌드

Rust stable과 GNU `binutils`를 준비하고 SDK 루트에서 실행합니다. `--engine`에는 엔진 소스 경로나 같은 대상용으로 빌드한 `shared SDK` 디렉터리를 지정하세요.

```sh
./rite build -d linux samples/iot-home --engine ../riteui-engine
./target/linux/packages/shared/iot-home/bin/iot-home
```

### Tizen 기기에서 실행

Tizen SDK와 서명 프로파일이 있는 x86_64 Linux에서 기기 하나를 `sdb`로 연결합니다.
`--tizen`은 공개 릴리즈에서 해당 엔진을 내려받습니다. 엔진이 없으면 빌드할 때 자동으로 받습니다.

```sh
./rite setup --tizen arm64 arm
rustup toolchain install stable
rustup toolchain install 1.99.0 --target aarch64-unknown-linux-gnu,armv7-unknown-linux-gnueabi
./rite run -d tizen samples/iot-home --arch arm64   # Raspberry Pi
./rite run -d tizen samples/iot-home --arch arm     # TV
```

에뮬레이터에서는 `--arch x86_64`를 사용합니다.

기본값 `--link shared`는 엔진을 앱에 동봉합니다. 여러 앱이 공유하려면 같은 SDK의 `lib/`를 플랫폼에 한 번 설치하고 각 앱을 `--link platform`으로 빌드하세요. 정적 빌드는 `--link static`을 사용합니다. [빌드 준비와 배포](docs/shared-engine.ko.md)

Linux 앱 디렉터리에서 `./rite dev --link shared`를 실행하면 핫 리로드용 공유 엔진을 동봉합니다. 엔진 소스가 SDK 옆에 없다면 `--engine`으로 소스나 개발용 SDK 경로를 지정하세요.

## 라이선스와 배포

SDK 소스에는 [Apache-2.0](LICENSE)을 적용합니다. 설치 후 `engine/licenses/RiteUI.txt`와 `engine/licenses/`의 의존성별 고지를 확인하세요. MCP 단독 설치 경로는 `.engine-ai/licenses/`입니다. 배포할 버전의 조건에 따라 필요한 고지를 포함하세요. 샘플 자산의 출처와 이용 조건은 [Homi](samples/iot-home/ASSETS.ko.md)와 [오픈 시네마](samples/open-cinema/ASSETS.ko.md)에 정리했습니다.

## SDK 테스트

위 빌드 환경에 FFmpeg(`brew install ffmpeg` 또는 `sudo apt install ffmpeg`)를 추가합니다. Git으로 복제한 SDK 루트에서 `./rite test`를 실행하면 CI의 두 검사 단계를 로컬에서 수행합니다.

- `./rite test --stage boundary`는 Git과 Python만으로 추적 파일, 이력, 의존성, 패키징 규칙을 검사합니다.
- `./rite test --stage runtime`은 엔진을 검증하고 Rust API, CLI, 핫 리로드, 세 샘플의 입력과 픽셀, 압축을 푼 패키지를 테스트합니다. 첫 실행에는 Cargo 의존성이 필요합니다.

[에이전트 계약](docs/agent-contracts.ko.md)만 검사하려면 `cargo test --locked -p riteui --features agent --test agent`를 실행합니다.

## 샘플

샘플 폴더에서 `./rite dev`를 실행합니다. 샘플과 `./rite new`로 만든 앱은
`cargo build --release`에서 실행 파일의 심벌을 제거합니다. 심벌이 필요한 빌드는
`CARGO_PROFILE_RELEASE_STRIP=none cargo build --release`로 실행합니다.

<table>
  <tr>
    <th width="33%" align="left"><a href="samples/ui_gallery/README.ko.md">UI Gallery</a></th>
    <th width="33%" align="left"><a href="samples/iot-home/README.ko.md">Homi · IoT 홈</a></th>
    <th width="33%" align="left"><a href="samples/open-cinema/README.ko.md">오픈 시네마</a></th>
  </tr>
  <tr>
    <td><a href="samples/ui_gallery/README.ko.md"><img src="samples/ui_gallery/preview.png" alt="왼쪽 카테고리와 한 줄에 카드 6개가 보이는 UI Gallery" width="100%"></a></td>
    <td><a href="samples/iot-home/README.ko.md"><img src="samples/iot-home/preview.png" alt="Homi의 방별 기기와 에너지 현황" width="100%"></a></td>
    <td><a href="samples/open-cinema/README.ko.md"><img src="samples/open-cinema/preview.png" alt="오픈 시네마의 추천 배너와 작품 목록" width="100%"></a></td>
  </tr>
  <tr>
    <td>RiteUI 위젯 33종 · API 활용 예제 6개 · Rust 코드와 이벤트 기록</td>
    <td>가상 기기 8대 제어 · 전력 모니터링</td>
    <td>작품 탐색 · 데스크톱 FFmpeg · Tizen MM Player</td>
  </tr>
</table>

### 위젯 세트

아래 [지원 컴포넌트](#지원-컴포넌트)는 기본 세트입니다.
[Default와 Ink](widgetset/README.ko.md)는 독립 Cargo 프로젝트입니다.
[샘플 앱](samples/widget-sets/README.ko.md)은 빌드할 때 선택한 세트의 위젯 전체를 한 화면에 보여줍니다.
`./rite catalog --app "$app" --json`으로 빌드한 앱의 A2UI 계약과 변경 내용을 조회합니다.

## 아키텍처

![Rust 앱과 MCP 호스트는 앱 프레임워크를 사용합니다. 앱의 Harness와 렌더링 런타임은 Core의 뷰 트리를 공유합니다.](docs/images/architecture.ko.svg)

**RiteUI SDK**에서 Rust 앱은 [Rust API](app/llms.txt)를 호출합니다. [CLI와 AI 에이전트](docs/rite-cli.ko.md)는 표준 입출력으로 MCP 호스트에 A2UI 메시지를 보냅니다.
두 경로 모두 사전 컴파일된 **RiteUI Engine**의 앱 프레임워크를 사용합니다.

- **앱 프레임워크**는 컴포넌트의 상태와 콜백을 뷰에 연결합니다. 내장 테스트 도구인 `Harness`를 `App::headless()`로 생성하면 창 없이 상태와 배치를 검사할 수 있습니다.
- **Core**는 뷰 트리, 컨트롤, 레이아웃을 관리합니다. 포커스 상태와 각 뷰의 접근성 역할·이름을 관리하므로 창을 열지 않아도 이 정보를 조회할 수 있습니다.
- **Runtime**은 창과 입력 이벤트를 처리하고 뷰를 그리며 운영체제의 접근성 서비스와 연결합니다. `./rite check --render`로 창을 표시하지 않고도 포인터 입력을 검사할 수 있습니다.

[SDK 패키지](docs/packages/README.ko.md)에서 앱 개발에는 `rust`를, Cargo 없이 A2UI를 검사할 때는 `ai`를 사용합니다.
미디어·웹 호스트는 `riteui::adapters`, 테스트 입력은 `riteui::testing`을 사용합니다.

## 화면 작성과 검증

[카운터](app/examples/counter.rs)에서 **Add**를 누르면 `count`가 증가하고 `Text`가 갱신됩니다. 테스트는 `id`로 각 요소를 찾습니다.

```rust
fn view(&self, cx: &Context) -> impl View {
    let count = cx.state(|| 0);
    ui!(Column {
        padding: 24,
        spacing: 12,
        children: [
            Text { text: count, font_size: 32, id: "count" },
            Button {
                text: "Add",
                id: "add",
                on_click: move || count.update(|n| *n += 1)
            },
        ],
    })
}
```

## Agentic UI

RiteUI에서 에이전트는 **화면을 구성하고, 앱이 허용한 동작을 실행하고, 결과를 검증**합니다. 예를 들어 Homi의 보조 창에서 조명을 끈 뒤 기본 창의 `power-1`이 `checked: true`에서 `false`로 바뀌었는지 확인합니다.

| 기술 | RiteUI에서 동작하는 방식 |
| --- | --- |
| **[MCP](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) (Model Context Protocol)** | 에이전트가 표준 입출력으로 앱에 연결합니다. `tools/list`로 도구와 인자 형식을 조회하고 `tools/call`로 실행합니다. |
| **권한 위임 (Capability-based Delegation)** | 호스트가 연결마다 `CapabilitySet`과 만료 시각을 정합니다. [`PolicyGate`](samples/ai-native/host.rs)가 대상과 동작을 검사해 허용·거부·사용자 확인 중 하나를 결정합니다. |
| **[A2UI](https://a2ui.org/) (Agent-to-User Interface)** | 에이전트가 [JSON 메시지](app/agent-guide.md)로 컴포넌트와 데이터를 선언합니다. `./rite mcp`의 `render`가 이를 검증하고 Rust 재빌드 없이 화면을 갱신합니다. |
| **컴포넌트 계약 (Component Contracts)** | 앱이 컴포넌트에 `#[contract(Overlay)]`를 선언하면 `ui.overlay` 권한이 있는 연결만 A2UI로 해당 컴포넌트를 생성할 수 있습니다. |
| **접근성 트리 (Accessibility Tree)** | `tree`로 요소의 ID와 상태를 읽고 `act`로 조작합니다. `expect`로 결과를 확인하는 [시나리오](docs/agent-contracts.ko.md#재현-가능한-작업-순서)를 CI에서도 재사용합니다. |
| **임시 변경 (Lease)** | `lease`의 `ttlMs`로 제안이 표시될 시간을 정합니다. 만료되거나 해제되면 그동안 사용자가 편집한 최신 값이 보입니다. |
| **권한 회수 (Revocation)** | 사용자가 Homi에서 권한을 회수하면 앱이 `Revocation::revoke()`를 호출합니다. 보조 창이 닫히고 이후 조작은 `delegation_revoked`로 거부됩니다. |
| **[적중 검사](docs/rite-cli.ko.md#실제-포인터-경로-검사) (Hit Testing)** | 마우스나 터치 입력을 재생해 어느 요소가 입력을 받는지 확인합니다. 다른 요소가 대상을 가리면 `target_mismatch`로 중단합니다. |
| **[시각적 회귀 테스트](docs/rite-cli.ko.md#화면-변경-비교) (Visual Regression Testing)** | 렌더링 모드에서 `snapshot`으로 기준 화면을 저장하고 `diff`로 같은 입력을 재생한 뒤 달라진 픽셀을 찾습니다. |
| **[프레임 프로파일링](docs/rite-cli.ko.md#프레임-성능-측정) (Frame Profiling)** | `timeline`으로 전환 중 요소의 위치를 추적하고 `./rite profile --components`로 프레임과 컴포넌트별 처리 시간을 측정합니다. |
| **[Agent Skills](.agents/skills/riteui/SKILL.md)** | 코딩 에이전트가 프로젝트의 `SKILL.md`를 읽고 RiteUI API 조회, 코드 수정, 동작 검증 순서를 따릅니다. |

앱 호스트는 호출자 인증과 사용자 승인을 담당하고, 에이전트 클라이언트는 모델과 작업을 선택합니다. 개발용 `--agent`는 신뢰하는 로컬 도구에만 허용하세요.

[현재 엔진](engine.lock.json)은 세 플랫폼 모두에서 권한 위임과 회수, 컴포넌트별 권한 검사, `lease`와 `present`를 지원합니다. `./rite setup`을 실행한 뒤 앱에서 `App::delegated_agent`로 위임을 활성화합니다. 연결마다 허용된 작업은 `capabilities`와 `tools/list`에서 확인합니다.

[실행 모드 비교](docs/agent-contracts.ko.md#실행-모드-선택) · [조명 제어 요청과 응답](docs/agent-contracts.ko.md#homi에서-결과까지-확인하기) · [Homi와 오픈 시네마 실행 및 검증](samples/ai-native/README.ko.md)

## AI 에이전트로 RiteUI 앱 만들기

`./rite new`는 [RiteUI 스킬](.agents/skills/riteui/SKILL.md)을 `.agents`와 `.claude`에 연결합니다. 스킬 없이도 CLI로 앱을 조작하고 JSON으로 결과를 받을 수 있습니다.

> Add를 누를 때마다 2씩 증가하도록 바꿔 줘. `steps.json`의 기대값을 먼저 2로 바꾸고, 수정 전후에 같은 검사를 실행해 줘.

| 앱에서 할 일 | 명령 |
| --- | --- |
| 필요한 API만 조회 | `./rite api Rules Button "Every component"` |
| 입력 재현과 결과 확인 | `./rite check --steps steps.json --compact --json` |
| 접근성 트리 조회 | `./rite tree --limit 12 --json` |
| 조작 후 요소 하나만 검사 | `./rite inspect --id count --steps steps.json --json` |
| 버튼 영역 캡처 | `./rite screenshot --id add --output target/add.png` |
| 컴포넌트별 성능 측정 | `./rite profile --steps steps.json --components --json` |

[빠른 실행](#빠른-실행)의 카운터에서 마지막 기대값만 `"2"`로 바꾸면 `expectation_failed`와 함께 `failedStep: 3`, `expected: "2"`, `actual: "1"`이 반환됩니다. 콜백의 `*n += 1`을 `*n += 2`로 고치고 같은 검사를 실행하면 `act` 결과가 `completed: 3`, `expectations: 2`가 됩니다.

### 오류 메시지에 담긴 수정 가이드

**Rust 컴포넌트**를 작성할 때 `ui!`의 자식 목록에 숫자를 바로 넣으면 RiteUI가 [컴파일러 오류의 `note`](app/llms.txt)에 숫자를 표시하는 코드 예시를 보여 줍니다.

```text
error[E0277]: `{integer}` cannot be a child here
   --> src/main.rs:14:24
    |
 14 |             children: [42],
    |                        ^^ not a component
    |
    = help: the trait `riteui::Component` is not implemented for `{integer}`
    = note: wrap plain values: `Text { text: value }` in `ui!`; `Option` and `Vec` of views are also accepted
```

에이전트는 안내에 나온 `Text`로 숫자를 감싸고 `./rite check`를 다시 실행할 수 있습니다.

```diff
- children: [42],
+ children: [Text { text: 42 }],
```

**A2UI 메시지**를 [검사할 때](app/agent-guide.md)도 [`./rite api guide`](app/agent-guide.md)와 같은 속성 정의를 사용합니다. MCP `render` 응답 하나로 여러 오류의 수정 방법을 확인할 수 있습니다.

```text
/createSurface/components/0/align: "middle" is not allowed here; use one of: fill, start, center, end
/createSurface/components/1/value: the user changes this, so it needs a path; use {"@path": "/value"} and put "Ada" into the data model
```

각 오류에는 `path`, `message`와 별도의 `hint`가 있습니다. `align`은 `"center"`로 바꾸고, 입력란은 `"/value"`에 연결한 뒤 `dataModel`에 `{"value": "Ada"}`를 넣습니다. [CLI](docs/rite-cli.ko.md#실패를-고칠-때)에서도 같은 안내를 받습니다. [사용자 정의 컴포넌트](docs/agent-contracts.ko.md#앱별-검증-규칙)에는 앱에 맞는 안내를 추가할 수 있습니다.

**빌드·실행 오류**가 발생하면 `./rite check --json`에서 확인 가능한 소스 위치와 수정 예시를 제공합니다. 배치 오류에는 해당 요소와 화면에서 측정한 위치·크기도 표시합니다.

<details>
<summary>컴파일러·런타임·레이아웃 검사에서 받은 수정 안내 더 보기</summary>

| 오류 상황 | RiteUI가 출력한 메시지 |
| --- | --- |
| 스위치에 정수 상태 연결 | `Bind a boolean state, e.g. value: cx.state(\|\| false).` |
| 화면을 구성하는 도중 상태 변경 | `` `State<i32>` changed inside `view`; change it in an event handler or `cx.task`, e.g. `on_click: move \|\| state.set(next)` `` |
| 카운터의 글자 영역을 3픽셀 너비로 제한 | `` src/main.rs:15: #count shows 3 of 19 pixels of its text; give it more width, `max_lines: 2` or `overflow: TextOverflow::Ellipsis` `` |

</details>

### MCP 연결

같은 세션에서 `act`로 화면을 조작하고 `tree`로 결과를 조회합니다. MCP 클라이언트의 stdio 설정에는 실행 파일의 절대 경로를 씁니다.

| 대상 | 상태 검사 | 포인터 입력과 캡처 |
| --- | --- | --- |
| 카운터 (`cargo build --features agent` 후) | `target/debug/rite-start --headless` | `target/debug/rite-start --agent` |
| SDK 내장 [A2UI](app/agent-guide.md) | `./rite mcp` | `./rite mcp --render` |

[CLI와 MCP](docs/rite-cli.ko.md) · [포인터 입력](docs/rite-cli.ko.md#실제-포인터-경로-검사) · [모션 검사](docs/rite-cli.ko.md#전환-중간-시점-확인) · [화면 비교](docs/rite-cli.ko.md#화면-변경-비교) · [에이전트 검증](docs/agent-contracts.ko.md)

## 지원 컴포넌트

[UI Gallery](samples/ui_gallery/README.ko.md)에서 RiteUI 공개 위젯 33종과 API 활용 예제 6개를 구분해 볼 수 있습니다. **이름**은 예제 코드, **API**는 [속성 정의](app/llms.txt)로 연결됩니다.

[입력과 선택](#입력과-선택) · [텍스트](#텍스트) · [레이아웃](#레이아웃) · [목록과 탐색](#목록과-탐색) · [알림과 대화상자](#알림과-대화상자) · [이미지와 그래픽](#이미지와-그래픽) · [미디어와 플랫폼](#미디어와-플랫폼) · [입력 이벤트와 모션](#입력-이벤트와-모션) · [공통 속성](app/llms.txt#L520-L575)

### 입력과 선택

| 이름 | 이미지 | API |
| --- | :---: | --- |
| [버튼](samples/ui_gallery/src/demos/controls.rs#L4-L32) | <img src="docs/images/components/button.png" width="240" alt="눌러 보세요 버튼과 비활성화 옵션"> | [`Button { text: "눌러 보세요", on_click }`](app/llms.txt#L126-L131) |
| [아이콘 버튼](samples/ui_gallery/src/demos/controls.rs#L59-L89) | <img src="docs/images/components/icon-button.png" width="240" alt="북마크 모양의 저장 버튼"> | [`IconButton { url, on_click }`](app/llms.txt#L217-L222) |
| [스위치](samples/ui_gallery/src/demos/controls.rs#L34-L57) | <img src="docs/images/components/switch.png" width="240" alt="알림이 켜진 스위치"> | [`Switch { value: on }`](app/llms.txt#L370-L377) |
| [체크박스](samples/ui_gallery/src/demos/controls.rs#L91-L113) | <img src="docs/images/components/checkbox.png" width="240" alt="새 소식만 선택한 두 체크박스"> | [`Checkbox { text: "새 소식", value: news }`](app/llms.txt#L162-L169) |
| [라디오 버튼](samples/ui_gallery/src/demos/controls.rs#L115-L138) | <img src="docs/images/components/radio.png" width="240" alt="오전과 오후 중 오전 선택"> | [`Radio { value: selected, on_select }`](app/llms.txt#L334-L339) |
| [라디오 그룹](samples/ui_gallery/src/demos/controls.rs#L140-L157) | <img src="docs/images/components/radio-group.png" width="240" alt="글자 크기 세 가지 중 보통 선택"> | [`RadioGroup { value: size, options }`](app/llms.txt#L486-L494) |
| [진행 표시줄](samples/ui_gallery/src/demos/controls.rs#L159-L212) | <img src="docs/images/components/progress-indicator.png" width="240" alt="절반이 채워진 진행 표시줄"> | [`ProgressIndicator { value: 0.5 }`](app/llms.txt#L322-L332) |

### 텍스트

| 이름 | 이미지 | API |
| --- | :---: | --- |
| [텍스트와 링크](samples/ui_gallery/src/demos/text.rs#L4-L38) | <img src="docs/images/components/text.png" width="240" alt="제목과 굵은 글자, 링크가 있는 문장"> | [`Text { styled: message }`](app/llms.txt#L379-L400) |
| [한 줄 입력](samples/ui_gallery/src/demos/text.rs#L60-L117) | <img src="docs/images/components/text-field.png" width="240" alt="한글 입력 문구와 글자 수 5 / 24가 보이는 입력란"> | [`TextField { value: name }`](app/llms.txt#L427-L451) |
| [여러 줄 편집](samples/ui_gallery/src/demos/text.rs#L119-L174) | <img src="docs/images/components/text-editor.png" width="240" alt="두 줄의 메모를 전체 선택한 모습"> | [`TextEditor { value: note }`](app/llms.txt#L402-L425) |
| [마크다운 뷰어](samples/ui_gallery/src/demos/text.rs#L176-L216) | <img src="docs/images/components/markdown.png" width="240" alt="제목과 목록, 인라인 코드를 표시한 문서"> | [`Markdown { text: source }`](app/llms.txt#L283-L288) |

### 레이아웃

| 이름 | 이미지 | API |
| --- | :---: | --- |
| [가로 배치](samples/ui_gallery/src/demos/layout.rs#L29-L45) | <img src="docs/images/components/row.png" width="240" alt="높이가 다른 타일 세 개를 가로로 배치"> | [`Row { spacing: 6, children }`](app/llms.txt#L341-L346) |
| [세로 배치](samples/ui_gallery/src/demos/layout.rs#L47-L63) | <img src="docs/images/components/column.png" width="240" alt="너비가 다른 타일 세 개를 세로로 배치"> | [`Column { spacing: 6, children }`](app/llms.txt#L171-L176) |
| [자동 줄바꿈](samples/ui_gallery/src/demos/layout.rs#L116-L135) | <img src="docs/images/components/flex.png" width="240" alt="한 줄에 네 개씩 줄바꿈한 타일"> | [`Flex { wrap: FlexWrap::Wrap, children }`](app/llms.txt#L192-L198) |
| [그리드](samples/ui_gallery/src/demos/layout.rs#L65-L114) | <img src="docs/images/components/grid.png" width="240" alt="첫 칸이 두 열을 차지하는 격자"> | [`Grid { columns, rows, children }`](app/llms.txt#L208-L215) |
| [겹쳐 놓기](samples/ui_gallery/src/demos/layout.rs#L137-L159) | <img src="docs/images/components/z-stack.png" width="240" alt="세 타일이 겹쳐 있고 3번이 맨 앞에 있는 화면"> | [`ZStack { children }`](app/llms.txt#L567) |
| [컴포넌트 배치](samples/ui_gallery/src/demos/layout.rs#L161-L199) | <img src="docs/images/components/place.png" width="240" alt="흰 영역의 왼쪽 위에 놓은 R 배지"> | [`Place { child: Text { text: "R" }, at: rect }`](app/llms.txt#L15-L18) |

### 목록과 탐색

| 이름 | 이미지 | API |
| --- | :---: | --- |
| [가상 목록](samples/ui_gallery/src/demos/lists.rs#L15-L47) | <img src="docs/images/components/list.png" width="240" alt="1,000개 항목 중 500번으로 이동한 목록"> | [`List { items, key, row }`](app/llms.txt#L242-L266) |
| [격자 목록](samples/ui_gallery/src/demos/lists.rs#L49-L88) | <img src="docs/images/components/grid-list.png" width="240" alt="번호가 있는 타일을 세 열로 배치한 목록"> | [`List { items, columns: 3, spacing: 8, key, row }`](app/llms.txt#L242-L266) |
| [섹션 목록](samples/ui_gallery/src/demos/lists.rs#L90-L117) | <img src="docs/images/components/section.png" width="240" alt="오늘과 어제로 나눈 목록"> | [`Section { key: "오늘", items }`](app/llms.txt#L506-L509) |
| [스크롤 영역](samples/ui_gallery/src/demos/lists.rs#L119-L149) | <img src="docs/images/components/scroll-view.png" width="240" alt="세로 스크롤 막대와 처음 네 항목"> | [`ScrollView { child: content }`](app/llms.txt#L348-L368) |
| [페이지 뷰어](samples/ui_gallery/src/demos/lists.rs#L151-L197) | <img src="docs/images/components/page-view.png" width="240" alt="두 번째 풍경과 2 / 3 표시가 보이는 페이지 뷰어"> | [`PageView { page, children }`](app/llms.txt#L299-L320) |
| [화면 전환](samples/ui_gallery/src/demos/lists.rs#L199-L253) | <img src="docs/images/components/navigation-stack.png" width="240" alt="이전 화면과 다음 화면으로 이동할 수 있는 두 번째 화면"> | [`NavigationStack { path, page }`](app/llms.txt#L496-L504) |

### 알림과 대화상자

| 이름 | 이미지 | API |
| --- | :---: | --- |
| [대화상자](samples/ui_gallery/src/demos/feedback.rs#L4-L50) | <img src="docs/images/components/dialog.png" width="240" alt="보라와 초록 중 하나를 고르는 대화상자"> | [`Dialog { header, child: choices }`](app/llms.txt#L178-L190) |
| [확인 대화상자](samples/ui_gallery/src/demos/feedback.rs#L52-L88) | <img src="docs/images/components/alert-dialog.png" width="240" alt="변경 사항을 저장할지 묻는 대화상자"> | [`AlertDialog { title, message }`](app/llms.txt#L79-L92) |
| [일시 알림](samples/ui_gallery/src/demos/feedback.rs#L90-L98) | <img src="docs/images/components/toast.png" width="240" alt="저장했습니다 알림"> | [`Toast::show("저장했습니다")`](app/llms.txt#L511-L518) |

### 이미지와 그래픽

| 이름 | 이미지 | API |
| --- | :---: | --- |
| [이미지 뷰어](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/image.png" width="240" alt="노을이 비친 호수와 산 그림"> | [`Image { url }`](app/llms.txt#L224-L240) |
| [프레임 애니메이션](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/animated-image.png" width="240" alt="여러 장의 풍경을 재생하는 화면"> | [`AnimatedImage { frames }`](app/llms.txt#L94-L114) |
| [로티 애니메이션](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/lottie.png" width="240" alt="궤도를 따라 움직이는 원과 재생 도구"> | [`Lottie { url, autoplay: true }`](app/llms.txt#L268-L281) |
| [벡터 드로잉](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/canvas.png" width="240" alt="곡선과 원으로 그린 언덕과 해"> | [`Canvas { view_box: (300., 156.), shapes }`](app/llms.txt#L133-L143) |
| [차트](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/chart.png" width="240" alt="두 데이터 계열을 비교하는 선 차트"> | [`Chart { line: series }`](app/llms.txt#L145-L160) |

### 미디어와 플랫폼

[갤러리 캡처](samples/ui_gallery/README.ko.md#플랫폼-예제의-범위)에는 외부 영상과 GL 화면이 포함되지 않습니다.

| 이름 | 이미지 | API |
| --- | :---: | --- |
| [미디어 프레임](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/media-surface.png" width="240" alt="앱이 보낸 프레임에 표시된 노란 공"> | [`MediaSurface { source }`](app/llms.txt#L290-L297) |
| [비디오 플레이어](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/video-player.png" width="240" alt="재생 중인 로컬 플레이어와 Lottie 미리보기"> | [`VideoPlayer { source, playback }`](app/llms.txt#L453-L462) |
| [웹 뷰](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/web-view.png" width="240" alt="WebKit으로 표시한 로컬 HTML 버튼"> | [`WebView { html }`](app/llms.txt#L464-L484) |
| [앱 위젯](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/app-widget.png" width="240" alt="로컬 위젯이 새 풍경을 표시한 상태"> | [`AppWidget { app_id, widget_id, content, size, period }`](app/llms.txt#L116-L124) |
| [OpenGL 표면](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/gl-surface.png" width="240" alt="GL 렌더링 요청과 콜백 횟수"> | [`GlSurface { callbacks }`](app/llms.txt#L200-L206) |

### 입력 이벤트와 모션

| 이름 | 이미지 | API |
| --- | :---: | --- |
| [포인터와 키보드](samples/ui_gallery/src/demos/events.rs#L3-L78) | <img src="docs/images/components/pointer-events.png" width="240" alt="클릭 횟수와 입력 이벤트를 확인하는 RiteUI 버튼"> | [`on_hover_event, on_touch_event, on_key, on_wheel`](app/llms.txt#L551-L555) |
| [드래그 앤 드롭](samples/ui_gallery/src/demos/events.rs#L80-L121) | <img src="docs/images/components/drag-drop.png" width="240" alt="끌어 놓을 RiteUI 타일과 대상 영역"> | [`draggable, on_drop`](app/llms.txt#L560-L561) |
| [상태 애니메이션](samples/ui_gallery/src/demos/events.rs#L123-L151) | <img src="docs/images/components/motion.png" width="240" alt="크기와 색이 바뀌는 도중의 도형"> | [`animate: Motion { seconds: 0.48 }`](app/llms.txt#L741-L748) |
