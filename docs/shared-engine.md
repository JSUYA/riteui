# The engine for all applications on Linux and Tizen

**English** · [한국어](shared-engine.ko.md)

Every app uses the same `libriteui.so.1`, which has all features. The UI framework is part of the app.
Each process owns its view tree, input state, GPU contexts and caches.

| `./rite build` option | Package contents | Deployment |
| --- | --- | --- |
| `--link shared` (default) | Executable, assets, `lib/libriteui.so.1` | Each app carries the engine. |
| `--link platform` | Executable and assets | Install `libriteui.so.1` once in the OS image. |

## Build apps

Use a trusted shared SDK export for the target, the Rust compiler that built it and GNU binutils.
The export contains `shared.json`, `rust/` and `lib/`. It is separate from the desktop bundle installed by `./rite setup`.
For Tizen, use an SDK GCC and a Tizen 11 target rootstrap, and install the matching Rust target.
ARMv7 falls back to the 10.0 `device` rootstrap when the SDK has no 11.0 one.
The CLI links Core Wayland, IMF, EGL and other engine libraries by SONAME when the rootstrap omits them.
Open Cinema needs the media player, media tool and TBM on Tizen and FFmpeg on Linux.

### Tizen engines from the public release

On an x86_64 Linux host, `./rite build -d tizen` downloads the engine pinned under `tizen` in
[engine.lock.json](../engine.lock.json) when there is no engine checkout. It needs no GitHub login.
Install Rust 1.99.0 and the target once, then build for the device.

| Device | `--arch` | Rust target |
| --- | --- | --- |
| TV | `arm` | `armv7-unknown-linux-gnueabi` |
| Raspberry Pi | `arm64` | `aarch64-unknown-linux-gnu` |
| Emulator | `x86_64` | `x86_64-unknown-linux-gnu` |

```sh
rustup toolchain install stable
rustup toolchain install 1.99.0 --target armv7-unknown-linux-gnueabi
./rite build -d tizen samples/iot-home --arch arm
```

### Engines built from source

```sh
# First build from source. The CLI prints the shared SDK location.
./rite build -d tizen samples/iot-home --arch x86_64 --engine ../riteui-engine
# Use the printed "shared SDK" directory for every app in the image.
export RITEUI_ENGINE_DIR=/path/to/shared-sdk
for app in iot-home ui_gallery open-cinema; do
    ./rite build -d tizen "samples/$app" --arch x86_64 --link platform
done
```

The CLI looks for `--engine`, then `RITEUI_ENGINE_DIR`, then `../riteui-engine` next to the SDK. Tizen builds then use the release.
Use the usual Tizen `--sdk`, `--sign` or `--no-sign` options. Signed packages under the app's `tizen/build/`
are named `<id>-<arch>.tpk` or `<id>-<arch>-platform.tpk`.
Modes share an app ID, so installing another mode updates the installed app.

For Linux, use a Linux export. These commands run in the SDK checkout and enable the agent for testing.

```sh
export RITEUI_ENGINE_DIR=/path/to/linux-shared-sdk
for mode in shared platform; do
    for app in iot-home ui_gallery open-cinema; do
        ./rite build -d linux "samples/$app" --link "$mode" --features agent
    done
done
python3 tools/check_shared_apps.py target/linux/packages "$RITEUI_ENGINE_DIR"
```

Deploy the Linux package under `target/linux/packages/<mode>/<app>/` including `bin/assets/` if present.
Use `--target-dir` to override the output root.

## Check the shared runtime and app sizes

The Linux check runs each sample’s `steps.json` through MCP and checks the path and inode of the engine.
For Tizen, put one TPK per app in a directory, all for the same architecture and link mode.
These commands check executable dependencies, loader paths and bundled library hashes, then print byte counts.

```sh
python3 tools/check_shared_apps.py /path/to/platform-tpks /path/to/tizen-export --tizen platform
python3 tools/check_shared_apps.py /path/to/shared-tpks /path/to/tizen-export --tizen shared
```

`executables_and_runtime` counts the executables plus one engine for `platform`, or one per app for `shared`. `unpacked_with_platform` also includes resources, manifests and other extracted files.
Filesystem allocation can differ. The per-app `tpk` is the download size. Measure process PSS separately.

Measured on 2026-12-30 with all features. The engine is the same whatever an app uses.

| Tizen release engine | Bytes | MiB |
| --- | ---: | ---: |
| ARM64 | 10,498,424 | 10.01 |
| ARMv7 | 9,115,224 | 8.69 |
| x86_64 | 12,481,008 | 11.90 |

| x86_64 executable | Without the agent | With the agent |
| --- | ---: | ---: |
| `iot-home` | 2.14 MiB | 3.28 MiB |
| `open-cinema` | 1.52 MiB | 2.66 MiB |
| `ui_gallery` | 3.60 MiB | 4.74 MiB |

The engine uses `libturbojpeg.so.0` for JPEG photos when the device has it, and its own decoder otherwise.
PNG and SVG use the system zlib. Relative relocations are packed when the target linker and loader support it,
which the SDK's ARMv7 linker does not. The CLI checks the target rootstrap for `GLIBC_ABI_DT_RELR` even with a
prebuilt export. If the check fails, rebuild against a rootstrap matching the device.

The framework is part of the executable. New apps and the samples set `lto = "fat"`, `codegen-units = 1` and
`opt-level = "s"` for release builds to keep only what the app uses.

## Hot reload on Linux

Run `./rite dev --link shared` in the app directory. It looks for engine sources in the same order as `build`.
The first run builds a development export. Reuse the printed `shared dev SDK` directory with
`./rite dev --engine /path/to/dev-sdk`.
Saving app code leaves the engine loaded.

Plain `./rite dev` still uses the pinned desktop SDK. Only development exports enable hot reload.
The CLI rejects production exports for hot reload and development exports for `./rite build`.

## Platform integration and upgrades

1. Install `lib/libriteui.so.1` in a trusted loader path for the target ABI.
   Check the system loader configuration, Tizen access policy and redistribution notices for your image.
   Keep `rust/` on the build host. It has the framework for one compiler version and host macros.
2. Install platform packages. The CLI leaves OS partitions untouched.
   Platform executables have no local search path. Without the engine they fail at load time.
3. Replace the file with a newer `libriteui.so.1` without rebuilding apps. Its functions and operations are only
   ever added. An app built for a newer engine gets an error for an operation that an older one lacks, so
   install the newest engine that any app needs. An incompatible engine would be `libriteui.so.2`.
   SHA-256 detects file corruption. Authenticate the SDK separately through your distribution channel.

A panic inside a release engine ends the app's process. Panics in the app's own callbacks do not reach the engine.
