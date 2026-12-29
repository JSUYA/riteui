# Invoked by ./rite test from the SDK root. Stop at the first failing command.
set -eu
unset PYTHONOPTIMIZE
if [ "$1" != runtime ]; then
    python3 tools/check_boundary.py
    python3 tools/package.py --check
    python3 tools/test_engine.py
    python3 tools/test_shared.py
    python3 tools/test_widgets.py
    python3 -m unittest discover -s tools -p test_tizen.py
    python3 tools/test_release.py
    python3 tools/test_archives.py Archives.test_unlisted_files_and_mismatched_catalogs_are_rejected
fi
if [ "$1" = boundary ]; then
    exit 0
fi

command -v ffmpeg >/dev/null || { echo "Install FFmpeg to test Open Cinema" >&2; exit 1; }
export CARGO_PROFILE_DEV_DEBUG=0
./rite setup
./rite doctor --json
cargo test --workspace --locked --all-features --all-targets
python3 tools/test_external.py
python3 tools/test_sdk_host.py
python3 tools/test_render.py
python3 tools/test_dev.py
(
    export CARGO_TARGET_DIR="$PWD/target/samples"
    for app in ui_gallery iot-home open-cinema; do
        manifest="samples/$app/Cargo.toml"
        cargo test --locked --manifest-path "$manifest" --features agent -- --test-threads=1
        cargo build --locked --release --manifest-path "$manifest" --features agent
        python3 "samples/$app/test_tools.py" "$CARGO_TARGET_DIR/release/$app"
        python3 tools/compare_frames.py --sample "$app" "$CARGO_TARGET_DIR/release/$app"
    done
    python3 tools/compare_frames.py --sample iot-home --size 800x480 --size 1280x800 --json \
        "$CARGO_TARGET_DIR/release/iot-home" > "$CARGO_TARGET_DIR/homi-panels.json"
    cat "$CARGO_TARGET_DIR/homi-panels.json"
)
python3 tools/test_archives.py
