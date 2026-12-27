# What we learned building Homi with an AI agent

**English** · [한국어](AI-DEVELOPMENT.ko.md)

[Run Homi](README.md#run-homi) · [Test scenario](steps.json) · [Rust tests](src/tests.rs) · [RiteUI CLI](../../docs/rite-cli.md)

Homi is a Rust app that controls the same appliances from room photos, device cards, and a Korean-language assistant. Here, the **development agent** is the AI that wrote and tested the code. The app's **voice assistant** runs predefined scenarios in Korean.

The most useful capability was replaying interactions and reading the values that changed. For example, the agent found two matches for a power switch after registering a device and going back. The CLI scenario reproduced the problem even when all 22 Rust tests passed.

## A workflow built around one mood light

| Living room light on · 783 W | After switching it off in the photo · 773 W |
| --- | --- |
| [![Mood light on in both the photo and the device card](preview.png)](preview.png) | [![Darker room, two updated power indicators, and lower total power](preview-lamp-off.png)](preview-lamp-off.png) |

Both captures came from the same 1920×1280 app. Run this from the repository root to check the interaction without opening a window.

```sh
cd samples/iot-home
./rite check --steps - --json <<'JSON'
{"steps":[
  {"expect":{"id":"power-1","checked":true}},
  {"expect":{"id":"watts","name":"현재 783 W"}},
  {"click":"spot-power-1"},
  {"expect":{"id":"power-1","checked":false}},
  {"expect":{"id":"spot-status-1","name":"꺼짐"}},
  {"expect":{"id":"watts","name":"현재 773 W"}}
]}
JSON
```

The agent activates `spot-power-1` in the photo. The card's `power-1`, the photo's `spot-status-1`, and the whole home's `watts` should change together. A successful `act` result lists the changed elements, `completed: 6`, and `expectations: 5`.

Change only the last expectation to `현재 782 W` (currently 782 W) to reproduce this diagnostic.

```text
step 6: src/ui/energy.rs:51:25: "watts": expected Name("현재 782 W"), found Name("현재 773 W")
```

The [display code](src/ui/energy.rs#L51) calls `home.watts()`. From there you can trace the [power calculation](src/model.rs#L218). Here the expectation was deliberately wrong. The source location gives you a place to start investigating.

## Why a switch appeared twice even with 22 passing tests

Registering a pillow speaker in the bedroom opens its detail screen. Raise the volume, go back, select the bedroom, and check the new device's power. During development, the 47-step CLI scenario failed immediately after 15 Rust tests had passed.

```text
step 34: more than one element "power-9"; give each a unique id
```

The detail screen and device card share a [power switch](src/ui/devices.rs#L275). The outgoing screen remained interactive during the transition, so both controls matched. The photo already had a distinct ID, `spot-power-9`. We changed [Shell transitions](src/ui/mod.rs#L131) to hide the previous screen immediately and animate only the incoming screen.

### Repeating the comparison under the same conditions

In a separate copy, we removed just the `view.set_visible(false)` calls in `exit_signal` and `pop_exit_signal`. All other source files and build settings stayed the same. We ran the original 47-step scenario and the current 54-step scenario from the beginning.

| Test | Previous screen left visible | Current code |
| --- | --- | --- |
| Rust tests | 22 passed | 22 passed |
| 47 steps | Duplicate `power-9` at step 34 | 47 passed |
| 54 steps | Duplicate `power-9` at step 41 | 54 passed |
| Original scenario with a 250 ms wait before checking power | Same duplicate at step 35 | 48 passed |

Seven extra steps for the photo and its state moved the [same power check](steps.json#L43) later in the sequence. The [Rust test helper `tap`](src/tests.rs#L19) waits for the transition to finish. The CLI keeps interacting and checks that each ID resolves to one target. **Coverage and timing** explain the difference. Rust tests could also detect this issue by exercising the same path and checking uniqueness.

To verify the current behavior, run these commands in `samples/iot-home`.

```sh
./rite check --steps steps.json --json
cargo test --locked --features agent
```

## Where the tools helped

| Task | Evidence | Verification |
| --- | --- | --- |
| Writing declarative views | We started with the [skill](../../.agents/skills/riteui/SKILL.md), then used `./rite api` and the [generated API reference](../../app/llms.txt) to check names and required arguments. | We compiled against the current checkout and ran `check`. |
| Text contrast | All in the device filter, Today in the date selector, and Living room in the room picker all reported a ratio of 1.1. Each diagnostic pointed to the same line in a shared component. | We changed each selection and called `ui.check()` on the new state. |
| Motion | The switch thumb initially jumped 28 pixels in one go, and the list had no intermediate movement. | We checked the [thumb at 50 ms and a mid-transition reversal](src/tests.rs#L39) and the [list direction at 60 ms with fixed arrows](src/tests.rs#L63). |
| Looping animations | A device card and room photo could show the same progress indicator simultaneously. | We [looped only visible tasks](src/tests.rs#L543) and [checked that canceling voice input removed the waveform](src/tests.rs#L576). |
| Variable assistant replies | Wording can vary while the effect of a command stays the same. | We checked [rejection of 99°C and acceptance of 23°C](src/tests.rs#L605), the home temperature, and the activity log. |

### How the app design helped

The [assistant](src/ui/voice.rs#L79) receives text and an optional `Command`. [UI buttons](src/ui/viewer.rs#L187) create the same commands. The app replaces the home state only when [`Panel::execute`](src/ui/mod.rs#L60) succeeds. This lets the agent check the same outcome across input methods. The pattern also works with other UI frameworks.

The [device, assistant, and speech APIs](src/api.rs) are separate, but the demo answers immediately from memory. These tests exclude network latency, audio recording, and the accuracy of commands generated by a language model.

### How long the scenario stayed useful

| Demo revision | App change | Rust tests | CLI steps | Expectations |
| --- | --- | ---: | ---: | ---: |
| `e0d24852` | Initial 720p home | 11 | 37 | 17 |
| `24c5f3a9` | 1920×1280 glass dashboard | 15 | 47 | 20 |
| `0e721a2e` | Removed circuit artwork | 15 | 47 | 20 |
| `1d5da4a3` | Pointer feedback, photo album, transitions | 18 | 54 | 23 |
| `9709c1c0` | Added Lottie | 19 | 54 | 23 |
| `df41c67b` | Improved Retina rendering | 19 | 54 | 23 |
| `cedd2fb5` | Improved switches and slides | 22 | 54 | 23 |
| `659a8dad` | Updated SVG status icons | 22 | 54 | 23 |

The last five revisions used identical [steps.json](steps.json) files with 29 clicks, two text inputs, and 23 expectations. Stable IDs kept the checks useful across visual and layout changes. A change in the **user journey**, such as a room filter moving a device to a different room, still requires a scenario update.

## What automated checks missed

- **Pointer input needed its own test.** A CLI click activates the accessibility action. It cannot tell which overlapping element receives a real pointer event. Dragging room photos needed mouse input tests and a runtime fix.
- **Motion and visual quality needed inspection.** The [CLI](../../rite#L273) checked the screen before and after a batch of actions. We had to inspect rendered frames for ghosting and small lock icons. To reproduce clipped text, we measured ten uppercase Bs. Layout reserved 138 pixels while drawing required 140. User feedback led us to remove the circuit artwork and introduce a photo album.
- **Some fixes belonged in the SDK.** Initially the macOS linker couldn't find SDL2 and pressing Ctrl+C repeatedly exposed a shutdown exception. We changed both the build settings and the [development tool](../../tools/dev.py). App teams without SDK access may face extra work here.

### Measuring performance separately

On an Apple M4 Pro, we repeated Devices → Energy → Assistant → Home three times in a macOS window using SDL software rendering. The two experiments used different changes and window sizes.

| Experiment | Metric | Before | After |
| --- | --- | ---: | ---: |
| Logical resolution and background reuse in a 1920×1280 Retina window | Median time from release to first SDL submission | 105.5 ms | 19.6 ms |
| Sampling and compositing improvements after resizing from 1920×1280 to 2460×1318 | Frames exceeding 16.67 ms of work | 39/113 (34.5%) | 16/127 (12.6%) |

The second experiment counted frames that began work within 160 ms of a transition. In a hidden 3840×2160 window, all 55 frames still exceeded 16.67 ms. We dropped the first experiment's fixed 1× scale because it blurred fine lines and text when enlarged. [Current Retina results](README.md#transition-performance-on-retina-displays) use the actual display scale.

These measurements describe the renderer at that point in development. They do not measure physical display latency, Raspberry Pi performance, or time saved by AI.

## How other tools would approach the same app

We considered two tasks. Can the agent switch off the light in a photo and check the card and power reading together? Can it identify the right switch after device registration? The comparison draws on official documentation and public tests. We didn't port Homi or benchmark development time or rendering speed in other frameworks.

| Option | What helps in this app | What to evaluate |
| --- | --- | --- |
| [SDL2 alone](https://wiki.libsdl.org/SDL2/Introduction) | Direct control over the [event loop](https://wiki.libsdl.org/SDL2/SDL_PollEvent) and drawing suits devices with a few fixed screens. | Exposing switch roles, states, IDs, and changes to an agent requires integration work. Homi itself uses SDL for windows and input. |
| Tizen DALi C++ | Reuse the [scene graph and animations](https://github.com/dalihub/dali-core), [Toolkit](https://github.com/dalihub/dali-toolkit), and existing assets. [Official button tests](https://github.com/dalihub/dali-toolkit/blob/master/automated-tests/src/dali-toolkit/utc-Dali-Button.cpp#L683-L718) exercise touch and signals directly. | Check what existing product tests need to expose live screen state and trace failed actions to source. |
| [Slint](https://docs.slint.dev/latest/docs/slint/guide/tooling/ai-coding-assistants/) | Official AI skills and MCP, plus [dragging, key input, and headless capture](https://slint.dev/blog/slint-and-AI-MCP). | The closest comparison. Check how much of Homi's separate capture and pointer tooling Slint could replace. |
| [iced](https://book.iced.rs/first-steps) | Separating messages from state updates suits the commands shared by buttons and the assistant. [iced_test](https://docs.rs/iced_test/latest/iced_test/) supports headless interactions and snapshots. | Check how an agent can read both simulator results and live screen state. |
| [egui](https://github.com/emilk/egui) | Immediate mode works well for device diagnostics. [egui_kittest](https://docs.rs/egui_kittest/latest/egui_kittest/) supports label-based interaction and image snapshots. | Compare target selection during transitions and idle rendering cost under identical conditions. |

## Checks added after Homi

The most useful part of RiteUI was the ability to **act on declared IDs, read changed values and source locations, and rerun the same command**. The following checks now cover tasks we handled separately during development.

1. Compare paths and source locations in the candidate list for a `duplicate_id` error to see whether the previous screen is still present.
2. Use the [pointer scenario](pointer.json) to capture the pressed mood light and drag the room photo. Use [timeline samples](../../docs/rite-cli.md#inspect-a-transition) to check the switch thumb mid-transition.
3. Use the [frame profiler](../../docs/rite-cli.md#profile-frames) to distinguish first submission after input, intervals during a transition, and idle submission counts.
