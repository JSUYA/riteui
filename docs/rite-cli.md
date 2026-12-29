# The RiteUI CLI and agent skill

**English** · [한국어](rite-cli.ko.md)

Developers and agents can run the same checks against the same screen.

| Task | Tool | What it does |
| --- | --- | --- |
| Build an app | [`riteui` skill](../.agents/skills/riteui/SKILL.md) | Find APIs, assign `id` values to controls, and verify changes. |
| Develop and test in CI | [`./rite`](../rite) | Create projects, look up APIs, replay scenarios, and return JSON results. |
| Interact with a running screen | `./rite mcp` | Keep A2UI state across requests in a session. The CLI uses the same MCP tools. |

## Select a widget set

In a source checkout, search [local sets](../widgetset/) offline. Discovery reads
`widgetset/*/Cargo.toml` without building or installing anything.

```sh
./rite widgets list --json
./rite widgets search InkBadge
./rite new reader --widget-set ink
./rite build -d linux reader --features agent --engine ../riteui-engine
./rite catalog --app target/linux/packages/shared/reader/bin/reader --json
```

For an existing app, `./rite widgets add ink --app my-app --components button,badge --agent`
adds the local dependency. Pass feature keys from `list` or omit `--components` for the
crate defaults. The `base` group is always included. The command leaves source code
untouched. [Apply the set](../widgetset/#use-in-an-existing-app) in your app.
An existing dependency enabling `riteui/full` retains the complete shared engine.

## Query an app's agent catalog

`./rite api guide` and `./rite api schema` describe the installed SDK. For a trusted app built
with widget set support, use the app's own catalog. The command starts a fresh headless process
and calls MCP `guide` on its `AgentUi`.

```sh
./rite catalog --app "$app" --json
./rite catalog --app "$app" --schema > active-catalog.json
```

`results[0]` reports the selected `widgetSet`, the accepted A2UI `components` and a `changes`
map keyed by component name. Values are `styled`, `added` or `replaced`. With both flags,
`results[0].schema` contains the full schema. The CLI reports an error if the app does not
support discovery. Delegated MCP callers need render permission.

## Start a new app

On macOS or Linux, install Python 3.11 or later and [set up Rust and SDL](../README.md#quick-start). On macOS the CLI finds SDL2 in the default Homebrew locations after `brew install sdl2`. For a custom installation, add the directory containing `libSDL2.dylib` to `LIBRARY_PATH`. Run these commands from the RiteUI checkout.

```sh
./rite new ../rite-start
cd ../rite-start
./rite check --steps steps.json --compact --json
./rite dev
```

The new directory contains a [counter](../app/examples/counter.rs) and the `steps.json` file below. The scenario checks that the count starts at 0 and becomes 1 after one click on Add.

`check` runs without a window. On the first run, Cargo downloads dependencies and builds the app. Progress goes to stderr. With `--json`, stdout contains a single JSON result. A successful run reports `ok` as `true` and includes `completed: 3` and `expectations: 2` in the `act` result.

`./rite dev` opens a window and reloads changes on save. Press `q` once in the terminal to stop the app and hot reload together. There's no need to press Enter. `Ctrl+C` also works. With `./rite dev --features agent -- --headless` or piped stdin, the app receives `q` directly. Use `cargo run` for a regular launch.

```json
{"steps":[{"expect":{"id":"count","name":"0"}},{"click":"add"},{"expect":{"id":"count","name":"1"}}]}
```

If your agent can read the [linked skill](../.agents/skills/riteui/SKILL.md), try asking it to add a reset button, record the count before and after resetting in `steps.json`, and run the check. Other agents can use the same CLI commands and JSON.

### Change the app icon

`./rite new` copies the [round mascot](../brand/icons/round-512.png) to `assets/icon.png`. Replace it with a PNG no larger than 1024 px on either side. We recommend a 512×512 square. See [other colors and sizes](../brand/icons/).

In `src/main.rs`, the `icon` property on `App` embeds the PNG in the executable. If you move the file, update the path relative to `main.rs`.

```rust
let app = ui!(App {
    root: Counter,
    title: "Counter",
    size: (320, 200),
    icon: include_bytes!("../assets/icon.png"),
});
```

`cargo run` rebuilds after a file change. Changing the icon in `./rite dev` restarts the app and resets its state. Remove the `icon` line to use the system default, or add it to an existing app.

SDL sets the running app's icon in the macOS Dock and on X11 windows. Configure icons separately for macOS app bundles, desktop launchers, and Tizen packages.

## Connect an existing app

For a Rust app in `../my-app`, run `./rite link ../my-app` from the RiteUI checkout. It creates relative symlinks for `rite`, `.agents/skills/riteui`, and `.claude/skills/riteui`. It checks for conflicts before writing and leaves your source, Cargo settings, and global configuration intact. Supply your own `steps.json` for an existing app.

New apps also reference the SDK's `app/` by relative path. Keep the same directory layout across developer machines and CI.

- Run `./rite api` in the app directory to list the [Rust API](../app/llms.txt). Use `./rite api Rules TextField State "Every component"` for specific sections.
- `./rite package src` lists inferred runtime features, explains each choice, and prints a Cargo dependency relative to the current directory. Select the GPU backend explicitly with `--with metal` on macOS or `--with gles` on GLES 3 hosts.
- `--build` builds an SDK example. Run `./rite package app/examples/counter.rs --build counter --profile dev` from the SDK root to see the executable path and size.

By default, `./rite check` runs `cargo run --message-format=json --features agent -- --headless` in the app directory. Add `agent = ["riteui/agent"]` to Cargo's `[features]` and follow the [counter's main function](../app/examples/counter.rs). When built with `agent` and passed `--headless`, call `app.headless().serve(None)`.

Pass an existing agent-enabled executable with `--app`, for example `./rite check --app "${CARGO_TARGET_DIR:-target}/debug/rite-start" --steps steps.json`. Only run trusted apps. Reserve stdout for MCP and send logs to stderr.

## Test A2UI without writing Rust

```sh
./rite check --messages - --size 360x640 --json <<'JSONL'
{"createSurface":{"surfaceId":"main","components":[{"id":"root","component":"Text","text":{"@path":"/title"}}]}}
{"updateDataModel":{"surfaceId":"main","path":"/title","value":"Cart"}}
JSONL
```

The default [host](../app/examples/surface.rs) tests one 480×640 surface named `main`. For file input, combine `--messages screen.jsonl --steps steps.json`. Only one input can use `-` for stdin. Run `./rite api guide` for the message format and `./rite api schema` for the standard component array schema. For custom components, point `--app` to an app that calls `serve(Some(ui))`.

Configure an interactive MCP client with the absolute path to this checkout's `rite` executable and the arguments `["mcp"]`. Running `./rite mcp` in a terminal waits for a client request.

1. Request `tools/list`, then invoke `capabilities` through `tools/call` to check the mode.
2. Use `guide` and `render` to create a screen. Inspect and exercise it with `tree`, `observe`, `act`, and `check`.
3. Save the arguments to `act` as `steps.json` to replay the same interaction in CI.

Read selected fields from `structuredContent` or use the first item in `content` for text-only clients. For PNGs, connect with `["mcp","--render"]` and request images as needed.

## Query individual nodes

Run these examples and the capture commands from the generated counter directory.

- `./rite tree --limit 12 --json` returns up to 12 nodes. Pass `next` to `--offset` for the next page.
- `./rite tree --id add --depth 1` returns the Add button and its immediate children.
- `./rite inspect --id count --steps steps.json --json` returns just the count after the actions. In MCP, pass `id` and `depth: 0` to `tree`.

`node` is valid for the current window only. Use the app's `id` across runs.

The core's `Window::accessibility_tree()` and `observe_accessibility` work without an external reader. They skip hidden, exiting, and accessibility-excluded subtrees and restrict queries to the active modal. AT-SPI2 retains the background structure, restricts actions, and adds text fragments. Virtual lists expose instantiated rows only. Passwords are always masked.

`./rite check --compact --json` skips the final screen query and text for successful steps. For errors, start with `code`, `failedStep`, and `completed`. A failed expectation reports `target`, `field`, `expected`, `actual`, and `source` when available. Password checks omit both values. Duplicate IDs return up to eight paths and source locations in `candidates`.

## Capture rendered output

Run `./rite capabilities` to list the current mode and tools. The default logical checks skip rendering. `--render` draws into a hidden SDL window and `--window` opens a visible one. Generated apps expose rendering over MCP with `--agent`. Existing Rust apps should call `app.agent(None).run()` in that branch. Start the A2UI server with `./rite mcp --render`.

```sh
./rite screenshot --size 1920x1280 --output home.png --json
./rite screenshot --id add --output button.png
./rite screenshot --region 0 0 160 90 --window --output corner.png
```

MCP's `screenshot` returns a PNG, `frameInfo`, and the actual crop in `pixelRect`. Regions and tree positions use logical window coordinates. Multiply by `scale` for output pixels. A capture of an element includes anything covering it.

Send one request at a time, up to 16,777,216 pixels. Password fields are blacked out and listed in `masked`. Check `partial` and `excluded` for external surfaces. Review captures before sharing them because ordinary text and information in photos remain visible.

## Test pointer input

`click` invokes an accessibility action. To check mouse and touch hit testing, pressed states, and cancellation, use `act` with rendering enabled.

From here through the animation timeline examples, work in [Homi](../samples/iot-home/) under `samples/iot-home`. Run the [full scenario](../samples/iot-home/pointer.json) with `./rite check --steps pointer.json --render --compact --json`, or test just the mood light via stdin. The expected label `현재 773 W` means “Currently 773 W”.

```sh
./rite check --steps - --render --compact --json <<'JSON'
{"steps":[{"hover":"spot-power-1"},{"press":"spot-power-1"},{"wait":90},
          {"screenshot":"target/pressed.png"},{"release":"spot-power-1"},
          {"expect":{"id":"watts","name":"현재 773 W"}}]}
JSON
```

Each step accepts an ID or coordinates such as `{"x":120,"y":300}`. Give `move` and `release` different coordinates to test releasing outside a button.

- `{"press":{"id":"add","touch":true}}` sends a touch press.
- `{"leave":true}` moves the mouse out. `{"cancel":true}` cancels the current input.
- `{"drag":{"id":"room-photos","dx":-630,"duration":180}}` drags left for 180 ms.

`inputs` records the hit node, handling target, pressed state, and hover state. If another control covers the target, the run stops with `target_mismatch`. Supply `frame` with coordinates to reject stale input.

The test replays SDL events through the runtime's pointer handler. Device drivers and OS delivery require separate tests. Each call accepts up to eight captures. MCP returns images and the CLI writes PNGs to the paths specified in the input.

## Profile frames

Homi's [profile.json](../samples/iot-home/profile.json) visits Devices, Energy, Assistant, and Home, observing each transition for 420 ms. Repetitions share the same window, so choose a scenario that returns to its initial state. Run captures separately.

```sh
./rite profile --release --steps profile.json --size 1920x1280 --warmup 1 --repeat 3 --json
```

The default is a hidden window. Add `--window` to measure a visible window and its actual display scale. If you use `--app`, build the executable with the profile you want first. See [measurements at different scales](renderer-performance.md).

MCP's `profile` accepts `steps`, `hz`, `warmup`, `repeat`, and `idleMs`. Warmups do not count toward the statistics. `hz` sets the frame budget, about 16.67 ms at the default 60 Hz. Times are in milliseconds and over-budget fractions range from 0 to 1. Work and submission statistics exclude idle observation and Lottie-only frames.

Replay the pointer scenario with `./rite profile --steps pointer.json --json`. The profiler skips captures and lists their step numbers in `skippedCaptures`. Input step numbers stay the same so you can match `captures` from `check` against `inputs` from `profile`.

- `work` measures wall time from the end of the SDL wait to frame submission. It excludes compilation and MCP transport. It does not measure when the GPU finishes presenting the frame.
- `inputToSubmit` measures from the start of an action to the first submission. Use `expect` to verify the outcome. `inputs` keeps step numbers and submission delays for the first 32 inputs.
- `submissionInterval` measures consecutive submissions after one action, excluding waits for the next input. It cannot establish the display's actual frame rate.
- `idleFrames` counts submissions after the scenario, over 250 ms by default. Add a `wait` to measure the end of the last transition. `lottieOnlyFrames` counts frames triggered by Lottie alone, which may overlap the idle window.
- `frameInfo` gives the actual output size, scale, and SDL renderer. `gpuComposited` tells you whether the GPU compositor presented that frame directly. A size change or more than 10,000 frames marks the measurement as incomplete.

### Find the source of a slow frame

Run the same build and steps again with `--components`, or send `components: true` to MCP's `profile`. Choose a scenario that's safe to repeat. Detailed timing starts after warmup and stops before idle observation.

Pass up to eight IDs, such as `--id progress-5 --id progress-6`, or use `ids` in MCP. Filtering enables detailed timing and narrows the rows returned. The profiler includes decorations hidden from screen readers and lists missing IDs in `unobserved`. Phase totals still cover the entire screen.

- `components.worstFrame` lists the five nodes with the most self time in the interval ending at `worst.frame`. `components.top` lists the top ten across the run. `node` identifies the view. `target` gives its automation ID or the nearest ancestor's. When `sourceNode` differs, `source` comes from an ancestor.
- `phases` gives call counts and `selfMs` for rebuild, measure, arrange, draw, image, and Lottie work. Nested work counts once. `subtreeMs` includes descendants based on the first observed parent relationships. Don't add it across rows.
- `measuredMs` sums instrumented UI thread work. Image processing includes synchronous resource updates and software drawing. Background decoding, shared cache maintenance, GPU work, and submission are not attributed to individual views. `bookkeepingMs` measures the cost of recording statistics. Compare `work` across runs to account for timer costs and run-to-run variation. Collection stops with an error above 16,384 nodes.

## Inspect a transition

Capture images and positions at three points after switching off Homi's mood light.

```sh
./rite timeline --steps - --frames 0,50,160 --id power-1 --output target/frames --json <<'JSON'
{"steps":[{"click":"power-1"}]}
JSON
```

Omit `--output` to retrieve nodes without images. MCP's `timeline` accepts `steps`, `frames`, `ids`, and `images`. Each sample includes `bounds`, scale, opacity, and selection from the same frame, plus `velocity` in units per second since the previous sample. Specify up to eight IDs. The first 16 visible direct children are included so you can inspect parts such as a switch thumb without a separate ID.

In a hidden window, app timers, navigation, layout motion, scrolling, and Lottie share a virtual clock. File and network completion times remain external. A visible window or `--realtime` records both `requestedMs` and `observedMs` at submission. Use the separate real-time `profile` for performance measurements.

The [Homi tests](../samples/iot-home/test_tools.py) check switch reversal at 50 ms, room photo movement, energy list direction, fixed arrows, and Lottie frame numbers.

## Compare screenshots

Return to the counter app directory. Save the baseline before editing and compare with the same inputs afterward.

```sh
./rite snapshot --steps steps.json --output baseline --json
./rite diff --steps steps.json --baseline baseline --output comparison --json
```

The first command creates `baseline.png` and `baseline.json`. Metadata includes the environment, app version or executable hash, action types, and wait times. Typed strings are omitted. Review the result before replacing an existing baseline with `snapshot --update`.

The comparison directory contains a copy of the baseline, `current.png`, `diff.png` with changed pixels in red, and `report.json`. A difference fails with `visual_mismatch`. The `comparison` field gives the changed pixel count, fraction, and bounding box `[x,y,width,height]` relative to the crop.

Use the same `--id` or `--region` on both sides. The comparison rejects differences in logical or pixel size, scale, crop, platform, default font, masking, or renderer. `--tolerance 2` allows differences up to 2 per RGB channel. The default is 0.

Hidden runs freeze the app's animation clock and advance it by each `wait`. Homi's randomized dialogue is fixed too. Visible images have up to five seconds to load. Keep external data and system font files consistent across runs. `--window` uses real time.

In MCP, call `snapshot` once and then `diff` in the same session. Across sessions, pass the Base64 `png` and structured baseline result `meta` in `baseline`. The server never opens client file paths.

## Troubleshooting

Each `check` starts a new process and inspects the initial screen. It stops before acting if it finds a problem. For a scenario, it validates all steps, runs them in order, and checks the final screen. The default success output includes roles, names, and IDs. Use `--compact` to skip the last query.

- `--json` writes `ok` and ordered `results` to stdout, with `error` for execution failures. Exit status is zero on success and nonzero on failure.
- `build_failed` means no actions ran. Read the first Cargo error in `error`. When available, `rustCode`, `source` and `fix` identify the compiler diagnostic, location and suggested edit.
- `runtime_failed` means the app exited with an error. For a standard Rust panic, check the location and first message line. RiteUI guards can include a `fix`. Full logs stay on stderr.
- Layout findings in `issues` include `code`, `element`, `problem` and `fix`. When available, `source` locates the view and `bounds` gives `[x, y, width, height]` in logical pixels. For `parent_clip`, inspect the clipping parent. For `empty_control`, check the control's explicit size.
- For A2UI, read `surfaceId`, `path` and `hint` in each rejected message's `issues` or in `messages[].error` for bound data. A hint is a suggested edit. Check your model before applying a sample value.
- On an `act` failure, `failedStep` is one-based and `completed` counts finished steps. The result retains earlier `inputs` and `captures`. The CLI writes only PNGs captured up to the failure. Check for external effects before retrying.
