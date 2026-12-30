# Compare the default set with Ink

**English** · [한국어](README.ko.md)

| Default | Ink |
| --- | --- |
| ![Reading goal with blue controls](default.png) | ![The same goal with a dark green button and a mint badge](ink.png) |

The default set keeps the [existing Rust widgets](../../README.md#components).
The [Ink library](../../widgetset/ink/src/lib.rs) styles buttons, switches and progress indicators and adds
`InkBadge`. Both modes load [the same A2UI screen](src/reading.json). Ink updates
[one badge](src/badge.json). The app reads the set name and agent component count from its catalog.

## Build and inspect

Check out `feat/widget-sets` in both repositories side by side. Run these commands from
the SDK root using the [Linux shared engine prerequisites](../../docs/shared-engine.md).
The r5 binary pinned by `./rite setup` includes this API. The shared build below still needs the engine checkout.

```sh
./rite build -d linux samples/widget-sets --engine ../riteui-engine
app=target/linux/packages/shared/widget-sets/bin/widget-sets
./rite catalog --app "$app" --json
RITEUI_WIDGET_SET=ink ./rite catalog --app "$app" --json
RITEUI_WIDGET_SET=ink ./rite catalog --app "$app" --schema > ink.json
python3 samples/widget-sets/test_tools.py "$app"
```

Run `"$app"` or `RITEUI_WIDGET_SET=ink "$app"` to open a window. The sample reads
`RITEUI_WIDGET_SET` at startup and uses `default` when unset. The test runs the
[same steps](steps.json) on both sets, compares captures of the three controls
and ensures the default catalog rejects the extra badge.

The Tizen 11 x86_64 emulator build requires an SDK with Core Wayland.

```sh
./rite build -d tizen samples/widget-sets --arch x86_64 --engine ../riteui-engine --no-sign
```

## Build just one set

The comparison app includes both sets. Rebuild at the same path with just Ink using

```sh
./rite build -d linux samples/widget-sets --engine ../riteui-engine --no-default-features --features ink
./rite catalog --app "$app" --json
python3 samples/widget-sets/test_tools.py "$app" --single ink
```

| Cargo feature | Active catalog | Contents |
| --- | --- | --- |
| `standard` | 20 standard entries | No Ink dependency |
| `ink` | 7 entries | Three layout/text entries, three controls and the badge |
| `ink-controls` | 6 entries | Omits the badge implementation and JSON |

Pass the same value to the build's `--features` and the test's `--single`.
The same build flags work on Tizen. An environment variable cannot enable a set omitted at build time.
See [widget set packages and app integration](../../widgetset/README.md).

Add `--check-engine` to the Linux tests when building the shared engine from source.
The test uses `nm` to check that the Markdown parser, chart and WebView symbols are present
in the full build and absent in both Ink-only builds. A prebuilt full export can retain these
modules even when the catalog is restricted, so omit this flag for that comparison.
