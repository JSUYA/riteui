# Open Cinema

**English** · [한국어](README.ko.md)

Browse nine movies and series, search the catalog, save favorites, and play short clips from four titles. The Live tab simulates a broadcast from a local clip.

[Delegated MCP demo for PiP playback and browsing](../ai-native/README.md)

![The Open Cinema home screen with a Sintel banner, Movies and Series tabs, and two rows of titles](preview.png)

## Run on desktop

[Install the prerequisites](../../README.md#quick-start) and put FFmpeg on your `PATH` for playback. Use `brew install ffmpeg` on macOS or `sudo apt install ffmpeg xdg-utils` on Ubuntu. From the repository root, run the following commands.

```sh
cd samples/open-cinema
./rite dev
```

On Tizen, the app fills the emulator display. At 1920×1080 (16∶9), the controls sit above the system navigation buttons.

The default desktop window is 1440×900 points. Save a Rust file to reload. Press `q` or `Ctrl+C` in the terminal to quit. Run the remaining commands from `samples/open-cinema`.

To run a release build in full screen, use the following command.

```sh
cargo run --locked --release -- --fullscreen
```

## Tizen emulator

[Tizen MM Player](src/player/tizen.rs) decodes MP4 and MPEG-TS. Its callback converts packed I420 or NV12 to RGBA. The UI thread submits the latest frame to `MediaSurface`. The emulator needs no FFmpeg. Both HLS entries below use `bunny.ts` directly on Tizen. Live starts at the current wall-clock offset and loops every 28 seconds.

On x86-64 Linux, set `TIZEN_SDK` to the Tizen 10 SDK directory, `TIZEN_SIGN_PROFILE` to an existing profile and `TIZEN_PACKAGE` to the path of riteui-engine's `runtime/tests/tizen_package.py` with `cfg(tizen)` support. Run these commands from any sample directory to build and install a signed TPK.

```sh
mkdir -p target
out=$(mktemp -d target/tizen-XXXXXX)
mkdir "$out/res"
cp tizen-manifest.xml "$out/"
cp -R assets "$out/res/"
if test -f ASSETS.md; then cp ASSETS.md "$out/res/"; fi
python3 "$TIZEN_PACKAGE" "$TIZEN_SDK" "$out" --sign "$TIZEN_SIGN_PROFILE" \
  --cargo-manifest Cargo.toml --tizen-manifest "$out/tizen-manifest.xml" --target-dir target/tizen
sdb install "$out"/*.tpk
```

Launch Open Cinema with `sdb shell app_launcher -s org.riteui.opencinema`.

## Try it

1. Use the arrows or dots on the home screen to change the featured title. Choose Play to start watching or Details to read the synopsis and terms of use.
2. Select a poster under Movies or Series. Series details let you switch episodes. Use the magnifying glass to search by Korean title, English title, or genre.
3. Select **+** to add a title to My List and the checkmark to remove it. Guest lists last until you quit.
4. Choose Live → Watch live to join the local test broadcast at the current segment. Live playback has no pause or seek controls.

| Playback | Titles | Behavior |
| --- | --- | --- |
| Local MP4 | Sintel, Tears of Steel, Caminandes 3 | Silent 28-second excerpts |
| HLS on demand | Big Buck Bunny | Silent 28-second excerpt with one-second seek intervals |
| Live HLS | Bunny Live | Loops the same clip and refreshes a five-second playlist every second |
| Official screening page | Spring, Sprite Fright, Caminandes 2, Wing It!, Coffee Run, and the four titles above | Opens the studio's website in the default browser on request. Requires internet access. |

During on-demand playback, click or drag the seek bar. Press Space to pause or resume, Left or Right to skip ten seconds, and Esc or the top-left arrow to go back.

See the [catalog](src/catalog.rs) and [media credits and licenses](ASSETS.md) for authors and usage terms. The app loads the bundled clips and images from the [sample's `assets/` directory](src/catalog.rs). Local playback works offline.

## How it works

The desktop [decoder](src/media.rs) limits FFmpeg to the `file` protocol. The [player](src/player.rs) queues up to two frames and sends RGBA data to `MediaSurface` at a target of 24 fps. Seeking or leaving the player shuts down the current decoder.

## Picture-in-Picture (PiP)

Open Cinema can open up to two independent PiP playback windows through `App::presentations` and the `present` tool (`role: "pip"`), with `DisplayArbiter` (`LocalDisplay`) adjusting placement and size to fit the app's work area.

- Each PiP window receives its own `window` ID, so one video can stay paused or seek independently while another plays, and PiP playback continues even after closing the main player.
- Requesting a third PiP window returns `presentation_limit`, and closing without a `window` ID while two are open returns `window_required`.
- PiP requires the separate Rust SDK with presentation and delegation APIs; see the [delegated MCP demo guide](../ai-native/README.md) for build steps and `--pip-only` verification.

## Test with an agent

```sh
cargo build --locked --features agent
app="${CARGO_TARGET_DIR:-target}/debug/open-cinema"
./rite check --app "$app" --steps steps.json --compact --json
./rite check --app "$app" --render --steps pointer.json --compact --json
python3 test_tools.py "$app" -v
cargo test --locked --features agent -- --test-threads=1
```

- The [state scenario](steps.json) checks 15 expectations in 36 steps. The [pointer scenario](pointer.json) replays presses, releases, and drags.
- [Rendering tests](test_tools.py) use FFmpeg to verify pixel changes, pause, seeking, and recovery from decoder errors. The live test runs for about 32 seconds to cover more than one loop. It never opens external screening pages.
- The [agent log](AGENT_LOG.md) describes issues found by comparing inputs with rendered frames. The [scroll](scroll.json) and [navigation](profile.json) scenarios drive the [performance tests](../../docs/renderer-performance.md).

### Retina rendering and seeking

![Open Cinema logo and tabs at 1× enlarged twofold on the left and rendered at 2× on the right](preview-retina.png)

The default window renders at 2880×1800 pixels on a 2× display. Text and SVGs render at the output resolution. Poster and video detail depends on the source resolution. This test checks window dimensions and seek-bar drags on a real 2× display. `RITEUI_TEST_SCALE` sets the scale the test expects.

```sh
cargo build --locked --features agent
RITEUI_TEST_SCALE=2 python3 test_tools.py "${CARGO_TARGET_DIR:-target}/debug/open-cinema" -v \
  OpenCinema.test_agent_and_pointer_scenarios OpenCinema.test_hls_seek_while_paused_then_replay_in_resized_window
```

To reproduce the [Retina measurements](AGENT_LOG.md#retina-follow-up), use the [1920×1280-point window commands](../../docs/renderer-performance.md#reproduce-the-measurements-in-a-visible-window).
