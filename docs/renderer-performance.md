# Resolution and frame performance

**English** · [한국어](renderer-performance.ko.md)

Compare image quality and transition times in [Open Cinema](../samples/open-cinema/) and [Homi](../samples/iot-home/). Window size can differ from rendered pixel dimensions. Check `logicalSize`, `pixelSize`, `scale`, and the renderer in `frameInfo` first.

## Check an offscreen build

Build a sample with `--release --features agent`. From the SDK root, compare two builds
with the same fonts and renderer. Use `ui_gallery`, `iot-home` or `open-cinema`.

```sh
python3 tools/compare_frames.py --sample ui_gallery /path/to/previous/ui_gallery /path/to/new/ui_gallery
```

The check replays a switch, power button or banner transition at 1920×1280 and 3840×2560.
Both images must match. The median of three frame-work measurements must stay within
1.25 times the reference plus 0.5 ms. With only the new executable it checks repeatability
and reports timings without a performance threshold. These timings exclude display presentation.

## Measure a Linux panel

Run on the target device with its normal CPU and power settings. From the SDK root, build once and use the same executable for both checks. Adjust the sizes to the device.

```sh
cargo build --locked --release --features agent --manifest-path samples/iot-home/Cargo.toml
app="${CARGO_TARGET_DIR:-samples/iot-home/target}/release/iot-home"
python3 tools/compare_frames.py --sample iot-home --size 800x480 --size 1280x800 --json "$app" > panels.json
/usr/bin/time -v ./rite profile --app "$app" --size 800x480 --steps samples/iot-home/profile.json \
  --warmup 1 --repeat 4 --json > tabs.json
```

- `panels.json` compares the power button pixels and records the host architecture, renderer, frame work, submission interval and input latency per run. `./rite test` runs the same comparison and prints `target/samples/homi-panels.json` in the CI log.
- `tabs.json` measures a longer round trip through the tabs. GNU time (Ubuntu package `time`) prints CPU time and maximum resident size to stderr for the command including startup and warmup. Record the board, power mode, SDK revision and `./rite version --json` with these results.
- The offscreen tests exclude panel scanout. A hosted ARM64 runner can verify the build and pixels. Use measurements from the target board to set a performance budget.

## Reproduce the measurements in a visible window

On a 2× macOS display, a 1920×1280-point window renders at 3840×2560 pixels. Run these commands in `samples/open-cinema` or `samples/iot-home`. The executable name matches the directory name.

```sh
app="${PWD##*/}"
cargo build --locked --features agent --release
./rite profile --app "${CARGO_TARGET_DIR:-target}/release/$app" --window \
  --steps profile.json --size 1920x1280 --warmup 1 --repeat 4 --json
```

- [Open Cinema](../samples/open-cinema/profile.json) moves through the banner and horizontal lists in both directions, then opens Movies and Home. [Homi](../samples/iot-home/profile.json) visits Devices, Energy, AI assistant, and Home.
- Omitting `--window` uses SDL's hidden software renderer. Even with identical `--size` arguments, scale and submission paths can differ.
- `work` covers frame processing and SDL submission. `submissionInterval` measures time between submissions during an action. `inputToSubmit` measures time from input to the first submission. Idle and Lottie-only frames are counted separately.
- At 60 Hz, a frame has about 16.67 ms. Compare the median, p95, over-budget fraction, and first submission after input. Investigate slow frames in a [separate run with `--components`](rite-cli.md#find-the-source-of-a-slow-frame).

## Transition performance on Retina displays

On December 27, 2026, we compared the previous and optimized rendering paths on an Apple M4 Pro. After one warmup, we ran development builds twice and release builds four times with component profiling off. Metal here is the SDL renderer submitting a CPU-drawn frame. The runtime examples measure Metal compositing separately.

| App | Build · SDL renderer | Output pixels | Frames | Work median / p95 | Above 16.67 ms | Submission interval median / p95 | Input to first submission p95 |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| Open Cinema | Previous dev · software | 3840×2560 | 111 | 25.08 / 43.25 ms | 78.4% | 29.24 / 42.49 ms | 54.42 ms |
| Open Cinema | Dev · Metal | 3840×2560 | 171 | 10.48 / 17.54 ms | 6.4% | 16.47 / 17.62 ms | 28.65 ms |
| Open Cinema | Release · Metal | 3840×2560 | 343 | 10.34 / 15.52 ms | 4.4% | 16.49 / 17.33 ms | 22.23 ms |
| Open Cinema | Dev · Metal | 2880×1800 | 175 | 7.15 / 13.35 ms | 4.6% | 16.45 / 17.08 ms | 27.23 ms |
| Homi | Previous dev · software | 3840×2560 | 100 | 19.84 / 28.44 ms | 100.0% | 23.29 / 33.33 ms | 47.34 ms |
| Homi | Dev · Metal | 3840×2560 | 132 | 10.07 / 15.96 ms | 4.5% | 16.59 / 17.53 ms | 20.83 ms |
| Homi | Release · Metal | 3840×2560 | 265 | 9.51 / 14.24 ms | 3.0% | 16.50 / 17.63 ms | 19.27 ms |
| Homi | Dev · Metal | 4480×2560 | 129 | 10.68 / 18.50 ms | 6.2% | 16.61 / 17.60 ms | 23.34 ms |

At 3840×2560 in release builds, Open Cinema exceeded the budget in 15 of 343 frames and Homi in 8 of 265. Both were slowest on the first frame back on Home, at 23.08 ms and 19.29 ms respectively. We did not measure when the panel displayed those frames.

Both apps split large image operations across cores and avoid redundant work behind opaque backgrounds. We compared before-and-after PNGs at the same scale. The [Open Cinema seek bar](../samples/open-cinema/README.md#retina-rendering-and-seeking) and [Homi enlarged photo](../samples/iot-home/README.md#transition-performance-on-retina-displays) also have pointer tests at 2×.

## Earlier scrolling experiment at 1×

This separate experiment compares `3c0e34d3` with `760a37e7`. A 1× window has a quarter of the pixels of a 2× window of the same logical size.

Image drawing dominated list scrolling in Open Cinema at 1920×1080. Across 80 frames before the change, `--components` measured 16.2 ms of image processing per frame on average, with median total work of 22.4 ms. Text became blurry when scrolling caused the same scaled glyph image to be interpolated again. We investigated the two issues separately and checked that text stayed sharp during motion.

### Image and text handling

- When cropping opaque photos, the renderer computes horizontal source coordinates and interpolation weights once per column and reuses them across rows. It retains fractional coordinates. Color adjustments, masks, rounded corners, and `TextReveal` still use the general path.
- Line breaks and accessibility positions use layout coordinates. Uniformly scaled plain text renders at its final pixel size. Glyph masks are shared by integer pixel size. Rotation, nonuniform scaling, rich text, marquees, effects, and asynchronous rendering keep the layer path.
- Mask compositing stores only the visible region. Cutouts reuse the frame and scratch buffers. Layout replay shares temporary storage for child lists. When skipping offscreen grid rows, the renderer looks up the first row's key directly.

### Measurement conditions

Both revisions were built in release mode with Rust 1.99.0 on an Apple M4 Pro running macOS. We used SDL's `dummy` video driver and software renderer. Each scenario had one warmup and two repetitions. We alternated build order across three pairs of runs. Each value is the median of three runs, with arrows pointing from before to after.

`work` runs from the end of the SDL wait to frame submission. The over-budget fraction counts frames above 16.67 ms at 60 Hz. Sample counts vary because faster scenarios can submit more frames in the same time. These figures do not measure panel FPS or presentation latency.

| Scenario | Frames | Median work (ms) | p95 work (ms) | Over budget |
| --- | ---: | ---: | ---: | ---: |
| Open Cinema touch scroll 1920×1080 | 80 → 131 | 22.51 → 8.27 | 26.76 → 12.10 | 100% → 0.76% |
| Open Cinema fractional scroll 1920×1080 | 80 → 80 | 22.08 → 9.56 | 22.67 → 10.88 | 100% → 0% |
| Open Cinema navigation 1920×1080 | 133 → 191 | 22.50 → 8.86 | 29.55 → 12.35 | 75.94% → 0.53% |
| Open Cinema navigation 1440×900 | 192 → 200 | 6.28 → 4.77 | 13.20 → 8.01 | 1.56% → 0.99% |
| Homi tab switch 1920×1280 | 179 → 180 | 5.08 → 4.30 | 7.91 → 7.17 | 1.12% → 1.12% |

The submission interval is the time between consecutive frames during an action. Input latency runs from the start of an action to the first submission. CPU time adds the user and system times from `/usr/bin/time -lp`. Both CPU time and peak resident memory include startup and warmup. We passed a prebuilt executable with `--app` to exclude compilation.

| Scenario | p95 submission interval (ms) | p95 input latency (ms) | CPU time (s) | Peak RSS (MiB) |
| --- | ---: | ---: | ---: | ---: |
| Open Cinema touch scroll 1920×1080 | 28.54 → 10.50 | 38.95 → 18.16 | 3.09 → 1.94 | 98.5 → 98.5 |
| Open Cinema fractional scroll 1920×1080 | 22.45 → 9.70 | 22.68 → 10.92 | 3.36 → 1.54 | 98.5 → 98.5 |
| Open Cinema navigation 1920×1080 | 27.25 → 17.54 | 37.78 → 20.61 | 4.33 → 2.71 | 98.9 → 100.4 |
| Open Cinema navigation 1440×900 | 17.82 → 17.75 | 22.08 → 16.82 | 2.39 → 1.67 | 94.3 → 94.2 |
| Homi tab switch 1920×1280 | 18.31 → 18.03 | 19.28 → 22.86 | 1.88 → 1.73 | 86.5 → 88.5 |

In Homi the first submission took longer despite lower frame work. We repeated the comparison with six repetitions across three pairs. Median input latency rose from 12.02 to 15.35 ms and p95 from 22.00 to 22.98 ms. Work p95 fell from 11.79 to 9.06 ms, but the fraction above 16.67 ms rose from 0.57% to 1.69%. A separate `--components` run measured 23.47 ms for one frame returning home, with 7.07 ms for the room photo and 2.22 ms for the thermometer. One frame cannot explain the latency increase.

### Sharpness and allocations

The regression test displays Korean and English together at 0.8×, 1.2×, and 1.5×, shifting the position by 0.15, 0.35, 0.55, and 0.75 pixels. Each output must match a frame drawn at one of the two neighboring integer positions. Before the fix, even a 0.15-pixel shift at 0.8× failed.

In Open Cinema at 1920×1080, we aligned title regions by whole rows and compared each with the first frame. In a 180×34-pixel region, we counted pixels whose 8-bit luminance differed by more than 8. The other seven positions differed by 877–1,424 pixels before the change and zero afterward. We excluded areas that require continuous movement, such as photos.

In a separate release build, allocator calls per layout fell from 1,212 to 812 in a tree of 200 rows with four child views each. For an animation with 120 URLs, querying the current frame, pixel region, and synchronous loading flag once each dropped from 363 calls to zero. These counts cover specific operations. The table above reports peak memory for the app.

### Reproduce the measurements in a hidden window

Run the following in [samples/open-cinema](../samples/open-cinema/README.md). Copy the same `scroll.json` into the older checkout for touch scrolling.

```sh
./rite profile --release --size 1920x1080 --steps scroll.json --warmup 1 --repeat 2 --json
./rite profile --release --size 1920x1080 --steps profile.json --warmup 1 --repeat 2 --json
./rite profile --release --size 1440x900 --steps profile.json --warmup 1 --repeat 2 --json
```

The [touch scenario](../samples/open-cinema/scroll.json) drags the list up 140 pixels over 260 ms, waits 320 ms, drags back 160 pixels, then waits another 320 ms. The [behavior test](../samples/open-cinema/test_tools.py) checks that the list moves and returns to the start. For fractional motion, we sent `scroll.y` values of 10.2, 12.33, 9.6, 16.15, 13.92, 8.21, 5.32, 10.05, 9.3, and 8.4 to `browse`, then reversed the sequence and signs. Each move was followed by a 44 ms wait.

For [Homi](../samples/iot-home/README.md), use `--size 1920x1280 --steps profile.json`. See the [CLI metrics](rite-cli.md#profile-frames) for frame boundaries and profiling details.
