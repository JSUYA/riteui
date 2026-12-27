# Open Cinema agent development log

**English** · [한국어](AGENT_LOG.ko.md)

On December 27, 2026, Codex used the shared RiteUI skill and CLI to implement and test the demo. Rerun the [Rust tests](src/tests.rs), [decoder tests](src/media.rs), and [CLI integration tests](test_tools.py) to reproduce the main checks. Measurements used an Apple M4 Pro, macOS 27.0.1 arm64, Rust 1.99.0, and FFmpeg 9.1.

The initial scenario in the table had 32 steps. After the rename, we added four steps to verify the home logo and app name in the profile and return home. The current [steps.json](steps.json) checks 15 expectations in 36 steps.

## How the tools informed decisions

| Question | Tools | Findings and changes |
| --- | --- | --- |
| Can another agent run the app? | `rite new`, `api`, `package`, `capabilities --render` | We generated a local CLI link and skill links for Codex and Claude Code. Dynamic image paths prompted the analyzer to suggest WebP and networking. We enabled only the JPEG and SVG decoders the artwork needs. Rendering mode reported ten MCP tools. |
| Can a new app navigate to a playback request? | `check`, `tree`, `inspect` | All 13 expectations in the original 32-step [scenario](steps.json) matched. We checked titles, episode changes, My List, Korean search, and the distinction between external screenings and local playback. |
| Do the same controls work with a mouse? | `check --render` | All nine expectations in the 25-step [pointer scenario](pointer.json) matched. The featured title changed on release and stayed put during the press. We dragged to 21 seconds while paused and returned to Details. |
| Is there motion between states? | `timeline` | At 0, 75, and 230 ms, the tab underline moved from x=224 to 260.67 to 290 px. The incoming banner moved from 48 to 21.33 to 0 px. We put the ID on its parent group because decorative images are hidden from the accessibility tree. |
| Is the artwork displayed correctly? | `screenshot` and visual review | We replaced the Big Buck Bunny source because it overlaid frame numbers, cropped a test marker from Tears of Steel, reframed a poster to keep the rabbit's face visible, and chose a series still that kept the synopsis clear of the main character. |
| Can a comparison distinguish two screens? | `snapshot`, `diff` | A fresh process rendered Home with zero changed pixels. After switching banners and waiting 320 ms, 803,796 pixels changed, triggering the expected `visual_mismatch`. The bounds were x=3, y=0, width 1437, height 575. |
| Is the video advancing or just the clock? | Consecutive `act` captures and FFmpeg `framecrc` | We compared a central 960×470 crop without controls. Two frames differed during playback and matched 1.15 seconds apart while paused. The live counter advanced past the 28-second source to 32 seconds. |
| How did we test the window and decoder failures? | `./rite dev`, `screenshot --window`, a run without FFmpeg | Pressing q in the terminal exited with status 0. A Cocoa window capture during Tears of Steel had no missing or masked areas. Without FFmpeg, retry and back navigation still worked. |

## Issues found while building the demo

1. **False clipping reports in smaller windows.** At 1152×720, `check` reported 16 issues despite visible text. A 300×200 regression test reproduced false overflow of 140 px on both sides when a parent was scaled to half size. The checker now measures text locally and transforms it to the same window coordinates used for drawing. The scale tests and original HLS seek scenario passed.
2. **Decoding images again on return.** After `profile --components` showed costly banner processing, we set `ReleasePolicy::Never` for the fixed catalog. A runtime test revealed that detached still images ignored it. They now use the existing size-limited cache. We also verified that the default policy still releases images.
3. **Flickering poster edges during wheel scrolling.** An image extended one row beyond its gradient, exposing the original color. The renderer now evaluates rectangular images and gradients at pixel centers on CPU, Metal, and GLES, preserving partial coverage at rounded edges.

### Wheel scrolling regression checks

- On macOS we used `scroll` and `screenshot` through `./rite check --render` at 1152×720, 1440×900, and 1920×1280. At offsets of 68, 68.13, 68.40, 68.51, 68.75, 69.02, 70.31, and 70.78 px from the top of Home, we checked the row just below ten cards. Excluding 8 px at each end, an RGB channel exceeded 48 in 95 of 240 checks before the fix and zero afterward.
- On Ubuntu X11 we scrolled in both directions with the pointer over the first card and between cards. We counted frames where a bright line appeared under the other four cards together. Of 28 distinct captures, ten showed the artifact before the fix and none afterward. The number of frames varies by environment.
- The wheel regression test checks that a red image behind an opaque cover stays hidden 50 ms after wheel input. Run `cargo test --locked -p riteui-runtime --lib wheel_scroll_keeps_image_edges` from the repository root.

## Response size and scope

| Task | Full result | Focused query | Reduction |
| --- | ---: | ---: | ---: |
| Locate the Play button, role, and source | `tree --limit 200` returned 74 nodes, 11,508 bytes | `inspect --id play` returned one node, 502 bytes | 95.6% |
| Verify the same 32 steps | `check` returned 5,514 bytes | `check --compact` returned 146 bytes | 97.4% |

These are UTF-8 byte counts for JSON on stdout. They measure neither tokens nor development time saved. We read summaries on success, inspected the relevant ID and step on failure, and requested images only when needed. The CLI, MCP over stdio, and JSON files make the checks repeatable. We didn't benchmark other models or IDE connections.

## Navigation and playback costs

The [profile](profile.json) moved back and forth between banners, across the title list, and between Movies and Home. We measured 12 inputs in two repetitions after one warmup in a release build. Captures and component profiling ran separately. This hidden SDL software run excludes physical presentation time, total decoder thread cost, and GPU time.

| Resolution | Frames | Median work | Work p95 | Submission interval p95 | Input to first submission p95 | Above 16.67 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1440×900 | 194 | 6.61ms | 12.27ms | 17.51ms | 20.65ms | 1.5% |
| 1920×1080 | 136 | 22.02ms | 26.78ms | 27.33ms | 30.40ms | 76.5% |

- At 1440×900, a separate component run identified banner art and gradients as the most expensive nodes. Reducing the poster corner effect lowered p95 work from 18.26 to 13.44 ms. An offscreen banner experiment took 18.70 ms and was dropped.
- At 1920×1080, playing Sintel for 4.5 seconds gave p95 work of 7.20 ms. The 221 submissions included UI updates. The source runs at 24 fps. **High-resolution navigation missed the 60 Hz target.**
- Background activity and screen state affect results even on the same device. We set no artificial pass threshold.

### Retina follow-up

We compared `frameInfo.logicalSize` and `pixelSize` in visible-window `screenshot` responses. Removing the setting that kept both at 1440×900 on a 2× display restored 2880×1800 output. A [pointer test](pointer.json) then landed at 27 seconds instead of 21. Reading the seek bar's position and size with `Controller::read` and converting input to local coordinates restored 21 seconds in the default window and a 1280×720 window with side margins.

`profile --components` showed that the full-width banner was cropping and enlarging the same area every frame. The app now caches up to 24 MiB of scaled output per opaque photo. At 3840×2560, one measured run after one warmup reduced median work from 42.40 to 25.77 ms.

Immediately after enabling Retina, we repeated [the same navigation](profile.json) twice after one warmup on an Apple M4 Pro in a real 2× window. The macOS development build used SDL software rendering without component profiling.

| Window (points) | Output (pixels) | Median work | Work p95 | Median submission interval |
| --- | --- | ---: | ---: | ---: |
| 1440×900 | 2880×1800 | 13.09 ms | 21.51 ms | 16.96 ms |
| 1920×1280 | 3840×2560 | 25.50 ms | 43.60 ms | 29.70 ms |

At a fixed 1×, median work in those two windows was 5.64 and 11.35 ms. Rendering four times as many pixels at 2× pushed the larger window over the 16.67 ms budget for 60 Hz.

### Faster transitions at native 2× resolution

The first frame after a click stood out in `profile`. Open Cinema and [Homi](../iot-home/README.md) both cleared 9.83 million pixels to white before drawing opaque pages inside `Navigator` and `Column`. We now skip that step for an opaque page covering the window. Multiple cores share large images and gradients. Banners reuse scaled pixels when the crop and pixel alignment match. Reopening a tab reuses cached icons.

On an Apple M4 Pro with a 2× macOS window, we warmed up [banner movement, horizontal lists, and tab changes](profile.json) once. We ran two development repetitions and four release repetitions, remeasuring the earlier build (`0ab474dc`) on the same device. Component profiling was off. The [benchmark commands](README.md#retina-rendering-and-seeking) take window dimensions in points.

| Build and SDL renderer | Output pixels | Frames | Work median / p95 | Above 16.67 ms | Submission interval median / p95 | First submission after input p95 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Previous dev · software | 3840×2560 | 111 | 25.08 / 43.25 ms | 78.4% | 29.24 / 42.49 ms | 54.42 ms |
| Dev · Metal | 3840×2560 | 171 | 10.48 / 17.54 ms | 6.4% | 16.47 / 17.62 ms | 28.65 ms |
| Release · Metal | 3840×2560 | 343 | 10.34 / 15.52 ms | 4.4% | 16.49 / 17.33 ms | 22.23 ms |
| Dev · Metal | 2880×1800 | 175 | 7.15 / 13.35 ms | 4.6% | 16.45 / 17.08 ms | 27.23 ms |

Work includes CPU drawing and SDL submission. When SDL supports Metal on macOS it transfers the finished frame at native resolution. During motion, input and timers continue while submissions follow a 60 Hz cadence. Intervals cover successive frames during a transition, excluding idle and Lottie-only frames. The first submission after a click is counted separately.

At 3840×2560 in release mode, p95 work met the 60 Hz budget, but 15 of 343 frames exceeded 16.67 ms. The first frame back on Home was slowest at 23.08 ms. Submission intervals can differ from actual display intervals.

MCP captures synchronized to the same instant matched byte for byte before and after the changes on Home, 84 ms into horizontal scrolling, and in Movies. We repeated the 36-step `steps.json` run and seek-bar drag in a 2× window.

## Test scope and timing

| Run | Result | Elapsed time and breakdown |
| --- | --- | --- |
| Open Cinema `cargo test --features agent --locked` | 5 passed | 2.02 s total, 0.91 s Cargo build, 0.59 s tests |
| Open Cinema `cargo fmt` and Clippy with warnings as errors | Passed | 0.06 s and 0.59 s respectively |
| Open Cinema release build and `test_tools.py` | 6 passed | 3.89 s build including 3.87 s Cargo, 44.75 s integration tests |
| Regular release build without agent support | Passed | 20.42 s total, 20.40 s Cargo |
| RiteUI app `cargo test -p riteui --features agent --tests --locked` | 188 passed | 12.20 s total, 4.00 s Cargo build |
| Rendering CLI `python3 tools/test_render.py` | 8 passed | 8.31 s total, 8.25 s tests |
| After the wheel fix, `cargo test -p riteui-runtime --features inspection --lib --locked` | 1,562 passed, 4 previously excluded | 45.29 s total, 0.07 s Cargo build, 45.18 s tests |
| macOS Metal compositing | 11 passed | 14.57 s total, 13.00 s Cargo build, 0.67 s tests |
| Ubuntu GLES compositing | 17 passed | 13.40 s total, 12.81 s Cargo build, 0.49 s tests |
| Ubuntu `tests/parity/verify` | Six wheel and image checks plus the remaining 43 passed | First run 33.72 s including 19.78 s Cargo, follow-up 121.18 s including 23.71 s Cargo |

Two DejaVu Sans line-height tests failed on the first runtime run because the reference fonts were missing. We linked the current runtime's `src` and `tests` plus DejaVu Sans, Liberation Sans, and Noto Sans from `reference-fonts` under `RITEUI_RUNTIME_DIR` and reran the suite with the same font criteria.

`ffprobe -count_frames` confirmed one 24 fps video track with 672 frames in each local clip. The regular release build reported an existing unused `panic::Location` warning in `app/src/element.rs`. We tested Home wheel scrolling on Ubuntu. We did not test on a Tizen device or verify regional playback of full films on external sites.

## Reproduction

Complete the [setup and integration tests](README.md), then run these commands in the same directory. Use a fresh directory for snapshots.

```sh
./rite capabilities --render --json
./rite inspect --id play --json
./rite tree --limit 200 --json
printf '%s\n' '{"steps":[{"click":"next"}]}' | ./rite timeline --steps - --id banner-art --frames 0,75,230 --json
./rite snapshot --output target/base
./rite diff --baseline target/base --output target/same --json
./rite profile --release --steps profile.json --warmup 1 --repeat 2 --size 1440x900 --json
./rite profile --release --steps profile.json --warmup 1 --repeat 2 --size 1920x1080 --json
./rite profile --release --steps profile.json --warmup 1 --repeat 2 --components --json
printf '%s\n' '{"steps":[{"click":"play"},{"wait":4500},{"expect":{"id":"error","present":false}},{"expect":{"id":"loading","present":false}}]}' | ./rite profile --release --size 1920x1080 --hz 24 --idle-ms 0 --steps - --json
```
