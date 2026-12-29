# Delegated MCP demos

**English** · [한국어](README.ko.md)

These desktop demos use an SDK bundle with `App::delegated_agent`, `App::presentations` and `adapters::shared_rgba_frame`. The repository's r2 pin predates those APIs. The normal samples still build with r2. Use an independently verified Rust SDK bundle for your host, Rust 1.99.0, SDL2, Python 3.11+, `rsync`, `ps` and [FFmpeg](../open-cinema/README.md) on PATH. On Ubuntu 24.04 we tested the distribution’s `ffmpeg` package.

From the samples repository root, set `SDK` to the absolute path of a fresh unpacked bundle. The apps resolve assets relative to their source directories, so keep those directories after building.

```sh
mkdir -p "${SDK:?Set SDK to the unpacked v3 Rust SDK directory}/samples"
for part in ai-native iot-home open-cinema; do
    rsync -a --exclude target "samples/$part/" "$SDK/samples/$part/"
done
cd "$SDK"
for app in iot-home open-cinema; do
    (cd "samples/$app" && cargo rustc --locked --release --target-dir target --features agent -- --cfg riteui_ai_native &&
        cp "target/release/$app" "$SDK/$app") || exit 1
done
python3 samples/ai-native/verify.py ./iot-home ./open-cinema --out captures --show
```

Omit `--show` for SDL offscreen checks. To use your own MCP client, register either absolute executable path as the stdio command, with `["--delegated"]` as its arguments. Set `RITEUI_AGENT_EXIT_ON_EOF=1` to quit on disconnect. The local launcher receives a five-minute demo grant. Never expose this launcher or the unrestricted developer `--agent` interface to an untrusted network. A production host must supply authenticated identity and its own policy and consent service.

1. Start with `tools/list` and `capabilities`. Try `present` with `{"action":"open","role":"assistant"}` in Homi or role `pip` in Open Cinema. Both request more space than the sample desktop allows. Use the returned window ID with `observe`, `tree`, `act` or `screenshot`. Omit it to target the dashboard. To close a window, send the same role with `action` set to `close` and the returned `window` ID. Omitting the ID when two PiP windows are open returns `window_required`.
2. In Homi, click `lamp-toggle`. Check that `lamp-status` reads `꺼짐` (off) and the dashboard's `power-1` reports `checked: false`. The air conditioner (`power-2`) stays on after a denied click. A door lock request (`power-7`) stops at `confirmation_required`. To suggest a note, call `lease` on the primary session with `{"id":"note","property":"data","path":"/text","value":"Read tonight","ttlMs":10000}`. Edit the field in the overlay, then set the lease value to `null`. The latest edit remains. Finally, click **어시스턴트 권한 회수** (revoke access) in the window as the local user. The window closes and subsequent `act` calls return `delegation_revoked`.
3. In Open Cinema, pause the local clip with `toggle`, then click `next` on the dashboard. Open a second PiP. It plays the new selection while the first stays paused. A third request returns `presentation_limit`. Close only the second PiP and check that its ID now returns `unknown_window`. Skip ten seconds with `forward` in the first window. Start the new title with `play` on the dashboard. Resume the original clip in PiP and check that both videos advance. Click `exit` on the main player and verify that PiP keeps playing. Close and reopen PiP to play the newly selected title. The desktop decoder uses silent local video.
4. The [runner](verify.py) compares pixels over time in each PiP to verify which video advances. It checks that both apps omit `profile` and deny direct calls to it, reject caller impersonation and coordinate input, and restore pixels after release and expiry. RSS samples include allocator caches. These checks do not measure hardware scanout or Tizen buffer imports.

Append `--pip-only` to the `verify.py` command to isolate PiP. Omit `--show` for an offscreen run. This opens and closes PiP eight times without capturing images or playing a second video. Each close checks that the window ID and FFmpeg child are gone. The output reports the app’s RSS in KiB. This also requires `pgrep`.

For each app, build ordinary release binaries with `cargo build --locked --release --features agent` in the reference and candidate SDKs. Use the same machine at idle. Run these commands from the samples repository root with the corresponding absolute paths.

```sh
python3 tools/compare_frames.py "$BEFORE" "$AFTER" --sample "$APP" --json
python3 samples/ai-native/check_budget.py "$APP" "$BEFORE" "$AFTER"
```

The first command checks exact pixels at 1920×1280 and 3840×2560. The second replays the app's profile at 1920×1280 in three alternating pairs. It fails above 2% growth in median or p95 work or peak RSS, or if candidate p95 exceeds 16.67 ms. Each metric uses the median of the three runs.
