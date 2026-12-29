# RiteUI Gallery

**English** · [한국어](README.ko.md)

Browse all [33 public RiteUI widgets](../../app/llms.txt). The catalog renders 24 widgets directly in the cards. Open a card to interact with the widget, inspect its events, and read the Rust function that runs it. Navigation, dialogs, toasts, and the five media and platform widgets run only on their detail pages.

The **API examples** section shows six ways to use RiteUI APIs, including `List::grid`, placement, input events, and motion. Category browsing and the source view take inspiration from [Flutter Gallery](https://github.com/flutter-team-archive/gallery). All artwork and Lottie files ship with the sample.

![RiteUI Gallery with a category sidebar and live widget previews.](preview.png)

## Run the gallery

[Install the prerequisites](../../README.md#quick-start), then run these commands from the repository root.

```sh
cd samples/ui_gallery
./rite dev
```

The gallery fills the Tizen display. **All** has focus at launch. Tap a text field in a demo to open the on-screen keyboard. The [verification log](AGENT_LOG.md#tizen-11) preserves earlier Tizen 11 emulator captures.

Saving a Rust file triggers a rebuild. Press `q` or `Ctrl+C` in the terminal to quit. The default desktop window is 1360×900 points, or 2720×1800 pixels on a 2× Retina display. Categories appear on the left in [wide windows](preview.png) and move to the top in [windows narrower than 1000 points](preview-compact.png). Use `./rite dev -- --fullscreen` for full screen.

Run the remaining commands from `samples/ui_gallery`.

## Build and run on Tizen

Tizen packaging files live in [`tizen/`](tizen/):

- [`tizen/tizen-manifest.xml`](tizen/tizen-manifest.xml) — package ID (`org.riteui.gallery`), executable (`ui_gallery`), label, and launcher icon
- [`tizen/project_def.prop`](tizen/project_def.prop) — default target configuration (`ARCH`, `API_VERSION`, `PROFILE`)
- [`tizen/shared/res/ic_launcher.png`](tizen/shared/res/ic_launcher.png) — homescreen launcher icon
- [`tizen/.gitignore`](tizen/.gitignore) — ignores staging and generated `.tpk` artifacts under `tizen/build/`

Prerequisites on Linux x86-64:

- Tizen 11+ SDK with a matching Tizen Core Wayland rootstrap (set `TIZEN_SDK` if not installed under `~/tizen-studio` or `~/.tizen-extension-platform/server/sdktools/data`) and an active certificate signing profile
- Rust cross-compilation target for your device (`rustup target add aarch64-unknown-linux-gnu` for 64-bit ARM, `armv7-unknown-linux-gnueabi` for 32-bit ARM, or `x86_64-unknown-linux-gnu` for the emulator)
- RiteUI engine source checkout next to this repository (or set `RITEUI_ENGINE_DIR`)

Run from `samples/ui_gallery`:

```sh
# Build and sign a TPK (output: tizen/build/org.riteui.gallery-arm64.tpk)
./rite build -d tizen

# Build, install, and launch on a connected Tizen device or emulator
./rite run -d tizen

# Target specific architectures, API versions, profiles, or devices
./rite build -d tizen --arch arm64 --api 11.0 --sign platform
./rite build -d tizen --arch arm --api 11.0 --profile common
./rite build -d tizen --arch x86_64 --api 11.0
./rite run -d tizen -s <device-serial>
```

To install and launch an already-built TPK manually:

```sh
sdb install tizen/build/org.riteui.gallery-arm64.tpk
sdb shell app_launcher -s org.riteui.gallery
```

Tizen builds use Tizen Core Wayland (`libtizen-core-wl`) and EGL/OpenGL ES 3 on Tizen 11+ and register `XF86Back` / `Escape` so the system taskbar Back button closes open dialogs, returns from a demo page to the catalog, or exits cleanly from the catalog screen.

## Try it

1. Select a category to browse its examples. Bookmark a card to keep it in Favorites until you quit.
2. In **TextField**, tap **지우기** (Clear) and type `한글 입력`. The counter shows `5 / 24`, including the space. The `on_change` event shows the text you entered.
3. Swipe sideways in **PageView**. The Events tab shows the 32 most recent entries, newest first. Consecutive scroll, hover, or layout events of the same type share one entry that shows the latest value. If a drag ends without momentum, `on_scroll_end` reports the distance.
4. Open Source to see the Rust function behind the running example. Shared styles and helpers live in [src](src/). The trash icon clears the log while preserving state. Reset restarts the example.
5. The top-right arrows step through all examples in registration order. Back to list restores your category and scroll position.

| TextField · Korean input | PageView · Second picture |
| --- | --- |
| [![Korean text, the 5 / 24 count, and the on_change event](preview-text-field.png)](preview-text-field.png) | [![Page number and scroll events after swiping to the second picture](preview-events.png)](preview-events.png) |

| Category | Examples | What to try |
| --- | --- | --- |
| [Input and selection](src/demos/controls.rs) | Button, IconButton, Checkbox, Switch, Radio, RadioGroup, ProgressIndicator | Long presses, disabled controls, multiple selections, continuous, stepped, and indeterminate progress |
| [Text](src/demos/text.rs) | Text, TextField, TextEditor, Markdown | Follow links, move the caret, select text, try a rejected `#` or a character limit, edit the source |
| [Layout](src/demos/layout.rs) | Row, Column, Flex, Grid, ZStack, Place | Alignment, spacing, wrapping, cell spans, stacking order, and positioning |
| [Lists and navigation](src/demos/lists.rs) | List, GridList, Section, ScrollView, PageView, NavigationStack | Jump to item 500 of 1,000, swipe sideways, enter and leave screens |
| [Alerts and dialogs](src/demos/feedback.rs) | Dialog, AlertDialog, Toast | Choose, cancel, click outside, go back, or wait for automatic dismissal |
| [Images and graphics](src/demos/visual.rs) | Image, AnimatedImage, Lottie, Canvas, Chart | Zoom, failed loads, frame stepping, redraws, six chart types, and legend selection |
| [Media and platform integration](src/demos/platform.rs) | MediaSurface, VideoPlayer, WebView, AppWidget, GlSurface | Send frames, control playback, test web input and callbacks, retry a failed widget, request a GL render |
| [Motion and events](src/demos/events.rs) | PointerEvents, DragDrop, Motion | Hover, press, scroll, focus, type, drag and drop a tile, reverse a transition midway |

## Platform examples

- `MediaSurface` receives RGBA frames from the app. `VideoPlayer` uses a local playback object to test readiness and play, pause, and stop commands. The Lottie preview follows the actual playback state. For video decoding and HLS playback, see [Open Cinema](../open-cinema/README.md).
- On macOS, a [Swift helper](src/demos/webkit.swift) renders [local HTML](assets/button.html) in WebKit. Install Xcode or Command Line Tools for `/usr/bin/swift`. Click the page's single button to see the count sent by JavaScript and a new image. The helper exits when you close the page.
- On all platforms, buttons below the web view test individual events against a [local host](src/demos/hosts.rs). It contacts no external sites and denies location requests. Outside macOS, only these event tests are available.
- `AppWidget` uses a local provider. Tap the widget to connect, then tap again to change the image. After simulating an error or interruption, tap the widget or Retry to reconnect. This example doesn't use installed Tizen widgets.
- `GlSurface` shows render requests and host callback counts. It uses no custom shaders.

## Test with an agent

```sh
cargo build --locked --features agent
app="${CARGO_TARGET_DIR:-target}/debug/ui_gallery"
./rite check --app "$app" --steps steps.json --compact --json
./rite check --app "$app" --render --steps pointer.json --compact --json
python3 test_tools.py "$app" -v
cargo test --locked --features agent -- --test-threads=1
```

- The [state scenario](steps.json) checks 12 expectations across 36 steps, including categories, favorites, reset, input, and web messages. The [pointer scenario](pointer.json) presses and releases a button, swipes the page, and checks for `2 / 3`.
- [Rust tests](src/tests.rs) check the gallery against the [public API](../../app/llms.txt) for missing components and callbacks. [Rendering tests](test_tools.py) read the event log through the accessibility tree and check links, the save button, and animations.

## Reproduce a motion bug with an AI agent

A switch can end in the right state even if its thumb jumps during the transition. Use a virtual clock to sample five positions after release.

```sh
./rite timeline --id toggle --frames 0,40,90,180,350 --steps - --json <<'JSON'
{"steps":[{"click":"open-Switch"},{"wait":260},{"press":"toggle"},{"release":"toggle"}]}
JSON
```

In `results[0].samples`, `nodes[0].children[1].bounds[0]` is the thumb's x-coordinate. It should move steadily to the left in this scenario. To capture just the switch in a visible window, run the following command.

```sh
./rite screenshot --window --size 1920x1280 --id toggle --output target/toggle.png --steps - --json <<'JSON'
{"steps":[{"click":"open-Switch"},{"wait":350}]}
JSON
```

`frameInfo.logicalSize` gives the window size in points. `pixelSize` gives the rendered dimensions in pixels. A 1920×1280-point window on a 2× display renders at 3840×2560. The [verification log](AGENT_LOG.md) covers submission intervals, page drags, and visual changes in the web view and widget.

### Pointer and frame tests for all 39 examples

```sh
cargo build --release --locked --features agent
app="${CARGO_TARGET_DIR:-target}/release/ui_gallery"
python3 verify_gallery.py "$app" target/gallery-offscreen
python3 verify_gallery.py "$app" target/gallery-window --window --size 1920x1280
```

The [test runner](verify_gallery.py) clicks each category and card. The first Python command uses a hidden SDL window. The second uses a visible window. Leave that window at its original size and avoid other input during the test. A missing example or a failed input, state, event, or layout check produces a nonzero exit code.

Each example produces two PNGs and a JSON file. `start` covers opening the card and `action` covers the interaction. For examples such as Canvas and AppWidget, the test checks that the content changes outside the control buttons. See [frame profiling](../../docs/rite-cli.md#profile-frames) for `work` and `submissionInterval`.
