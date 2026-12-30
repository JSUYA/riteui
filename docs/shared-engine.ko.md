# Linux와 Tizen의 모든 앱이 쓰는 공용 엔진

[English](shared-engine.md) · **한국어**

모든 앱이 전체 기능을 담은 `libriteui.so.1` 하나를 쓴다. UI 프레임워크는 앱에 들어간다.
프로세스마다 뷰 트리, 입력, GPU 컨텍스트와 캐시는 독립적이다.

| `./rite build` 옵션 | 설치 내용 | 사용 환경 |
| --- | --- | --- |
| `--link shared` (기본) | 실행 파일, 리소스, `lib/libriteui.so.1` | 일반 설치. 앱마다 엔진 사본이 있다. |
| `--link platform` | 실행 파일과 리소스 | 플랫폼 이미지에 `libriteui.so.1`을 한 번 설치한다. |

## 앱 빌드

공유 빌드에는 신뢰할 수 있는 **대상별 공유 SDK**와 그 SDK를 만든 Rust 컴파일러, GNU binutils가 필요하다.
공유 SDK는 `shared.json`, `rust/`, `lib/`로 구성된다. 일반 `./rite setup`의 데스크톱 엔진과 별도다.
Tizen은 Tizen 11 대상 rootstrap과 SDK GCC, 해당 Rust 타깃이 필요하다.
SDK에 ARMv7용 11.0 rootstrap이 없으면 10.0 `device` rootstrap을 사용한다.
rootstrap에 Core Wayland, IMF, EGL 등 엔진이 쓰는 라이브러리가 없으면 CLI가 SONAME만으로 링크한다.
Open Cinema는 Tizen에서 미디어 재생·미디어 도구·TBM 라이브러리를, Linux에서 FFmpeg를 사용한다.

### 공개 릴리즈의 Tizen 엔진

x86_64 Linux에서 `./rite build -d tizen`을 실행할 때 엔진 소스가 없으면
[engine.lock.json](../engine.lock.json)의 `tizen`에 고정된 엔진을 내려받는다. GitHub 로그인은 필요 없다.
Rust 1.99.0과 대상 타깃을 한 번 설치한 뒤 기기에 맞춰 빌드한다.

| 기기 | `--arch` | Rust 타깃 |
| --- | --- | --- |
| TV | `arm` | `armv7-unknown-linux-gnueabi` |
| Raspberry Pi | `arm64` | `aarch64-unknown-linux-gnu` |
| 에뮬레이터 | `x86_64` | `x86_64-unknown-linux-gnu` |

```sh
rustup toolchain install stable
rustup toolchain install 1.99.0 --target armv7-unknown-linux-gnueabi
./rite build -d tizen samples/iot-home --arch arm
```

### 소스에서 엔진 빌드

```sh
# 최초 빌드에서 --engine에 엔진 소스 경로를 지정하면 공유 SDK를 만들고 위치를 출력한다.
./rite build -d tizen samples/iot-home --arch x86_64 --engine ../riteui-engine
# 위 출력의 "shared SDK" 디렉터리를 지정한다.
export RITEUI_ENGINE_DIR=/path/to/shared-sdk
for app in iot-home ui_gallery open-cinema; do
    ./rite build -d tizen "samples/$app" --arch x86_64 --link platform
done
```

`--engine`은 `RITEUI_ENGINE_DIR`보다 우선한다. 둘 다 생략하면 SDK 옆의 `../riteui-engine`을 찾고, 그것도 없으면 Tizen 빌드는 공개 릴리즈를 사용한다.
`--sdk`, `--sign`, `--no-sign`은 기존 Tizen 옵션이다. 서명된 패키지는 각 앱의 `tizen/build/` 아래에 생성된다.
동봉형은 `<id>-<arch>.tpk`, 플랫폼형은 `<id>-<arch>-platform.tpk`다.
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

## 공유 엔진과 앱 용량 확인

Linux 검사는 세 샘플의 `steps.json`을 MCP로 실행하고, 엔진의 파일 경로와 inode를 확인한다.
Tizen에서는 같은 아키텍처·링크 방식으로 빌드한 TPK를 앱당 하나씩 한 디렉터리에 모은다.
아래 명령은 앱의 런타임 의존성과 검색 경로, 동봉 라이브러리 해시를 검사하고 바이트 단위로 결과를 출력한다.

```sh
python3 tools/check_shared_apps.py /path/to/platform-tpks /path/to/tizen-export --tizen platform
python3 tools/check_shared_apps.py /path/to/shared-tpks /path/to/tizen-export --tizen shared
```

`executables_and_runtime`은 앱 실행 파일과 엔진의 합이다. `platform`은 한 벌, `shared`는 앱마다 한 벌을 더한다.
`unpacked_with_platform`은 리소스·매니페스트 등 압축 해제한 파일까지 포함한다. 실제 파일시스템 할당량과 다를 수 있다.
앱별 `tpk`는 다운로드 파일 크기다. 실행 중 PSS는 별도로 측정한다.

2026-12-30에 전체 기능으로 빌드한 크기다. 앱이 쓰는 기능과 상관없이 엔진은 같다.

| Tizen 릴리즈 엔진 | 바이트 | MiB |
| --- | ---: | ---: |
| ARM64 | 10,498,424 | 10.01 |
| ARMv7 | 9,115,224 | 8.69 |
| x86_64 | 12,481,008 | 11.90 |

| x86_64 앱 실행 파일 | 에이전트 없음 | 에이전트 포함 |
| --- | ---: | ---: |
| `iot-home` | 2.14 MiB | 3.28 MiB |
| `open-cinema` | 1.52 MiB | 2.66 MiB |
| `ui_gallery` | 3.60 MiB | 4.74 MiB |

JPEG 사진은 기기에 `libturbojpeg.so.0`이 있으면 그것을, 없으면 엔진의 디코더를 쓴다. PNG와 SVG는 OS의 zlib를 쓴다.
링커와 로더가 지원하면 RELR로 재배치 정보를 압축한다. SDK의 ARMv7 링커는 RELR을 지원하지 않는다.
미리 빌드한 엔진을 쓸 때도 CLI가 대상 rootstrap의 `GLIBC_ABI_DT_RELR` 지원을 확인한다.
검사가 실패하면 배포 이미지에 맞는 rootstrap으로 엔진을 다시 빌드한다.

프레임워크는 실행 파일에 들어간다. 새 앱과 샘플은 릴리즈 빌드에 `lto = "fat"`, `codegen-units = 1`,
`opt-level = "s"`를 지정해 앱이 쓰는 코드만 남긴다.

## Linux에서 핫 리로드

앱 디렉터리에서 `./rite dev --link shared`를 실행한다. 엔진 소스 검색 순서는 `build`와 같다.
처음에는 개발용 공유 SDK를 만든다.
이후에는 `./rite dev --engine /path/to/dev-sdk`로 출력된 `shared dev SDK` 디렉터리를 재사용할 수 있다.
앱 코드 저장 시 엔진은 다시 빌드하지 않는다.

일반 `./rite dev`는 기존 데스크톱 SDK를 사용한다. 개발용 공유 SDK에는 핫 리로드 기능이 있어 배포용 `./rite build`와 서로 바꿔 쓸 수 없다.

## 플랫폼 통합과 업데이트

1. `lib/libriteui.so.1`을 플랫폼의 해당 ABI용 신뢰된 라이브러리 검색 경로에 설치한다.
   시스템 이미지 담당자가 로더 설정, Tizen 앱 접근 정책, 배포 라이선스와 고지를 확인한다.
   `rust/`에는 특정 컴파일러용 프레임워크와 호스트 매크로가 들어 있다. 기기에 복사하지 않는다.
2. 플랫폼형 앱을 설치한다. CLI는 OS 파티션을 변경하지 않는다.
   플랫폼형 실행 파일은 앱 로컬 검색 경로를 추가하지 않는다. 엔진이 없으면 로더가 실행을 거부한다.
3. 엔진을 바꿀 때는 새 `libriteui.so.1`로 파일만 교체한다. 앱을 다시 빌드하지 않는다. 함수와 연산은 추가만 한다.
   새 엔진용 앱이 옛 엔진에 없는 연산을 부르면 오류를 받으므로, 앱들이 요구하는 가장 새로운 엔진을 설치한다.
   호환되지 않는 엔진은 `libriteui.so.2`가 된다.
   SHA-256은 파일 손상을 확인한다. SDK 출처는 배포 채널에서 별도로 검증한다.

릴리즈 엔진 내부에서 panic이 나면 앱 프로세스가 끝난다. 앱 콜백의 panic은 엔진까지 가지 않는다.
