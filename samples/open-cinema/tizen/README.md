# Tizen packaging for Open Cinema (`org.riteui.opencinema`)

Files in this directory:

- [`tizen-manifest.xml`](tizen-manifest.xml) — Tizen package metadata, executable name (`open-cinema`), label (`RiteUI Open Cinema`), and launcher icon.
- [`project_def.prop`](project_def.prop) — default target properties (`ARCH`, `API_VERSION`, `PROFILE`).
- [`shared/res/ic_launcher.png`](shared/res/ic_launcher.png) — launcher icon bundled into the TPK.
- [`.gitignore`](.gitignore) — excludes generated `build/` staging files and `.tpk` archives.

## Build and run

Run from `samples/open-cinema`:

```sh
./rite build -d tizen
./rite run -d tizen
```

Common target overrides:

```sh
./rite build -d tizen --arch arm64 --api 11.0 --sign platform
./rite build -d tizen --arch arm --api 11.0 --profile common
./rite build -d tizen --arch x86_64 --api 11.0
./rite run -d tizen -s <device-serial>
```

The signed TPK is written to `tizen/build/org.riteui.opencinema-<arch>.tpk`. See [`../README.md`](../README.md#build-and-run-on-tizen) and [`../README.ko.md`](../README.ko.md#tizen-빌드-및-실행) for prerequisites.
