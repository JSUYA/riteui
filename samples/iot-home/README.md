# Homi · Smart home dashboard

**English** · [한국어](README.ko.md)

Control eight devices across the living room, bedroom, utility room, and entryway. The touch panel and Korean-language assistant share device state. Sensor readings and usage history are simulated. Quitting resets device registrations and changes.

[Delegated MCP demo for lights and temporary notes](../ai-native/README.md)

![Home screen with device controls over a room photo and today's energy use](preview.png)

## Run Homi

[Install the prerequisites](../../README.md#quick-start), then run these commands from the repository root.

```sh
cd samples/iot-home
./rite dev
```

On Tizen, the app fills the emulator display. At 1920×1080 (16∶9), the controls sit above the system navigation buttons.

The default desktop window is 1920×1280 points and keeps a 3∶2 aspect ratio when resized. Save a Rust file to reload. Press `q` or `Ctrl+C` in the terminal to quit. Run the remaining commands from `samples/iot-home`.

To run a release build in full screen, use the following command.

```sh
cargo run --locked --release -- --fullscreen
```

If you move the executable, copy [assets/](assets/) alongside it. See [image and animation credits](ASSETS.md).

## Build and run on Tizen

Tizen packaging files live in [`tizen/`](tizen/):

- [`tizen/tizen-manifest.xml`](tizen/tizen-manifest.xml) — package ID (`org.riteui.iothome`), executable (`iot-home`), label, and launcher icon
- [`tizen/project_def.prop`](tizen/project_def.prop) — default target configuration (`ARCH`, `API_VERSION`, `PROFILE`)
- [`tizen/shared/res/ic_launcher.png`](tizen/shared/res/ic_launcher.png) — homescreen launcher icon
- [`tizen/.gitignore`](tizen/.gitignore) — ignores staging and generated `.tpk` artifacts under `tizen/build/`

Prerequisites on Linux x86-64:

- Tizen 11+ SDK with a matching Tizen Core Wayland rootstrap (set `TIZEN_SDK` if not installed under `~/tizen-studio` or `~/.tizen-extension-platform/server/sdktools/data`) and an active certificate signing profile
- Rust cross-compilation target for your device (`rustup target add aarch64-unknown-linux-gnu` for 64-bit ARM, `armv7-unknown-linux-gnueabi` for 32-bit ARM, or `x86_64-unknown-linux-gnu` for the emulator)
- RiteUI engine source checkout next to this repository (or set `RITEUI_ENGINE_DIR`)

Run from `samples/iot-home`:

```sh
# Build and sign a TPK (output: tizen/build/org.riteui.iothome-arm64.tpk)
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
sdb install tizen/build/org.riteui.iothome-arm64.tpk
sdb shell app_launcher -s org.riteui.iothome
```

Tizen builds use Tizen Core Wayland (`libtizen-core-wl`) and EGL/OpenGL ES 3 on Tizen 11+ and register `XF86Back` / `Escape` so the system taskbar Back button pops `NavigationStack` pages or exits cleanly from the home screen.

## Try it

| Action | Expected result |
| --- | --- |
| Switch off the mood light in the living room photo. | Its card below turns off and total power drops from 783 W to 773 W. |
| Swipe across an empty part of the photo or choose Enlarge → Photo only. | The room changes. Choose Show devices to control devices in that room. |
| Reconnect the entryway camera and turn on monitoring. | The home screen shows eight connected devices. |
| Open Add device in the bedroom and choose a speaker. | The bedroom is already selected. Enter a name or ask for a suggestion, register the speaker, and adjust the volume. |
| In the AI assistant, select “에어컨 23도로 맞춰 줘” (set the AC to 23 degrees). | The activity log and the device details show the same setting. |
| In Energy, switch between today and the last seven days, then tap a bar. | The chart shows usage for that interval. Cumulative usage in kWh comes from stored history. |

Choose a sample voice command without using a microphone, or type your own request. Read aloud is off by default. It uses `say` with the Yuna voice on macOS or `espeak-ng -v ko` on Linux. Checks with `--headless` are silent.

## How it works

- The [demo service](src/demo.rs) connects the [device model](src/model.rs) to the [service interface](src/api.rs). The [assistant](src/assistant.rs) uses the question and current state to produce a reply and any required commands.
- The [room photo](src/ui/room.rs) and [device list](src/ui/devices.rs) share device IDs. [Button styles](src/ui/kit.rs) show hover and press feedback.
- The [motion code](src/ui/motion.rs) switches between SVG and [Lottie](ASSETS.md#lottie-animations). The rings indicate that cleaning or washing is running. The device API does not report a percentage.

## Test with an agent

```sh
cargo build --locked --features agent
app="${CARGO_TARGET_DIR:-target}/debug/iot-home"
./rite check --app "$app" --steps steps.json --compact --json
./rite check --app "$app" --render --steps pointer.json --compact --json
python3 test_tools.py "$app" -v
cargo test --locked --features agent
```

- The [state scenario](steps.json) checks 23 expectations in 54 steps. It uses the activity log and device settings so that wording changes in the assistant's reply don't affect the results.
- The [pointer scenario](pointer.json) captures the pressed state in `target/homi-pressed.png`, checks the change in power, and drags a magnified photo. [Rendering tests](test_tools.py) cover reversing a switch mid-transition, Lottie playback, and image comparisons.
- See the [AI development log](AI-DEVELOPMENT.md), [Rust tests](src/tests.rs), and Ubuntu AT-SPI2 checks for reproduction steps and coverage.

### Transition performance on Retina displays

![Homi logo at 1× enlarged to twice its size on the left and rendered at 2× on the right](preview-retina.png)

On a 2× display the default window renders at 3840×2560 pixels. Run the following test on a real 2× display to check pointer coordinates for the mood light and enlarged photo. `RITEUI_TEST_SCALE` sets the expected scale without changing the display.

```sh
cargo build --locked --features agent
RITEUI_TEST_SCALE=2 python3 test_tools.py "${CARGO_TARGET_DIR:-target}/debug/iot-home" -v Motion.test_power_and_zoomed_drag
```

To profile [Devices → Energy → AI assistant → Home](profile.json), see the [Retina benchmark and results](../../docs/renderer-performance.md).
