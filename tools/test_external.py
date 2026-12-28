"""The standalone SDK must build outside the checkout, including on a machine with no other SDK."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib

root = Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory() as tmp:
    app = Path(tmp) / "counter"
    subprocess.run([root / "rite", "new", app], check=True)
    for folder in (app, root, root / "session", *sorted((root / "samples").glob("*"))):
        manifest = folder / "Cargo.toml"
        if manifest.is_file():
            release = tomllib.loads(manifest.read_text())["profile"]["release"]
            assert release["strip"] == "symbols", manifest
    env = dict(os.environ, CARGO_NET_OFFLINE="true")
    for name in ("LIBRARY_PATH", "CARGO_TARGET_DIR", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"):
        env.pop(name, None)

    def run(*cmd, success=True):
        p = subprocess.run(cmd, cwd=app, env=env, text=True, capture_output=True, timeout=180)
        assert (p.returncode == 0) == success, (cmd, p.stderr[-2000:])
        return p.stdout if success else p.stderr

    result = json.loads(run("./rite", "check", "--json", "--steps", "steps.json"))
    assert result["ok"] and result["results"][1]["expectations"] == 2, result
    run("cargo", "build")
    run("cargo", "build", "--release")
    if (app / "target/release/counter").read_bytes()[:4] == b"\x7fELF":
        sections = run("readelf", "-SW", "target/release/counter")
        assert ".dynsym" in sections and ".symtab" not in sections, sections
    run("./rite", "screenshot", "--output", "counter.png")
    assert (app / "counter.png").read_bytes().startswith(b"\x89PNG")
    mismatch = subprocess.run(["./rite", "doctor", "--json"], cwd=app, text=True, capture_output=True,
                              env={**env, "CARGO_BUILD_TARGET": "other-host", "RUSTC": "./missing-rustc"},
                              timeout=60)
    assert mismatch.returncode == 1, mismatch
    failures = {item["name"] for item in json.loads(mismatch.stdout)["checks"] if not item["ok"]}
    assert {"target", "rustc"} <= failures, mismatch.stdout
    (app / "src/main.rs").write_text("use riteui::native::view::View; fn main() { let _ = View::new(); }")
    error = run("cargo", "check", success=False)
    assert "native" in error and "E043" in error, error
    assert "native-compat" in run("cargo", "check", "--features", "riteui/native-compat", success=False)
    print("External build, click, screenshot and private API rejection passed")
