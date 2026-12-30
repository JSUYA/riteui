"""Assemble self-contained SDK archives from an approved, unpacked engine payload."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import tarfile

ROOT = Path(__file__).resolve().parents[1]
COMMON = ("rite", "LICENSE", ".agents/skills/riteui/SKILL.md",
          ".agents/skills/riteui/agents/openai.yaml", ".claude/skills/riteui")
API = ("agent-catalog.json", "agent-guide.md", "llms.txt")
RUST = ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "tools/dev.py", "tools/package.py", "tools/tizen.py", "tools/shared.py",
        "app/Cargo.toml", "app/build.rs", "app/assets/icon.png",
        "app/examples/counter.rs", "app/examples/agent.rs", "app/examples/surface.rs", "brand/icons/round-512.png")
KINDS = ("ai", "rust")
ENGINES = {"bin/libriteui.so.1", "bin/libriteui.dylib"}
# Only already-pinned engine releases may carry these files.
LEGACY_C = {"include/riteui.h", "lib/libriteui.dylib", "lib/libriteui.so.1", "lib/libriteui.so"}


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def revision(lock, target):
    value = lock["packages"].get(target, {}).get("revision", lock["revision"])
    if type(value) is not int or value < 1:
        raise ValueError("Invalid engine revision")
    return value


def api_dir(target, commit=None):
    # A new build for a pinned older host must still match the current catalog.
    lock = json.loads((ROOT / "engine.lock.json").read_text())
    pin = lock["packages"].get(target, {})
    if "revision" in pin and (commit is None or commit == pin["commit"]):
        return ROOT / "app" / f"r{revision(lock, target)}"
    return ROOT / "app"


def compatible(manifest, *, previous=False):
    if "abi" in manifest and (type(manifest["abi"]) is not int or manifest["abi"] != 1):
        raise ValueError("Incompatible legacy engine ABI")
    if previous:
        return  # An intact earlier installation may use a different catalog or protocol.
    api = api_dir(manifest["target"], manifest.get("commit", ""))
    if (manifest["protocol"] != "2025-06-18"
            or manifest["catalog"] != sha(api / "agent-catalog.json")
            or not re.fullmatch(r"(aarch64|x86_64)-(apple-darwin|unknown-linux-gnu)", manifest["target"])):
        raise ValueError("Incompatible engine protocol, host platform or component schema")


def verify(engine, *, previous=False):
    manifest = json.loads((engine / "manifest.json").read_text())
    compatible(manifest, previous=previous)
    if not manifest["files"] or "bin/riteui-mcp" not in manifest["files"]:
        raise ValueError("Unrecognized engine payload")
    actual = {}
    for file in engine.rglob("*"):
        rel = file.relative_to(engine).as_posix()
        if file.is_symlink() and not (rel == "lib/libriteui.so.1" and file.readlink() == Path("libriteui.so")):
            raise ValueError(f"Unexpected engine link {rel}")
        if file.is_dir() or rel == "manifest.json":
            continue
        if not file.is_file():
            raise ValueError(f"Unexpected engine entry {rel}")
        if not (rel in {"bin/riteui-mcp", "rust/rustc.txt"} | ENGINES
                or ("abi" in manifest and rel in LEGACY_C)
                or (rel.startswith("rust/") and file.suffix in {".dylib", ".so", ".rlib"})
                or (rel.startswith("licenses/") and file.suffix in {"", ".md", ".txt", ".json"})):
            raise ValueError(f"Unexpected file {rel}")
        actual[rel] = sha(file)
    if actual != manifest["files"]:
        raise ValueError("Engine payload failed SHA-256 verification")
    return manifest


def assemble(engine, out, kind):
    if kind not in KINDS:
        raise ValueError(f"Unknown SDK bundle: {kind}")
    manifest = verify(engine)
    name = f"riteui-{kind}-{manifest['target']}"
    entries = {path: ROOT / path for path in COMMON}
    api = api_dir(manifest["target"], manifest.get("commit", ""))
    entries.update({f"app/{file}": api / file for file in API})
    for readme in ("README.md", "README.ko.md"):
        entries[readme] = ROOT / "docs/packages" / readme
    folders = {"bin", "licenses"}
    if kind == "rust":
        entries.update({path: ROOT / path for path in RUST})
        entries["app/src/lib.rs"] = ROOT / "app/src/lib.rs"
        folders.add("rust")
    for path in manifest["files"]:
        if path.split("/")[0] in folders:
            entries["engine/" + path] = engine / path
    out.mkdir(parents=True, exist_ok=True)
    archive = out / f"{name}.tar.gz"
    with tarfile.open(archive, "x:gz", compresslevel=4, dereference=True) as tar:
        for key, path in sorted(entries.items()):
            # Only ship file contents. Materialize the skill directory link below.
            if key == ".claude/skills/riteui":
                for suffix in ("SKILL.md", "agents/openai.yaml"):
                    tar.add(entries[f".agents/skills/riteui/{suffix}"], f"{name}/{key}/{suffix}", recursive=False)
                continue
            if not path.is_file() or not path.resolve().is_relative_to(
                    engine.resolve() if key.startswith("engine/") else ROOT):
                raise ValueError(f"Missing or external file {key}")
            tar.add(path, f"{name}/{key}", recursive=False)
    print(sha(archive), archive.name)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kind", choices=KINDS)
    parser.add_argument("--engine", type=Path, default=ROOT / "engine")
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    args = parser.parse_args()
    assemble(args.engine, args.out, args.kind)
