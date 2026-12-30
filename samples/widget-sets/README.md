# Widget set gallery

**English** · [한국어](README.ko.md)

Choose one widget set when building the app. On the Tizen 11 emulator the gallery opens
fullscreen at 1920 × 1080. All widgets fit above the navigation bar. Only the previews
of scrollable widgets scroll.

| Cargo feature | Visible widgets | Agent Catalog | Tizen capture |
| --- | ---: | ---: | --- |
| `standard` (default) | 34 | 20 | [Default](default.png) |
| `ink` | 35 | 21 | [Ink](ink.png) |
| `ink-controls` | 6 | 6 | Layout, text and three controls |

Default and Ink put the same 34 widgets in the same positions on a 7 × 5 grid.
Ink adds `InkBadge` in the last cell. The sample enables the Ink library's `standard`
feature to cover the [full set](../../widgetset/). The `ink-controls` build keeps only
Column, Row, Text, Button, Switch and ProgressIndicator.
The Agent Catalog lists only widgets with A2UI contracts. Ink replaces the sample
[text](src/reading.json) with [a badge](src/badge.json) through the same catalog as the app.

Tap a dialog or toast preview to open the actual overlay. The platform tiles use
[local sample hosts](../ui_gallery/src/demos/hosts.rs), an image sequence for video,
a generated media frame and an on-demand GL surface. No external service is required.

## Build and inspect

Run from the SDK root with the [shared engine prerequisites](../../docs/shared-engine.md)
and the matching engine checkout. For Tizen, use an SDK with Core Wayland. Each build
replaces the previous output.

```sh
./rite build -d tizen samples/widget-sets --arch x86_64 --engine ../riteui-engine --no-sign
./rite build -d tizen samples/widget-sets --arch x86_64 --engine ../riteui-engine --no-sign --no-default-features --features ink
```

On Linux, run `"$app"` to open the gallery. Check each build before replacing it.

```sh
./rite build -d linux samples/widget-sets --engine ../riteui-engine
app=target/linux/packages/shared/widget-sets/bin/widget-sets
./rite catalog --app "$app" --json
python3 samples/widget-sets/test_tools.py "$app" --check-engine

./rite build -d linux samples/widget-sets --engine ../riteui-engine --no-default-features --features ink
./rite catalog --app "$app" --schema
python3 samples/widget-sets/test_tools.py "$app" --single ink --check-engine
```

For `ink-controls`, change both `--features` and `--single`. The test checks the tiles
against `./rite widgets list`, their bounds in a single rendered frame, the catalog,
[shared interactions](steps.json) and [choices and overlays](gallery-steps.json). Use `--check-engine` with Linux shared builds
from source to check optional symbols with `nm`. Omit it for prebuilt full exports.
