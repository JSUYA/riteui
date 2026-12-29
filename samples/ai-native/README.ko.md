# 위임형 MCP 데모

[English](README.md) · **한국어**

`App::delegated_agent`, `App::presentations`, `adapters::shared_rgba_frame`을 포함한 검증된 Rust SDK 번들이 필요합니다. 저장소의 r2에는 이 API가 없어 기존 샘플과 별도로 빌드합니다. Rust 1.99.0과 SDL2를 설치하고 Python 3.11 이상, `rsync`, `ps`, [FFmpeg](../open-cinema/README.ko.md)를 PATH에서 실행할 수 있게 준비합니다. Ubuntu 24.04에서는 배포판의 `ffmpeg` 패키지로 검증했습니다.

샘플 저장소 루트에서 `SDK`를 호스트에 맞는 새 번들을 풀어 놓은 절대 경로로 지정합니다. 앱이 소스 위치에서 이미지와 영상을 찾으므로 빌드 뒤에도 해당 디렉터리를 유지합니다.

```sh
mkdir -p "${SDK:?Set SDK to the unpacked v3 Rust SDK directory}/samples"
for part in ai-native iot-home open-cinema; do
    rsync -a --exclude target "samples/$part/" "$SDK/samples/$part/"
done
cd "$SDK"
for app in iot-home open-cinema; do
    (cd "samples/$app" && cargo rustc --locked --release --target-dir target --features agent -- --cfg riteui_ai_native &&
        cp "target/release/$app" "$SDK/$app") || exit 1
done
python3 samples/ai-native/verify.py ./iot-home ./open-cinema --out captures --show
```

`--show`를 빼면 창을 띄우지 않고 검사합니다. MCP 클라이언트에서 직접 사용하려면 stdio 서버 명령에 각 실행 파일의 절대 경로를 넣고 인자를 `["--delegated"]`로 지정합니다. 연결을 끊을 때 앱도 닫으려면 환경 변수 `RITEUI_AGENT_EXIT_ON_EOF=1`을 설정합니다. 로컬에서 데모를 실행한 프로세스에 5분간 권한을 부여합니다. 이 실행기와 개발용 `--agent`를 외부 네트워크에 공개하지 마세요. 제품에서는 호스트가 호출자 인증과 권한 정책, 사용자 승인 절차를 제공해야 합니다.

1. `tools/list`와 `capabilities`를 조회합니다. Homi에서 `present`에 `{"action":"open","role":"assistant"}`를 전달합니다. 오픈 시네마에서는 역할을 `pip`로 바꿉니다. 두 앱 모두 화면을 넘는 영역을 요청해서 크기나 위치가 조정됩니다. 반환된 `window`를 `observe`, `tree`, `act`, `screenshot`에 전달합니다. 생략하면 기본 창을 조작합니다. 닫을 때는 같은 역할에 `action`을 `close`로 바꾸고 반환된 `window` ID를 지정합니다. PiP가 두 개일 때 ID를 생략하면 `window_required`가 반환됩니다.
2. Homi에서 `lamp-toggle`을 누르면 보조 창의 `lamp-status`는 ‘꺼짐’, 기본 창의 `power-1`은 `checked: false`가 됩니다. 에어컨(`power-2`) 조작은 거부되고 켜진 상태가 유지됩니다. 도어록(`power-7`) 요청은 `confirmation_required`에서 멈춥니다. 기본 세션의 `lease`에 `{"id":"note","property":"data","path":"/text","value":"저녁에 독서","ttlMs":10000}`을 전달합니다. 보조 창에서 메모를 수정하고 같은 요청에서 `value`를 `null`로 바꾸면 수정한 내용이 남습니다. 마지막에 사용자가 보조 창의 **어시스턴트 권한 회수**를 누르면 보조 창이 닫히고 이후 `act` 요청은 `delegation_revoked`로 거부됩니다.
3. 오픈 시네마에서 `toggle`로 영상을 멈춥니다. 기본 창에서 `next`를 눌러도 PiP의 기존 제목이 유지되는지 확인합니다. 두 번째 PiP를 열면 새 작품이 재생되고 첫 PiP는 일시 정지 상태로 남습니다. 세 번째 창은 `presentation_limit`으로 거부됩니다. 두 번째 창만 닫고 해당 ID를 조회하면 `unknown_window`가 반환됩니다. 첫 창에서 `forward`로 10초 이동합니다. 기본 창에서 `play`로 다음 작품을 재생하고 PiP에서 기존 작품을 다시 재생합니다. 두 영상이 모두 움직이는지, 기본 창에서 `exit`로 재생을 종료해도 PiP의 영상이 계속 움직이는지 확인합니다. PiP를 닫고 다시 열면 새로 선택한 작품이 재생됩니다. 데스크톱에서는 무음 로컬 영상을 사용합니다.
4. [검증 스크립트](verify.py)는 각 PiP의 픽셀 변화를 따로 측정해 어느 영상이 움직이는지 확인합니다. 두 앱에서 `profile`이 목록에서 빠지고 직접 호출해도 거부되는지, 호출자 사칭과 좌표 입력을 거부하는지, 효과 해제와 만료 후 픽셀이 복원되는지 검사합니다. RSS에는 할당기가 보관한 여유 메모리도 포함됩니다. Tizen 버퍼 처리와 실제 디스플레이의 출력 간격은 별도로 측정합니다.

PiP만 측정하려면 위의 `verify.py` 명령에 `--pip-only`를 추가합니다. `--show`를 빼면 화면 없이 실행됩니다. 기본 창에서 영상을 재생하거나 캡처하지 않고 PiP를 8번 열고 닫습니다. 매번 창 ID가 무효화되고 FFmpeg가 종료되는지 확인한 뒤 앱의 RSS를 KiB로 표시합니다. 추가로 `pgrep`이 필요합니다.

성능 비교는 기준 SDK와 후보 SDK에서 각 앱을 `cargo build --locked --release --features agent`로 빌드한 뒤 진행합니다. 같은 컴퓨터에서 다른 부하가 없는 상태로 샘플 저장소 루트에서 실행합니다. `APP`에는 `iot-home` 또는 `open-cinema`를, `BEFORE`와 `AFTER`에는 두 실행 파일의 절대 경로를 넣습니다.

```sh
python3 tools/compare_frames.py "$BEFORE" "$AFTER" --sample "$APP" --json
python3 samples/ai-native/check_budget.py "$APP" "$BEFORE" "$AFTER"
```

첫 검사는 1920×1280과 3840×2560에서 픽셀을 대조합니다. 두 번째 검사는 1920×1280에서 앱의 `profile.json`을 세 쌍으로 교차 실행해 지표별 중앙값을 비교합니다. 작업 시간 중앙값, p95, 최대 RSS 중 하나라도 2%를 초과해 늘거나 후보의 p95가 16.67ms를 넘으면 실패합니다.
