# Local widget sets

**English** · [한국어](README.ko.md)

| Project | Defaults | Selection |
| --- | --- | --- |
| [default](default/Cargo.toml) | Existing Rust components and full renderer support | Start with layout and text and enable individual groups |
| [ink](ink/Cargo.toml) | Seven widgets including InkBadge | Add `standard` for all 35 or select groups individually |

These independent Cargo projects both use the app's `riteui/app` bindings. Each has
`publish = false`. The pinned r5 release and shared engines built from the same
source support both sets. The [sample](../samples/widget-sets/) shows all widgets in the selected set on one screen.

Start with [`./rite widgets list` and `./rite new reader --widget-set ink`](../docs/rite-cli.md#select-a-widget-set).

## Use in an existing app

For an app in `samples/my-app`, use the following paths relative to the app's Cargo.toml.

```toml
[dependencies]
riteui = { path = "../../app", default-features = false, features = ["agent"] }
riteui-ink = { path = "../../widgetset/ink", default-features = false, features = ["button", "badge", "agent"] }
```

Use `App::new(Home).widget_set(riteui_ink::widget_set())` for Rust screens. Omit `agent` from
both dependencies for a Rust-only app. Agent screens use the same set for the catalog and the app.

```rust
use riteui::{agent::AgentUi, prelude::*};

let set = riteui_ink::widget_set();
let ui = AgentUi::with_catalog(set.try_catalog()?, |_| ());
let app = ui.app(ui.surface("main"));
```

Enable `agent` in the widget library. `try_catalog()` reports missing registration.
`ui.app(root)` applies the catalog's widget set once. For manual installation, reuse the same
set value. The agent rejects separate registrations with the same name.

This selection exposes Column, Row, Text, Button and InkBadge. The Ink crate keeps its
seven-widget default for small apps. Adding `standard` to those defaults enables all
34 shared widgets and the badge. With defaults disabled, select `standard` and `badge`
explicitly for the same result. The full gallery uses just `riteui-ink` and the SDK.

Ink installs styles for buttons, switches, progress bars, choices, dialogs and toasts.
The full Agent Catalog reports the seven styled contracts and the added InkBadge.
The gallery also uses Ink's palette on input fields. Use `riteui-default` and
`riteui_default::widget_set()` the same way for the default set. Rust-only widgets stay private.

## Package size

- For `--link shared` apps using these sets with the SDK's default features disabled, the CLI
  reads the app's runtime dependencies for the selected target. Dev dependencies, build
  dependencies and sets used only by other workspace members are excluded. Source builds
  retain window support and accessibility. A runtime dependency enabling `riteui/full`
  selects the full engine.
- With `default-features = false` on either set, choose `chart`, `markdown` and `webview`
  individually. Omitting them removes chart gestures, the Markdown parser and WebView
  registration and hosting respectively. The existing `media` group includes `webview`.
  The `markdown` group enables `lottie` for task lists. Without Markdown, Text in the A2UI
  basic catalog displays formatting markers literally.
- An explicit export retains its compiled features. Platform builds target a common full runtime.
  The app links set-specific styles and new widgets. Shared control behavior and fallback styles
  remain in the engine. Catalog filtering controls what the agent sees.
- Embed private data with `include_bytes!` or `include_str!` inside a feature gate, as in
  the [badge message](../samples/widget-sets/src/main.rs). The packager copies the app's entire
  `assets/` folder. It skips the registry and widget set directories.

## Add a set

Create a `riteui-<name>` library in `widgetset/<name>/`. Follow Ink's manifest for
`[package.metadata.riteui]` with `widgetset` and `components` grouped by Cargo feature.
Use `base` for items always available. Export `widget_set() -> WidgetSet`, install styles
and register contracts under the `agent` feature. Keep the engine independent of the new crate.
