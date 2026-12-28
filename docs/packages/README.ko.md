# RiteUI SDK

[English](README.md) · **한국어**

이 문서는 macOS와 Linux용 독립 실행 SDK 패키지를 설명합니다. 공개 엔진과 MCP 파일을 설치하려면 [저장소 설치 안내](https://github.com/JSUYA/riteui/blob/main/README.ko.md#엔진-설치)를 따르세요.
세 패키지 모두 CLI, MCP 호스트, 스키마, 에이전트 스킬을 포함합니다.
Python 3.11 이상과 SDL2가 필요합니다. macOS에서는 `brew install sdl2`, Ubuntu에서는
`sudo apt install libsdl2-dev libfontconfig-dev`를 실행합니다.

| 패키지 | 포함 내용 | 용도 |
| --- | --- | --- |
| ai | 독립 실행 호스트 | Cargo 없이 화면 생성·검사 |
| session | ABI 1 라이브러리, C 헤더, Rust 클라이언트 | 엔진의 Rust 라이브러리 없이 헤드리스 세션과 A2UI 창 실행 |
| rust | 앱 프레임워크, 매크로, 사전 컴파일한 Rust 의존성 | Rust 1.99.0으로 네이티브 앱 개발·핫 리로드 |

배포자가 제공한 패키지 체크섬을 확인한 뒤 압축을 풉니다. 플랫폼과 버전별로 설치 폴더를 구분합니다.

세션 패키지의 `session/examples/window.rs` 예제는 다음 명령으로 실행합니다.
`cargo run --manifest-path session/Cargo.toml --example window`
신뢰할 수 있는 MCP 클라이언트에 창 제어를 허용할 때만 `-- --agent`를 붙입니다.

## AI 에이전트

stdio MCP 설정에 `rite`의 절대 경로와 인자 `["mcp","--render"]`를 등록합니다.
`guide`를 조회한 뒤 `main` 화면에 A2UI 메시지를 보냅니다. 압축을 푼 폴더에서 직접 확인할 수도 있습니다.

```sh
echo '{"createSurface":{"surfaceId":"main","components":[{"id":"root","component":"Text","text":"Hello"}]}}' > screen.jsonl
./rite check --messages screen.jsonl --json
./rite screenshot --messages screen.jsonl --output hello.png
```

`./rite api guide`와 `./rite api schema`로 컴포넌트 규칙을 조회합니다.
`./rite link DIRECTORY`로 프로젝트에 스킬을 연결합니다. 연결한 뒤에는 SDK 위치를 유지합니다.

## Rust 앱

```sh
./rite new my-app
cd my-app
./rite check --steps steps.json --json
./rite dev
```

저장하면 코드를 다시 불러옵니다. 종료는 q 또는 Ctrl+C입니다. 배포용 빌드는 `cargo build --release`로 만들고,
`./rite profile --steps steps.json --release --json`으로 프레임 처리 시간을 측정합니다.
`./rite api Button`으로 API를 조회합니다. Rust 패키지는 컴파일러와 실행 플랫폼이 고정됩니다.
사전 컴파일한 Rust 파일에는 메타데이터와 제네릭 코드가 포함됩니다. 비공개 프리뷰 패키지를 받은 경우 승인된 그룹 안에서만 공유하세요.
엔진 바이너리는 소프트웨어 렌더러를 포함합니다.

## 세션 클라이언트

session 패키지에서 실행 프로세스의 환경 변수로 macOS는 `DYLD_LIBRARY_PATH="$PWD/engine/lib"`,
Linux는 `LD_LIBRARY_PATH="$PWD/engine/lib"`를 지정합니다.
`cargo test --manifest-path session/Cargo.toml --locked`로 검증합니다.
`session/tests/transport.rs` 예제처럼 UI 스레드에서 `Session::new`로 생성하고 `Session::call`로 도구를 호출합니다.
도구 오류에는 수정 가이드가 포함됩니다. 화면 캡처와 성능 측정은 렌더링을 지원하는 MCP 호스트를 사용합니다.

SDK 소스에는 Apache-2.0(`LICENSE`)을 적용합니다. 바이너리를 배포하기 전에 릴리스 조건, `engine/licenses/RiteUI.txt`와 `engine/licenses/`의 의존성별 고지를 확인하세요.
