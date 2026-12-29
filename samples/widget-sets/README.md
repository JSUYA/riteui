# Compare the default set with Ink

**English** · [한국어](README.ko.md)

| Default | Ink |
| --- | --- |
| ![Reading goal with blue controls](default.png) | ![The same goal with a dark green button and a mint badge](ink.png) |

The default set keeps the [existing Rust widgets](../../README.md#components).
The [Ink library](src/lib.rs) styles buttons, switches and progress indicators and adds
`InkBadge`. Both modes load [the same A2UI screen](src/reading.json). Ink updates
[one badge](src/badge.json). The app reads the set name and agent component count from its catalog.

## Build and inspect

Check out `feat/widget-sets` in both repositories side by side. Run these commands from
the SDK root using the [Linux shared engine prerequisites](../../docs/shared-engine.md).
The r3 binary pinned by `./rite setup` predates this API.

```sh
./rite build -d linux samples/widget-sets --engine ../riteui-engine
app=target/linux/packages/shared/riteui-ink/bin/riteui-ink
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

## Use the package

From a sibling SDK sample, add `riteui-ink = { path = "../widget-sets" }` under Cargo dependencies.
Use `App::new(Home).widget_set(riteui_ink::ink())` for a Rust screen.
For agent screens, use the set from the catalog as in the [demo](src/main.rs).

```rust
let ui = AgentUi::with_catalog(riteui_ink::ink().catalog(), |_| ());
let app = App::new(ui.surface("main")).widget_set(ui.catalog().widget_set());
```

MCP `guide` lists the A2UI contracts available in this build and app. Rust-only widgets
such as media hosts stay private. `styled` preserves the contract. `added` and `replaced`
identify new and replacement entries. Pass `{"schema":true}` to include the schema.
Delegated sessions need render permission.
