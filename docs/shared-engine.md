# Shared engine on Linux and Tizen

**English** · [한국어](shared-engine.ko.md)

Build all apps for a platform against one shared SDK export. The Rust UI API stays the same.
Each process owns its view tree, input state, GPU contexts and caches.

| `./rite build` option | Package contents | Deployment |
| --- | --- | --- |
| `--link shared` (default) | Executable, assets, private `lib/` | Each app carries its own runtime. |
| `--link platform` | Executable and assets | Install the matching runtime once in the OS image. |
| `--link static` | Engine linked into executable, separate assets | Uses the pinned desktop SDK on Linux and the engine source on Tizen. |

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
are named `<id>-<arch>.tpk`, `<id>-<arch>-platform.tpk` or `<id>-<arch>-static.tpk`.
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

The Linux check runs each sample’s `steps.json` through MCP and checks the paths and inodes of both runtime libraries.
For Tizen, put one TPK per app in a directory, all for the same architecture and link mode.
These commands check executable dependencies, loader paths and bundled library hashes, then print byte counts.

```sh
python3 tools/check_shared_apps.py /path/to/platform-tpks /path/to/tizen-export --tizen platform
python3 tools/check_shared_apps.py /path/to/shared-tpks /path/to/tizen-export --tizen shared
```

`executables_and_runtime` counts the executables plus one engine and standard library pair for `platform`,
or one pair per app for `shared`. `unpacked_with_platform` also includes resources, manifests and other extracted files.
Filesystem allocation can differ. The per-app `tpk` is the download size. Measure process PSS separately.

The r5 engines measure 25.0 MiB on ARMv7, 25.5 MiB on ARM64 and 28.1 MiB on x86_64.
In an earlier Tizen 11 x86_64 build the engine measured 27.92 MiB, or 29.04 MiB with the Rust standard library.
The Homi, UI Gallery and Open Cinema executables plus the runtime occupied 35.44 MiB with a platform
copy and 93.53 MiB with bundled copies. These figures exclude app resources and package compression.

The shared engine uses the OS JPEG decoder when the rootstrap supplies `libturbojpeg.so.0`.
The exporter also uses system zlib for PNG and SVG when both `libz.so` and `libz.so.1`
are present and packs relative relocations when the target linker and loader support RELR.
The SDK's ARMv7 linker does not support RELR.
The CLI checks the target rootstrap for the required libraries and `GLIBC_ABI_DT_RELR` support
even with a prebuilt export. If the check fails, rebuild against a rootstrap matching the device.
See the [Tizen measurements and validation log (Korean)](https://github.com/riteui/riteui-engine/blob/main/docs/shared-engine-size.ko.md).

## Hot reload on Linux

Run `./rite dev --link shared` in the app directory. It looks for engine sources in the same order as `build`.
The first run builds a development export and copies the engine and Rust standard library into the session's `lib/`.
Reuse the printed `shared dev SDK` directory with `./rite dev --engine /path/to/dev-sdk`.
Saving app code leaves the engine loaded.

Plain `./rite dev` still uses the pinned desktop SDK. Only development exports enable hot reload.
The CLI rejects production exports for hot reload and development exports for `./rite build`.

## Platform integration and upgrades

1. Install both files from the export's `lib/` in a trusted loader path for the target ABI.
   Check the system loader configuration, Tizen access policy and redistribution notices for your image.
   Keep `rust/` on the build host. It contains compiler metadata and host macros.
2. Install platform packages built against that exact export. The CLI leaves OS partitions untouched.
   Platform executables have no local search path. Missing versions fail at load time.
3. Install new versions side by side, rebuild the apps, and retain old libraries while any apps still need them.
   Rust ABI compatibility across builds is not guaranteed. Never alias another build to the requested file name.
   SHA-256 detects file corruption. Authenticate the SDK separately through your distribution channel.

Bundling the full runtime can make an individual app larger than a static build.
Cross-app file and code-page sharing requires mapping the same files on the platform.
