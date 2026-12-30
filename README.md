<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/logo/reverse.svg">
    <img src="brand/logo/main.svg" alt="RiteUI" width="528">
  </picture>
</h1>

<p align="center">
  <a href="https://github.com/riteui/riteui/actions/workflows/sdk.yml?query=branch%3Amain+event%3Apush">
    <img src="https://github.com/riteui/riteui/actions/workflows/sdk.yml/badge.svg?branch=main&amp;event=push" alt="Build and test status on main">
  </a>
</p>

**English** · [한국어](README.ko.md) · [Contributing and upgrades](.github/CONTRIBUTING.md)

RiteUI is a **declarative Rust UI framework for desktop and embedded apps**. Describe screens with `ui!` and use `./rite` to test interactions and inspect rendered output.

[Engine setup](#engine-setup) · [Quick start](#quick-start) · [Agentic UI](#agentic-ui) · [Samples](#samples) · [Architecture](#architecture) · [AI agents](#building-riteui-apps-with-ai-agents) · [Components](#components)

## Engine setup

After cloning the SDK, run `./rite setup` to install the prebuilt engine in `engine/`.
It selects the release pinned in [`engine.lock.json`](engine.lock.json), downloads your platform's archive
from [riteui/riteui Releases](https://github.com/riteui/riteui/releases) and verifies SHA-256 checksums.
The public release can be downloaded without a GitHub account. The repository contains the SDK, CLI and examples. The UI runtime, renderer and macros ship as binaries.

Install Git and Python 3.11+. Rust apps also need rustup. To run just the MCP host, follow the MCP-only instructions below.

| Supported host | Build tools and libraries |
| --- | --- |
| Apple Silicon Mac | Xcode Command Line Tools and `brew install sdl2` |
| x86_64 and ARM64 Linux with glibc (tested on Ubuntu 24.04) | `sudo apt install build-essential libsdl2-dev libfontconfig-dev fonts-noto-cjk` on Ubuntu |

If you already have the SDK, start with `rustup` in the SDK root.

```sh
git clone https://github.com/riteui/riteui.git
cd riteui
rustup toolchain install 1.99.0 --profile minimal
./rite version --json
./rite setup
./rite doctor --json
```

Before setup, `installed` can be `null`. Check that `setup` prints `Verified` followed by the `pinned` tag
and `target` from `version`. Apple Silicon, Linux ARM64 and Linux x86_64 all install [r5](https://github.com/riteui/riteui/releases/tag/engine-v0.1.0-r5). Use `./rite api` to see the API for your host.
The top-level `"ok": true` in the doctor report means all checks passed.

<details>
<summary>MCP only, offline installation, updates and troubleshooting</summary>

Run these commands in the SDK root. If you skip setup, `./rite new`, a Cargo build or an MCP launch can install the engine on first use.

| Task or symptom | What to do |
| --- | --- |
| Use MCP without Rust | In a fresh clone, run `./rite setup --only ai` and `./rite doctor --json`. This installs MCP and notices in `.engine-ai/`. Run `./rite setup` later to build Rust apps. |
| Download fails or returns 404 | Find the tag and target printed by `./rite version` in [Releases](https://github.com/riteui/riteui/releases). For an access-restricted preview, the installer can retry a 404 through an authenticated GitHub CLI. |
| `no verified build` | Compare `target` with the keys under `packages` in `engine.lock.json`. Use a listed host. |
| Rust or target mismatch | Run `./rite doctor --json` in the app directory. Check the app's `rust-toolchain.toml`, `RUSTUP_TOOLCHAIN`, `RUSTC` and `CARGO_BUILD_TARGET`. Build natively on the destination host. |
| A check fails | Read `detail` and `fix` in `./rite doctor --json`. It checks installed files, MCP and build tools locally. |
| Damaged installation | Run `./rite setup --repair` (add `--only ai` for MCP only). After verification, the previous directory is saved as `.engine-backup-*`. |
| Update the SDK and engine | On a clean SDK `main`, `./rite upgrade` fast-forwards from `origin/main` and installs the pinned engine. `./rite setup` verifies the current version. |

**Offline installation** — Copy `riteui-engine-<target>.tar.gz` from the pinned release to the offline machine.
Keep it compressed. For example, on Apple Silicon run the following with the file in `~/Downloads`.

```sh
RITEUI_ENGINE_ARCHIVE="$HOME/Downloads/riteui-engine-aarch64-apple-darwin.tar.gz" CARGO_NET_OFFLINE=true ./rite setup
```

For MCP only, use `riteui-mcp-<target>.tar.gz` with `--only ai`. `CARGO_NET_OFFLINE=true` blocks engine downloads.
An explicit archive takes precedence over the shared cache
at `$XDG_CACHE_HOME/riteui/archives` (default `~/.cache/riteui/archives`). `./rite cache clean` removes cached downloads and keeps installed engines.

[Migration for existing C API clients](docs/packages/README.md#existing-c-api-clients)

</details>

## Quick start

From the SDK root, create and test a counter app.

```sh
./rite new ../rite-start
cd ../rite-start
./rite check --steps steps.json --compact --json
./rite dev
```

Save a file to reload. Press `q` or `Ctrl+C` to quit.

### Compiler compatibility

The precompiled Rust API requires the exact compiler and host listed in `engine/rust/rustc.txt`. `./rite new` copies the SDK's [toolchain file](rust-toolchain.toml) into the app. When upgrading an existing app, compare the two files before updating its pin. The standalone MCP host needs no Rust installation.

### Build apps with a shared engine

Install Rust stable and GNU `binutils`, then run these commands from the SDK root. Point `--engine` at the engine source or a previously built `shared SDK` directory for the same target.

```sh
./rite build -d linux samples/iot-home --engine ../riteui-engine
./target/linux/packages/shared/iot-home/bin/iot-home
```

### Run on a Tizen device

Use an x86_64 Linux host with the Tizen SDK, a signing profile and one device connected through `sdb`.
`--tizen` downloads the engines from the public release. A build downloads its engine if it is missing.

```sh
./rite setup --tizen arm64 arm
rustup toolchain install stable
rustup toolchain install 1.99.0 --target aarch64-unknown-linux-gnu,armv7-unknown-linux-gnueabi
./rite run -d tizen samples/iot-home --arch arm64   # Raspberry Pi
./rite run -d tizen samples/iot-home --arch arm     # TV
```

On the emulator, use `--arch x86_64`.

The default `--link shared` bundles the engine with each app. To share one copy, install the matching SDK's `lib/` on the platform once and build each app with `--link platform`. Use `--link static` for static builds. [Prerequisites and deployment](docs/shared-engine.md)

On Linux, run `./rite dev --link shared` in the app directory to bundle a shared engine with hot reload. If the engine checkout is outside the SDK's parent directory, pass its path or a development export to `--engine`.

## Licensing and distribution

The SDK source is licensed under [Apache-2.0](LICENSE). After setup, see `engine/licenses/RiteUI.txt` and the dependency notices in `engine/licenses/` (MCP only uses `.engine-ai/licenses/`). Check the terms for the version you ship and retain required notices. Sample assets have [Homi](samples/iot-home/ASSETS.md) and [Open Cinema](samples/open-cinema/ASSETS.md) attribution guides.

## Test the SDK

In a Git checkout, install FFmpeg (`brew install ffmpeg` or `sudo apt install ffmpeg`) in addition to the build dependencies above. Run `./rite test` from the SDK root to run both CI stages locally.

- `./rite test --stage boundary` checks tracked files, history, dependencies and packaging rules with Git and Python only.
- `./rite test --stage runtime` verifies the engine, tests the Rust API, CLI and hot reload, runs all three samples with input and pixel checks, then tests the unpacked bundles. It needs Cargo dependencies on the first run.

To check just the [agent contracts](docs/agent-contracts.md), run `cargo test --locked -p riteui --features agent --test agent`.

## Samples

Run `./rite dev` in a sample directory. Samples and apps created with
`./rite new` strip executable symbols on `cargo build --release`. To keep
symbols for a build, run `CARGO_PROFILE_RELEASE_STRIP=none cargo build --release`.

<table>
  <tr>
    <th width="33%" align="left"><a href="samples/ui_gallery/">UI Gallery</a></th>
    <th width="33%" align="left"><a href="samples/iot-home/">Homi · Smart home</a></th>
    <th width="33%" align="left"><a href="samples/open-cinema/">Open Cinema</a></th>
  </tr>
  <tr>
    <td><a href="samples/ui_gallery/"><img src="samples/ui_gallery/preview.png" alt="UI Gallery with a category sidebar and six cards per row" width="100%"></a></td>
    <td><a href="samples/iot-home/"><img src="samples/iot-home/preview.png" alt="Devices and energy use by room in Homi" width="100%"></a></td>
    <td><a href="samples/open-cinema/"><img src="samples/open-cinema/preview.png" alt="Featured titles and catalog in Open Cinema" width="100%"></a></td>
  </tr>
  <tr>
    <td>Explore 33 RiteUI widgets and six API examples with Rust code and event logs.</td>
    <td>Control eight simulated devices and track power use.</td>
    <td>Browse titles and play clips with FFmpeg on desktop or MM Player on Tizen.</td>
  </tr>
</table>

### Widget sets

The [components below](#components) form the default Rust widget set.
[Default and Ink](widgetset/) are independent Cargo projects.
The [gallery](samples/widget-sets/) displays every widget from the set selected at build time. Run
`./rite catalog --app "$app" --json` to see the active A2UI contracts and changes.

## Architecture

![Rust apps and the MCP host use the app framework. Its test harness and the rendering runtime share the Core view tree.](docs/images/architecture.svg)

The **RiteUI SDK** exposes the [Rust API](app/llms.txt) to apps. The [CLI and AI agents](docs/rite-cli.md) send A2UI messages to the MCP host over stdio.
Both paths use the app framework in the precompiled **RiteUI Engine**.

- The **app framework** binds component state and callbacks to views. Call `App::headless()` to create its built-in test `Harness` and inspect state and layout without opening a window.
- **Core** manages the view tree, controls and layout. It tracks the focused view and each view's accessible role and name so headless tests can inspect them.
- **Runtime** handles window and input events, renders the views and connects to OS accessibility services. Use `./rite check --render` to test pointer input offscreen.

Choose the [SDK bundle](docs/packages/README.md) for your task. Use `rust` to build apps or `ai` to inspect A2UI without Cargo.
Use `riteui::adapters` for media and web hosts and `riteui::testing` for test inputs.

## Writing and testing a view

In the [counter example](app/examples/counter.rs), clicking **Add** increments `count` and updates `Text`. Tests find each element by its `id`.

```rust
fn view(&self, cx: &Context) -> impl View {
    let count = cx.state(|| 0);
    ui!(Column {
        padding: 24,
        spacing: 12,
        children: [
            Text { text: count, font_size: 32, id: "count" },
            Button {
                text: "Add",
                id: "add",
                on_click: move || count.update(|n| *n += 1)
            },
        ],
    })
}
```

## Agentic UI

RiteUI lets agents **build screens, perform actions the app allows and verify the results**. In Homi, an agent can turn off the lamp in the assistant window, then check that `power-1` on the dashboard went from `checked: true` to `false`.

| Technology | How it works in RiteUI |
| --- | --- |
| **[MCP](https://modelcontextprotocol.io/specification/2025-06-18/server/tools) (Model Context Protocol)** | The agent connects to the app over standard input and output. It discovers tools and their argument schemas with `tools/list` and invokes them with `tools/call`. |
| **Capability-based Delegation** | The host assigns a `CapabilitySet` and expiry to each connection. [`PolicyGate`](samples/ai-native/host.rs) checks the target and action to allow, deny or require user confirmation. |
| **[A2UI](https://a2ui.org/) (Agent-to-User Interface)** | The agent describes components and data in [JSON messages](app/agent-guide.md). The `render` tool in `./rite mcp` validates them and updates the screen without recompiling Rust. |
| **Component Contracts** | Marking a component with `#[contract(Overlay)]` makes the A2UI host reject requests to create it unless the connection has `ui.overlay` permission. |
| **Accessibility Tree** | The agent reads element IDs and states with `tree`, acts with `act` and checks preconditions and outcomes with `expect`. CI can replay the [same scenario](docs/agent-contracts.md#a-reproducible-workflow). |
| **Lease** | The `lease` tool displays a suggestion for the duration set by `ttlMs`. Releasing it or letting it expire reveals the user's latest edit. |
| **Revocation** | When the user revokes access in Homi, `Revocation::revoke()` ends the grant. The assistant window closes and further actions return `delegation_revoked`. |
| **[Hit Testing](docs/rite-cli.md#test-pointer-input)** | Replay mouse or touch events to check which element receives them. If another element covers the target, the step stops with `target_mismatch`. |
| **[Visual Regression Testing](docs/rite-cli.md#compare-screenshots)** | In rendering mode, `snapshot` saves a baseline. Replay the same inputs with `diff` to find changed pixels. |
| **[Frame Profiling](docs/rite-cli.md#profile-frames)** | `timeline` tracks element positions during transitions. `./rite profile --components` measures work per frame and per component. |
| **[Agent Skills](.agents/skills/riteui/SKILL.md)** | A coding agent reads the project's `SKILL.md` for instructions on looking up RiteUI APIs, editing code and verifying behavior. |

The app host handles authentication and user consent. The agent client chooses the model and task. Reserve the developer `--agent` interface for trusted local tools.

The [pinned engine](engine.lock.json) supports delegation, revocation, component permission checks, `lease` and `present` on all three hosts. Run `./rite setup` and enable delegation in your app with `App::delegated_agent`. Check `capabilities` and `tools/list` for the actions available to each connection.

[Compare agent modes](docs/agent-contracts.md#choosing-a-mode) · [Lamp control requests and results](docs/agent-contracts.md#verify-the-outcome-in-homi) · [Run and verify Homi and Open Cinema](samples/ai-native/README.md)

## Building RiteUI apps with AI agents

`./rite new` links the [RiteUI skill](.agents/skills/riteui/SKILL.md) into `.agents` and `.claude`. Any agent with shell access can also drive the app through the CLI and read the JSON results.

> Make Add increment the counter by two. First change the expected value in `steps.json` to 2. Run the same check before and after editing the callback.

| Task | Command |
| --- | --- |
| Look up just the APIs you need | `./rite api Rules Button "Every component"` |
| Replay inputs and check the result | `./rite check --steps steps.json --compact --json` |
| Read the accessibility tree | `./rite tree --limit 12 --json` |
| Inspect one element after an interaction | `./rite inspect --id count --steps steps.json --json` |
| Capture just the button | `./rite screenshot --id add --output target/add.png` |
| Profile individual components | `./rite profile --steps steps.json --components --json` |

In the [quick start](#quick-start) counter, changing only the final expectation to `"2"` returns `expectation_failed` with `failedStep: 3`, `expected: "2"` and `actual: "1"`. Change `*n += 1` to `*n += 2` in the callback and rerun the check. The `act` result now reports `completed: 3` and `expectations: 2`.

### How error messages guide the next edit

**Rust components.** If an agent puts a number directly in a `ui!` child list, [RiteUI adds a compiler note](app/llms.txt) showing how to display it.

```text
error[E0277]: `{integer}` cannot be a child here
   --> src/main.rs:14:24
    |
 14 |             children: [42],
    |                        ^^ not a component
    |
    = help: the trait `riteui::Component` is not implemented for `{integer}`
    = note: wrap plain values: `Text { text: value }` in `ui!`; `Option` and `Vec` of views are also accepted
```

Wrap the value in `Text` as suggested, then rerun `./rite check`.

```diff
- children: [42],
+ children: [Text { text: 42 }],
```

**A2UI over MCP.** The [validator](app/agent-guide.md) and [`./rite api guide`](app/agent-guide.md) use the same property definitions. One `render` response can guide several edits.

```text
/createSurface/components/0/align: "middle" is not allowed here; use one of: fill, start, center, end
/createSurface/components/1/value: the user changes this, so it needs a path; use {"@path": "/value"} and put "Ada" into the data model
```

Each issue has a `path`, `message`, and separate `hint`. Set `align` to `"center"`, bind the input to `"/value"`, and initialize `dataModel` with `{"value": "Ada"}`. The [CLI](docs/rite-cli.md#troubleshooting) returns the same hints. [Custom components](docs/agent-contracts.md#custom-validation) can supply their own.

**Build and runtime failures.** `./rite check --json` reports the source location and a suggested edit when available. Layout findings also identify the affected element and its measured bounds.

<details>
<summary>More examples from the compiler, runtime, and layout checker</summary>

| What went wrong | Message from RiteUI |
| --- | --- |
| Integer state bound to a switch | `Bind a boolean state, e.g. value: cx.state(\|\| false).` |
| Updating state while building a view | `` `State<i32>` changed inside `view`; change it in an event handler or `cx.task`, e.g. `on_click: move \|\| state.set(next)` `` |
| A counter label constrained to 3 px | `` src/main.rs:15: #count shows 3 of 19 pixels of its text; give it more width, `max_lines: 2` or `overflow: TextOverflow::Ellipsis` `` |

</details>

### Connecting an MCP client

Use `act` to interact with the app, then `tree` to inspect the same session. Set the absolute path to the executable in your MCP client's stdio configuration.

| Target | Inspect state | Send pointer input and capture images |
| --- | --- | --- |
| Counter app (build with `cargo build --features agent`) | `target/debug/rite-start --headless` | `target/debug/rite-start --agent` |
| Built-in [A2UI](app/agent-guide.md) server | `./rite mcp` | `./rite mcp --render` |

[CLI and MCP](docs/rite-cli.md) · [Pointer input](docs/rite-cli.md#test-pointer-input) · [Animation timing](docs/rite-cli.md#inspect-a-transition) · [Visual diffs](docs/rite-cli.md#compare-screenshots) · [Agent testing](docs/agent-contracts.md)

## Components

[UI Gallery](samples/ui_gallery/) shows 33 public RiteUI widgets and groups six API examples separately. Select a name for the Rust example or an API for its [property definitions](app/llms.txt).

[Input and selection](#input-and-selection) · [Text](#text) · [Layout](#layout) · [Lists and navigation](#lists-and-navigation) · [Alerts and dialogs](#alerts-and-dialogs) · [Images and graphics](#images-and-graphics) · [Media and platform integration](#media-and-platform-integration) · [Input events and motion](#input-events-and-motion) · [Shared properties](app/llms.txt#L520-L575)

### Input and selection

| Name | Preview | API |
| --- | :---: | --- |
| [Button](samples/ui_gallery/src/demos/controls.rs#L4-L32) | <img src="docs/images/components/button.png" width="240" alt="Press me button with an option to disable it"> | [`Button { text: "Press me", on_click }`](app/llms.txt#L126-L131) |
| [Icon button](samples/ui_gallery/src/demos/controls.rs#L59-L89) | <img src="docs/images/components/icon-button.png" width="240" alt="Save button with a bookmark icon"> | [`IconButton { url, on_click }`](app/llms.txt#L217-L222) |
| [Switch](samples/ui_gallery/src/demos/controls.rs#L34-L57) | <img src="docs/images/components/switch.png" width="240" alt="Notifications turned on"> | [`Switch { value: on }`](app/llms.txt#L370-L377) |
| [Checkbox](samples/ui_gallery/src/demos/controls.rs#L91-L113) | <img src="docs/images/components/checkbox.png" width="240" alt="Two checkboxes with only News selected"> | [`Checkbox { text: "News", value: news }`](app/llms.txt#L162-L169) |
| [Radio button](samples/ui_gallery/src/demos/controls.rs#L115-L138) | <img src="docs/images/components/radio.png" width="240" alt="Morning selected instead of Afternoon"> | [`Radio { value: selected, on_select }`](app/llms.txt#L334-L339) |
| [Radio group](samples/ui_gallery/src/demos/controls.rs#L140-L157) | <img src="docs/images/components/radio-group.png" width="240" alt="Medium selected from three text sizes"> | [`RadioGroup { value: size, options }`](app/llms.txt#L486-L494) |
| [Progress bar](samples/ui_gallery/src/demos/controls.rs#L159-L212) | <img src="docs/images/components/progress-indicator.png" width="240" alt="Progress bar at 50%"> | [`ProgressIndicator { value: 0.5 }`](app/llms.txt#L322-L332) |

### Text

| Name | Preview | API |
| --- | :---: | --- |
| [Text and links](samples/ui_gallery/src/demos/text.rs#L4-L38) | <img src="docs/images/components/text.png" width="240" alt="Heading and a sentence with bold text and a link"> | [`Text { styled: message }`](app/llms.txt#L379-L400) |
| [Text field](samples/ui_gallery/src/demos/text.rs#L60-L117) | <img src="docs/images/components/text-field.png" width="240" alt="Korean text in a single-line field with a count of 5 / 24"> | [`TextField { value: name }`](app/llms.txt#L427-L451) |
| [Text editor](samples/ui_gallery/src/demos/text.rs#L119-L174) | <img src="docs/images/components/text-editor.png" width="240" alt="A two-line note with both lines selected"> | [`TextEditor { value: note }`](app/llms.txt#L402-L425) |
| [Markdown viewer](samples/ui_gallery/src/demos/text.rs#L176-L216) | <img src="docs/images/components/markdown.png" width="240" alt="Rendered heading, list, and inline code"> | [`Markdown { text: source }`](app/llms.txt#L283-L288) |

### Layout

| Name | Preview | API |
| --- | :---: | --- |
| [Row](samples/ui_gallery/src/demos/layout.rs#L29-L45) | <img src="docs/images/components/row.png" width="240" alt="Three tiles of different heights in a row"> | [`Row { spacing: 6, children }`](app/llms.txt#L341-L346) |
| [Column](samples/ui_gallery/src/demos/layout.rs#L47-L63) | <img src="docs/images/components/column.png" width="240" alt="Three tiles of different widths in a column"> | [`Column { spacing: 6, children }`](app/llms.txt#L171-L176) |
| [Wrapping layout](samples/ui_gallery/src/demos/layout.rs#L116-L135) | <img src="docs/images/components/flex.png" width="240" alt="Tiles wrapping after every fourth item"> | [`Flex { wrap: FlexWrap::Wrap, children }`](app/llms.txt#L192-L198) |
| [Grid](samples/ui_gallery/src/demos/layout.rs#L65-L114) | <img src="docs/images/components/grid.png" width="240" alt="Grid with the first cell spanning two columns"> | [`Grid { columns, rows, children }`](app/llms.txt#L208-L215) |
| [Stack](samples/ui_gallery/src/demos/layout.rs#L137-L159) | <img src="docs/images/components/z-stack.png" width="240" alt="Three overlapping tiles with tile 3 on top"> | [`ZStack { children }`](app/llms.txt#L567) |
| [Positioning](samples/ui_gallery/src/demos/layout.rs#L161-L199) | <img src="docs/images/components/place.png" width="240" alt="R badge near the upper left of a white panel"> | [`Place { child: Text { text: "R" }, at: rect }`](app/llms.txt#L15-L18) |

### Lists and navigation

| Name | Preview | API |
| --- | :---: | --- |
| [Virtualized list](samples/ui_gallery/src/demos/lists.rs#L15-L47) | <img src="docs/images/components/list.png" width="240" alt="List scrolled to item 500 of 1,000"> | [`List { items, key, row }`](app/llms.txt#L242-L266) |
| [Grid list](samples/ui_gallery/src/demos/lists.rs#L49-L88) | <img src="docs/images/components/grid-list.png" width="240" alt="Numbered tiles in three columns"> | [`List { items, columns: 3, spacing: 8, key, row }`](app/llms.txt#L242-L266) |
| [Sectioned list](samples/ui_gallery/src/demos/lists.rs#L90-L117) | <img src="docs/images/components/section.png" width="240" alt="Items grouped by Today and Yesterday"> | [`Section { key: "Today", items }`](app/llms.txt#L506-L509) |
| [Scroll view](samples/ui_gallery/src/demos/lists.rs#L119-L149) | <img src="docs/images/components/scroll-view.png" width="240" alt="Vertical scrollbar and the first four items"> | [`ScrollView { child: content }`](app/llms.txt#L348-L368) |
| [Page viewer](samples/ui_gallery/src/demos/lists.rs#L151-L197) | <img src="docs/images/components/page-view.png" width="240" alt="PageView showing the second landscape and the 2 / 3 counter"> | [`PageView { page, children }`](app/llms.txt#L299-L320) |
| [Navigation stack](samples/ui_gallery/src/demos/lists.rs#L199-L253) | <img src="docs/images/components/navigation-stack.png" width="240" alt="Second screen with back and forward controls"> | [`NavigationStack { path, page }`](app/llms.txt#L496-L504) |

### Alerts and dialogs

| Name | Preview | API |
| --- | :---: | --- |
| [Dialog](samples/ui_gallery/src/demos/feedback.rs#L4-L50) | <img src="docs/images/components/dialog.png" width="240" alt="Choice between purple and green"> | [`Dialog { header, child: choices }`](app/llms.txt#L178-L190) |
| [Alert dialog](samples/ui_gallery/src/demos/feedback.rs#L52-L88) | <img src="docs/images/components/alert-dialog.png" width="240" alt="Prompt to save changes"> | [`AlertDialog { title, message }`](app/llms.txt#L79-L92) |
| [Toast](samples/ui_gallery/src/demos/feedback.rs#L90-L98) | <img src="docs/images/components/toast.png" width="240" alt="Confirmation that changes were saved"> | [`Toast::show("Saved")`](app/llms.txt#L511-L518) |

### Images and graphics

| Name | Preview | API |
| --- | :---: | --- |
| [Image viewer](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/image.png" width="240" alt="Lake and mountains at sunset"> | [`Image { url }`](app/llms.txt#L224-L240) |
| [Frame animation](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/animated-image.png" width="240" alt="Sequence of landscape images"> | [`AnimatedImage { frames }`](app/llms.txt#L94-L114) |
| [Lottie animation](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/lottie.png" width="240" alt="Orbiting dot with playback controls"> | [`Lottie { url, autoplay: true }`](app/llms.txt#L268-L281) |
| [Vector drawing](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/canvas.png" width="240" alt="Hills and sun drawn with curves and a circle"> | [`Canvas { view_box: (300., 156.), shapes }`](app/llms.txt#L133-L143) |
| [Chart](samples/ui_gallery/src/demos/visual.rs) | <img src="docs/images/components/chart.png" width="240" alt="Line chart comparing two data series"> | [`Chart { line: series }`](app/llms.txt#L145-L160) |

### Media and platform integration

[Gallery captures](samples/ui_gallery/README.md#platform-examples) exclude external video and OpenGL surfaces.

| Name | Preview | API |
| --- | :---: | --- |
| [Media surface](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/media-surface.png" width="240" alt="Yellow ball in a frame supplied by the app"> | [`MediaSurface { source }`](app/llms.txt#L290-L297) |
| [Video player](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/video-player.png" width="240" alt="Local player with a Lottie preview"> | [`VideoPlayer { source, playback }`](app/llms.txt#L453-L462) |
| [Web view](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/web-view.png" width="240" alt="Button in local HTML rendered by WebKit"> | [`WebView { html }`](app/llms.txt#L464-L484) |
| [App widget](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/app-widget.png" width="240" alt="Local widget after switching landscapes"> | [`AppWidget { app_id, widget_id, content, size, period }`](app/llms.txt#L116-L124) |
| [OpenGL surface](samples/ui_gallery/src/demos/platform.rs) | <img src="docs/images/components/gl-surface.png" width="240" alt="Counts of GL render requests and callbacks"> | [`GlSurface { callbacks }`](app/llms.txt#L200-L206) |

### Input events and motion

| Name | Preview | API |
| --- | :---: | --- |
| [Pointer and keyboard](samples/ui_gallery/src/demos/events.rs#L3-L78) | <img src="docs/images/components/pointer-events.png" width="240" alt="RiteUI button with an input event counter"> | [`on_hover_event, on_touch_event, on_key, on_wheel`](app/llms.txt#L551-L555) |
| [Drag and drop](samples/ui_gallery/src/demos/events.rs#L80-L121) | <img src="docs/images/components/drag-drop.png" width="240" alt="Draggable RiteUI tile and its drop target"> | [`draggable, on_drop`](app/llms.txt#L560-L561) |
| [State animation](samples/ui_gallery/src/demos/events.rs#L123-L151) | <img src="docs/images/components/motion.png" width="240" alt="Shape partway through a change in size and color"> | [`animate: Motion { seconds: 0.48 }`](app/llms.txt#L741-L748) |
