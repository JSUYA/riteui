# Linux와 Tizen의 공유 엔진

[English](shared-engine.md) · **한국어**

같은 플랫폼에서 여러 앱을 배포할 때 한 번 내보낸 엔진으로 모든 앱을 빌드한다.
앱의 Rust API와 상태 관리 방법은 그대로다. 프로세스마다 뷰 트리, 입력, GPU 컨텍스트와 캐시는 독립적이다.

| `./rite build` 옵션 | 설치 내용 | 사용 환경 |
| --- | --- | --- |
| `--link shared` (기본) | 실행 파일, 리소스, 앱 전용 `lib/` | 일반 설치. 앱마다 라이브러리 사본이 있다. |
| `--link platform` | 실행 파일과 리소스 | 플랫폼 이미지에 같은 엔진과 Rust 표준 라이브러리를 한 번 설치한다. |
| `--link static` | 실행 파일에 엔진 연결, 리소스 별도 | 기존 빌드와 비교. Linux는 고정된 데스크톱 SDK, Tizen은 엔진 소스를 사용한다. |

## 앱 빌드

공유 빌드에는 신뢰할 수 있는 **대상별 공유 SDK**와 동일한 `rustc +stable -vV`, GNU binutils가 필요하다.
공유 SDK는 `shared.json`, `rust/`, `lib/`로 구성된다. 일반 `./rite setup`의 데스크톱 엔진과 별도다.
엔진 소스에서 직접 만들 때는 `patchelf`도 설치한다. Ubuntu에서는 `sudo apt install patchelf binutils`로 준비할 수 있다.
Tizen은 Tizen 11 Core Wayland, AppFW, IMF, GLib, EGL/GLES가 포함된 대상 rootstrap과 SDK GCC, 해당 Rust 타깃이 필요하다.
Open Cinema는 Tizen에서 미디어 재생·미디어 도구·TBM 라이브러리를, Linux에서 FFmpeg를 사용한다.

```sh
# 최초 빌드에서 --engine에 엔진 소스 경로를 지정하면 공유 SDK를 만들고 위치를 출력한다.
./rite build -d tizen samples/iot-home --arch x86_64 --engine ../riteui-engine
# 위 출력의 "shared SDK" 디렉터리를 지정한다.
export RITEUI_ENGINE_DIR=/path/to/shared-sdk
for app in iot-home ui_gallery open-cinema; do
    ./rite build -d tizen "samples/$app" --arch x86_64 --link platform
done
```

`--engine`은 `RITEUI_ENGINE_DIR`보다 우선한다. 둘 다 생략하면 SDK 옆의 `../riteui-engine`을 찾는다.
`--sdk`, `--sign`, `--no-sign`은 기존 Tizen 옵션이다. 서명된 패키지는 각 앱의 `tizen/build/` 아래에 생성된다.
동봉형은 `<id>-<arch>.tpk`, 플랫폼형은 `<id>-<arch>-platform.tpk`, 정적 빌드는 `<id>-<arch>-static.tpk`다.
같은 앱의 패키지 ID는 동일하다. 서로 다른 방식으로 설치하면 기존 앱이 업데이트된다.

Linux에서는 Linux용 공유 SDK를 지정한다. 아래 명령은 SDK 저장소에서 실행하며 `--features agent`는 검증용이다.

```sh
export RITEUI_ENGINE_DIR=/path/to/linux-shared-sdk
for mode in shared platform; do
    for app in iot-home ui_gallery open-cinema; do
        ./rite build -d linux "samples/$app" --link "$mode" --features agent
    done
done
python3 tools/check_shared_apps.py target/linux/packages "$RITEUI_ENGINE_DIR"
```

Linux 패키지는 `target/linux/packages/<mode>/<app>/`에 생성된다. `--target-dir`로 출력 루트를 바꿀 수 있다.
샘플의 `bin/assets/`도 함께 배포한다.

## Linux에서 핫 리로드

앱 디렉터리에서 `./rite dev --link shared`를 실행한다. 엔진 소스 검색 순서는 `build`와 같다.
처음에는 개발용 공유 SDK를 만들고 세션별 `lib/`에 엔진과 Rust 표준 라이브러리를 복사한다.
이후에는 `./rite dev --engine /path/to/dev-sdk`로 출력된 `shared dev SDK` 디렉터리를 재사용할 수 있다.
앱 코드 저장 시 엔진은 다시 빌드하지 않는다.

일반 `./rite dev`는 기존 데스크톱 SDK를 사용한다. 개발용 공유 SDK에는 핫 리로드 기능이 있어 배포용 `./rite build`와 서로 바꿔 쓸 수 없다.

## 플랫폼 통합과 업데이트

1. 공유 SDK의 `lib/`에서 두 파일만 플랫폼의 해당 ABI용 신뢰된 라이브러리 검색 경로에 설치한다.
   시스템 이미지 담당자가 로더 설정, Tizen 앱 접근 정책, 배포 라이선스와 고지를 확인한다.
   `rust/`에는 컴파일용 메타데이터와 호스트 매크로가 들어 있다. 기기에 복사하지 않는다.
2. 같은 SDK로 빌드한 플랫폼형 앱을 설치한다. CLI는 OS 파티션을 변경하지 않는다.
   플랫폼형 실행 파일은 앱 로컬 검색 경로를 추가하지 않는다. 지정된 버전이 없으면 로더가 실행을 거부한다.
3. 엔진을 바꿀 때 새 버전을 먼저 설치하고 앱들을 다시 빌드해 교체한다. 기존 앱이 남아 있으면 이전 파일도 유지한다.
   Rust ABI는 버전 간 호환을 보장하지 않는다. 파일 이름 변경이나 심볼릭 링크로 다른 버전을 대체하면 안 된다.
   SHA-256은 파일 손상을 확인한다. SDK 출처는 배포 채널에서 별도로 검증한다.

동봉형은 엔진의 전체 기능을 포함하므로 앱 하나의 용량이 정적 빌드보다 커질 수 있다.
설치 중복과 코드 페이지 공유는 실제로 여러 프로세스가 같은 파일을 사용하는 플랫폼형에서 확인한다.
