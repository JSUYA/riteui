# RiteUI 기여 안내

[English](CONTRIBUTING.md) · **한국어**

공개 저장소에는 CLI, 설치 도구, Rust 바인딩, 세션 클라이언트, 샘플과 테스트가 있습니다. 사전 컴파일된 엔진에서 문제가 발생하면 작은 앱이나 A2UI 메시지로 재현해 주세요.

## 문제 제보

1. SDK에서 `git rev-parse HEAD`와 `./rite version --json` 결과를 기록합니다. 빌드 문제라면 SDK를 연결한 앱 디렉터리에서도 `./rite doctor --json`을 실행합니다.
2. 운영체제, CPU 아키텍처, 실행 명령, 기대한 결과와 실제 출력을 적습니다. 입력 문제라면 재현에 필요한 최소 [시나리오](../docs/agent-contracts.ko.md)를 첨부합니다. 포인터 문제에는 창 크기와 화면 배율도 포함합니다.
3. [공개 이슈](https://github.com/JSUYA/riteui/issues/new)를 열기 전에 화면 캡처, 로그, 경로에 담긴 개인 정보를 지웁니다.

## 변경 사항 제출

`main`에서 작업 브랜치를 만듭니다. 엔진 소스와 빌드 결과물은 SDK 커밋에서 제외하고 샘플에서는 [공개 API](../app/llms.txt)를 사용합니다. 명령이 바뀌면 한국어와 영어 안내를 함께 수정합니다.

| 변경 사항 | SDK 루트에서 실행할 검사 |
| --- | --- |
| 설치 도구, 메타데이터, 패키징 | `./rite test --stage boundary` |
| 에이전트 동작 | `cargo test --locked -p riteui --features agent --test agent` |
| CLI 렌더링 | `python3 tools/test_render.py` |
| SDK 전체와 샘플 | [의존성 설치](../README.ko.md#sdk-테스트) 후 `./rite test` |

풀 리퀘스트에는 기존 동작의 재현 방법, 실행한 검사와 플랫폼을 적습니다. 러너가 시작되지 않아 확인할 수 없었던 항목도 표시해 주세요.

## 기존 앱 업그레이드

업데이트 전에 정상 동작하는 SDK 커밋, 엔진 태그, 앱의 Rust 버전과 시나리오 결과를 저장합니다. 변경 사항이 없는 SDK `main`에서 `./rite upgrade`를 실행하면 최신 커밋과 그에 맞는 엔진을 받습니다. 현재 커밋을 유지하려면 `./rite setup`으로 검증합니다.

- **Rust 앱** — 앱의 `rust-toolchain.toml`과 [SDK 설정](../rust-toolchain.toml)을 비교하고 다시 빌드한 뒤 앱의 테스트를 실행합니다. 엔진의 Rust 라이브러리는 컴파일러와 호스트에 종속됩니다.
- **세션 클라이언트** — ABI 1과 설치된 `engine/include/riteui.h`를 확인합니다. 리비전 1과 2는 모두 ABI 1을 사용하지만 창을 여는 `riteui_run_surface`는 리비전 2부터 제공됩니다.
- **MCP 클라이언트** — `./rite api schema`를 비교하고 저장한 메시지를 다시 실행합니다. 이전 버전을 확인하려면 별도 디렉터리에 기록해 둔 SDK 커밋을 체크아웃하고 `./rite setup` 후 해당 앱 버전과 함께 테스트합니다.

## 기여하면 좋은 분야

저전력 ARM64 Linux 보드의 [실기기 측정 결과](../docs/renderer-performance.ko.md#linux-패널에서-측정하기), 접근성 시나리오, SDK 리비전 간 업그레이드 사례는 프리뷰를 평가하는 데 도움이 됩니다. 실제 보드와 호스팅된 러너의 측정 결과는 구분해 주세요.
