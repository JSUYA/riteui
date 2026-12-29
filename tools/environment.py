"""Read-only SDK diagnostics and explicit updates for Git checkouts."""
import json
import os
import platform
import subprocess
import sys
import tomllib

from engine import ROOT, host, release, selection, validate


def ai_only():
    return (ROOT / ".engine-ai").is_dir() and not (ROOT / "engine").exists()


def versions():
    lock = json.loads((ROOT / "engine.lock.json").read_text())
    target = host()
    ai = ai_only()
    directory = ROOT / (".engine-ai" if ai else "engine")
    metadata = directory / "manifest.json"
    manifest = {}
    if metadata.is_file():
        try:
            manifest = json.loads(metadata.read_text())
        except ValueError:
            pass
    if not isinstance(manifest, dict):
        manifest = {}
    info = {"sdk": tomllib.loads((ROOT / "app/Cargo.toml").read_text())["package"]["version"],
            "target": target, "pinned": release(lock, target), "installed": manifest.get("version"),
            "engineCommit": manifest.get("commit"), "mode": "ai" if ai else "full",
            "rust": tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]}
    if not ai and "abi" in manifest:
        info["abi"] = manifest["abi"]
    return info


def doctor(info):
    checks = []
    def check(name, run, fix):
        try:
            checks.append({"name": name, "ok": True, "detail": run()})
        except (OSError, ValueError, KeyError, subprocess.SubprocessError) as exc:
            checks.append({"name": name, "ok": False, "detail": str(exc), "fix": fix})

    def execute(*cmd, stdin="", cwd=ROOT):
        result = subprocess.run(cmd, cwd=cwd, input=stdin, text=True, capture_output=True, timeout=15,
                                env={**os.environ, "RUSTUP_AUTO_INSTALL": "0"})
        if result.returncode:
            raise ValueError(result.stderr.strip() or f"exited with {result.returncode}")
        return result.stdout

    ai = info["mode"] == "ai"
    def payload():
        lock, tag, target, pin, directory = selection(ROOT, ai)
        validate(directory, target, lock["version"], pin, ai=ai)
        return tag

    def ping():
        binary = ROOT / (".engine-ai" if ai else "engine") / "bin/riteui-mcp"
        reply = json.loads(execute(binary, stdin='{"jsonrpc":"2.0","id":1,"method":"ping"}\n'))
        if reply.get("id") != 1 or reply.get("result") != {}:
            raise ValueError("MCP did not answer ping")
        return "ping"

    check("python", platform.python_version, "Install Python 3.11+")
    setup = "./rite setup" + (" --only ai" if ai else "")
    present = (ROOT / (".engine-ai" if ai else "engine")).exists()
    check("engine", payload, setup + (" --repair" if present else ""))
    if checks[-1]["ok"]:
        check("mcp", ping, "brew install sdl2" if sys.platform == "darwin" else "Install SDL2 and fontconfig")
    if not ai:
        def target():
            selected = os.environ.get("CARGO_BUILD_TARGET", info["target"])
            if selected != info["target"]:
                raise ValueError(f"CARGO_BUILD_TARGET={selected} differs from native engine {info['target']}")
            return selected

        def compiler():
            # A linked app can select a different rustup override from the SDK.
            output = execute(os.environ.get("RUSTC") or "rustc", "-vV", cwd=None)
            version = ROOT / "engine/rust/rustc.txt"
            if (not output.startswith(f"rustc {info['rust']} ") or
                    (version.is_file() and output != version.read_text())):
                actual = output.partition("\n")[0] or "no rustc version"
                raise ValueError(f"Found {actual}, expected the pinned Rust {info['rust']} for {info['target']}")
            return output.splitlines()[0]

        check("target", target, f"Unset CARGO_BUILD_TARGET to build for {info['target']} or build on the destination host")
        check("rustc", compiler, "Check rust-toolchain.toml, RUSTUP_TOOLCHAIN and RUSTC in the app directory. "
              f"Install with rustup toolchain install {info['rust']} --profile minimal")
        check("cargo", lambda: execute("cargo", "-V", cwd=None).strip(), "Install Cargo via rustup")
        check("cc", lambda: execute("cc", "--version").splitlines()[0], "Install a system C compiler")
    return {"ok": all(item["ok"] for item in checks), **info, "checks": checks}


def upgrade():
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()

    if os.getenv("CARGO_NET_OFFLINE") == "true":
        raise ValueError("Offline mode: use ./rite setup with the current lock")
    if git("branch", "--show-current") != "main" or git("status", "--porcelain"):
        raise ValueError("Upgrade requires a clean SDK main branch. Use ./rite setup to keep this checkout")
    ai = ai_only()
    git("pull", "--ff-only", "origin", "main")
    os.execv(sys.executable, [sys.executable, ROOT / "rite", "setup", *(["--only", "ai"] if ai else [])])
