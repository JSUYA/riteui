# UI Gallery interaction and frame measurements

**English** · [한국어](AGENT_LOG.ko.md)

## Resizing a Retina window

On December 27, 2026, we tested a release build with the software renderer on a 60 Hz macOS Retina display. The gallery used to set `.logical_resolution()`, rasterizing even vectors and glyphs at one pixel per point. Removing it lets the runtime use the window's display scale. Layout callbacks and page movement still use points.

The [full test](verify_gallery.py) opened every card and used pointer input. All 39 examples passed event and layout checks at both real window sizes and on a 1× virtual display. Each tested region changed between captures. Over-budget counts include frames that took more than 16.67 ms through SDL submission. We didn't measure physical presentation times.

| Window | Output pixels | Entry over budget / total | Interaction over budget / total | Elapsed |
| --- | --- | ---: | ---: | ---: |
| 1360×900 | 2720×1800 | 71 / 629 | 111 / 952 | 63.38 s |
| 1920×1280 | 3840×2560 | 31 / 626 | 70 / 953 | 64.80 s |
| 1360×900 virtual | 1360×900 | 1 / 695 | 0 / 1,136 | 53.31 s |

- In the larger window, Markdown had the highest p95 entry time at 23.90 ms. AnimatedImage had the highest p95 interaction time at 19.03 ms.
- We resized one SDL window from 1360×900 → 1540×1024 → 1920×1280 → 1360×900 → 880×790 → 1360×900. All six captures of the switch were 152×105 pixels, and each click changed its state.
- In a separate six-toggle run in the large window, the median submission interval rose from 16.61 to 16.63 ms and p95 from 17.24 to 18.11 ms. Over-budget frames rose from 8/150 to 14/145.
- At 2×, the background accounted for 698 ms of 766 ms spent drawing while opening a dialog and choosing a color. Keeping the translucent background and disabling full-screen blur reduced p95 work from 92.82 to 17.06 ms.
- WebKit returns a 1300×168-pixel image for a 650×84-point button. Sloped chart edges use four samples per pixel. A Linux comparison revealed faint crosshairs. Aligning horizontal and vertical lines to pixel centers fixed this and the chart and accessibility checks passed again.

## Earlier switch optimization at 1×

On December 27, 2026, we ran [39 pointer scenarios](verify_gallery.py) on macOS arm64. Following the [reproduction steps](README.md#pointer-and-frame-tests-for-all-39-examples), we opened every card in a Cocoa window and on an SDL virtual display. Both used a 1360×900 release build and the software renderer.

### Repeated switch presses

Every frame used to measure cards hidden behind the detail view. The detail view now keeps only row heights and rebuilds cards on return. We verified scroll position in both list and grid modes.

We opened the switch in the default window, waited 250 ms, hovered, pressed for 65 ms, released, and waited 340 ms to check the result. After one warmup, we measured three off/on cycles. We also sampled the thumb at 0, 40, 90, 180, and 350 ms on the virtual clock to check that it moved in one direction.

| Environment | Frames | Above 16.67 ms | Work p95 | Input to submission p95 | Median interval | Interval p95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Window, debug, before | 101 | 101 | 25.49 | 26.03 | 28.31 | 29.01 |
| Window, debug, after | 150 | 7 | 16.60 | 14.09 | 16.58 | 17.18 |
| Window, release, after | 150 | 8 | 16.78 | 15.52 | 16.59 | 17.48 |
| Window, debug, after 1920×1280 | 150 | 7 | 16.59 | 13.70 | 16.59 | 17.29 |
| Window, release, after 1920×1280 | 149 | 10 | 16.71 | 16.61 | 16.62 | 17.21 |
| Virtual, debug, before | 102 | 102 | 25.25 | 26.48 | 27.77 | 28.85 |
| Virtual, debug, after | 173 | 0 | 5.44 | 7.80 | 16.27 | 17.17 |

Times are in milliseconds. The p95 value is the 95th percentile. Window measurements include time waiting for the SDL submission call to return. They exclude GPU execution and actual display timing.

### Results by example

All scenarios handled pointer input, logged the expected events, and passed layout checks. The visible window had 205 frames over the 60 Hz budget across 629 entry and 945 interaction frames. The virtual display had one over-budget frame across 698 entry and 1,122 interaction frames.

That frame took 24.51 ms on the first visit to Markdown. Opening the screen three times in a new process gave peak entry times of 29.75, 6.78, and 5.89 ms. Measuring Markdown children was the largest component cost on the first visit. This initial delay remains.

All timing columns report p95 work in milliseconds. Entry starts when the card is pressed. Interaction covers the action listed below. Frame counts come from the visible window's interaction period. On mostly static screens with few frames, p95 can equal the maximum. This run covered representative actions only. Exhaustive event combinations and extended playback were outside its scope.

| Example | Action | Frames | Window entry | Window action | Virtual entry | Virtual action |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Button | Click count and disabled state | 21 | 17.06 | 16.67 | 14.32 | 3.07 |
| IconButton | Toggle save | 13 | 16.81 | 16.88 | 4.41 | 3.26 |
| Checkbox | Change the selection count | 18 | 17.10 | 17.53 | 6.24 | 3.52 |
| Switch | Toggle and verify off | 25 | 17.42 | 16.80 | 4.63 | 3.18 |
| Radio | Select afternoon | 16 | 17.65 | 17.73 | 5.11 | 2.55 |
| RadioGroup | Change font size | 17 | 17.37 | 17.32 | 3.77 | 2.80 |
| ProgressIndicator | Advance to 50% and change modes | 20 | 17.21 | 17.12 | 6.85 | 3.38 |
| TextField | Enter Korean text and select all | 21 | 17.19 | 16.67 | 5.50 | 3.79 |
| TextEditor | Enter multiple lines and select all | 21 | 18.73 | 16.70 | 4.89 | 3.24 |
| Text | Follow a link and toggle visibility | 25 | 17.58 | 18.11 | 5.86 | 3.92 |
| Markdown | Edit the source and preview | 22 | 20.81 | 16.78 | 24.51 | 3.21 |
| Row | Change alignment and spacing | 20 | 16.67 | 16.60 | 5.04 | 2.92 |
| Column | Change spacing and alignment | 21 | 16.56 | 17.35 | 4.04 | 3.10 |
| Grid | Select cell 4 and change columns | 20 | 17.23 | 16.63 | 3.56 | 3.49 |
| Flex | Change width and wrap | 17 | 18.04 | 16.75 | 5.12 | 3.19 |
| ZStack | Click the overlap | 17 | 17.27 | 17.40 | 4.34 | 3.03 |
| Place | Move the element | 16 | 16.82 | 16.84 | 4.37 | 2.19 |
| List | Jump to item 500 and select it | 21 | 16.80 | 16.84 | 5.97 | 4.34 |
| GridList | Select a tile and change columns | 20 | 16.70 | 17.38 | 5.94 | 3.62 |
| Section | Select and drag | 53 | 17.43 | 17.34 | 4.84 | 3.49 |
| ScrollView | Select an item and scroll to the bottom | 67 | 16.77 | 16.45 | 5.90 | 3.65 |
| PageView | Drag to page 2 | 40 | 17.46 | 16.86 | 7.66 | 3.77 |
| NavigationStack | Open the second screen | 21 | 16.76 | 16.65 | 4.96 | 3.53 |
| Dialog | Open and choose green | 42 | 17.43 | 16.62 | 3.67 | 13.92 |
| AlertDialog | Open and save | 43 | 17.42 | 16.75 | 4.54 | 14.45 |
| Toast | Show and dismiss automatically | 43 | 17.28 | 16.74 | 3.50 | 4.46 |
| Image | Zoom into the center | 6 | 17.48 | 16.94 | 4.71 | 4.06 |
| AnimatedImage | Pause, seek, and play | 17 | 17.55 | 17.59 | 4.70 | 6.77 |
| Lottie | Pause, seek, and play | 15 | 17.95 | 16.68 | 6.30 | 3.44 |
| Canvas | Redraw the sky and sun | 16 | 16.67 | 17.16 | 5.19 | 3.51 |
| Chart | Click the plot and switch chart types | 19 | 17.42 | 17.58 | 6.89 | 3.64 |
| MediaSurface | Flip horizontally and pause | 49 | 17.45 | 17.24 | 3.54 | 3.23 |
| VideoPlayer | Play, pause, and check the preview | 12 | 17.53 | 17.32 | 4.97 | 4.33 |
| WebView | Click an HTML button and check the JS response and image | 7 | 16.69 | 16.76 | 5.35 | 3.14 |
| AppWidget | Connect, update, and recover | 5 | 16.90 | 16.32 | 3.56 | 5.08 |
| GlSurface | Request rendering and check the callback | 37 | 17.60 | 17.26 | 3.19 | 3.26 |
| PointerEvents | Click the input region and resize | 22 | 17.64 | 17.49 | 4.40 | 4.20 |
| DragDrop | Drag to transfer text | 24 | 17.44 | 17.45 | 4.22 | 2.91 |
| Motion | Animate a resize | 36 | 16.84 | 17.27 | 4.18 | 3.91 |

### Visual comparisons and regression checks

- An image logged a zoom event without changing. We fixed cropping in `Cover` and compared captures of the image alone.
- Redrawing the canvas changed the sky color and sun position. A second click restored the original scene.
- In the macOS web view, each local HTML button click changed both the WebKit image and the JavaScript count. We also verified reset and headless shutdown. The eleven buttons below send synthetic events individually.
- We compared two images from the local widget provider and tested recovery from errors and interrupted creation through the widget and its separate controls. Installed Tizen widgets were outside the test.
- For `MediaSurface` and `VideoPlayer`, captures 180 ms apart matched after pausing. They use local RGBA frames and a Lottie preview respectively. The `GlSurface` test verified the render callback. The tests covered neither external video decoders nor GPU shaders.
- Thirteen Rust gallery tests passed on each of macOS and Ubuntu, along with ten macOS CLI integration tests and 243 runtime image tests. Ubuntu screen comparisons also passed for three switch cases, two image cases, two Lottie cases, and two chart and canvas cases.

## Tizen 11

These 1920×1080 emulator captures show the gallery before the cards began rendering live widgets. The [catalog](preview-tizen.png) opened with the keyboard closed. Focusing the text field opened the [Korean keyboard](preview-keyboard.png).
