"""Install the exact engine selected by this SDK. No engine source checkout is needed."""
import argparse
import fcntl
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
from urllib.error import HTTPError
from urllib.request import urlopen

from assemble import ROOT, compatible, sha, verify

REPO = "JSUYA/riteui-sdk"
LOCK = ROOT / "engine.lock.json"


def host():
    arch = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}.get(platform.machine())
    system = {"darwin": "apple-darwin", "linux": "unknown-linux-gnu"}.get(sys.platform)
    if not arch or not system or (sys.platform == "linux" and platform.libc_ver()[0] != "glibc"):
        raise ValueError("This SDK supports native macOS and glibc Linux builds on x86_64 or ARM64")
    return f"{arch}-{system}"


def release(lock):
    version, revision = lock["version"], lock["revision"]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) or type(revision) is not int or revision < 1:
        raise ValueError("Invalid engine version or revision")
    return f"engine-v{version}-r{revision}"


def fetch(path, tag):
    local = os.environ.get("RITEUI_ENGINE_ARCHIVE")
    if local:
        shutil.copyfile(local, path)
        return
    if os.getenv("CARGO_NET_OFFLINE") == "true":
        raise ValueError("Offline build: supply RITEUI_ENGINE_ARCHIVE or run ./rite setup online first")
    print(f"rite: downloading {tag}/{path.name}", file=sys.stderr)
    url = f"https://github.com/{REPO}/releases/download/{tag}/{path.name}"
    try:
        with urlopen(url, timeout=90) as source, path.open("xb") as out:
            shutil.copyfileobj(source, out)
    except HTTPError as exc:
        # A private preview returns 404 to an anonymous download.
        if exc.code != 404 or not shutil.which("gh"):
            raise
        cmd = ["gh", "release", "download", tag, "-R", REPO, "-p", path.name, "-D", path.parent]
        if subprocess.run(cmd, timeout=240).returncode:
            raise ValueError(f"Cannot download {tag}. Check SDK repository access or supply RITEUI_ENGINE_ARCHIVE") from exc


def validate(engine, target, version, pin, quick=False):
    if engine.is_symlink() or sha(engine / "manifest.json") != pin["manifest"]:
        raise ValueError("Engine manifest differs from engine.lock.json")
    manifest = json.loads((engine / "manifest.json").read_text()) if quick else verify(engine)
    if quick:
        compatible(manifest)
    if manifest["version"] != version or manifest["target"] != target or manifest["abi"] != 1:
        raise ValueError("Engine version, ABI or host mismatch")
    for name in ("bin/riteui-mcp", "rust/libriteui.rlib", "rust/rustc.txt", "include/riteui.h"):
        if not (engine / name).is_file() or name not in manifest["files"]:
            raise ValueError(f"Missing required file {name}")
    if quick and sha(engine / "bin/riteui-mcp") != manifest["files"]["bin/riteui-mcp"]:
        raise ValueError("MCP host checksum mismatch")


def install(root=ROOT, quick=False, repair=False):
    lock = json.loads((root / "engine.lock.json").read_text())
    tag, target = release(lock), host()
    if tomllib.loads((root / "app/Cargo.toml").read_text())["package"]["version"] != lock["version"]:
        raise ValueError("Engine lock and Rust SDK versions differ")
    pin = lock["packages"].get(target)
    if not pin:
        raise ValueError(f"{tag} has no verified build for {target}. Available: {', '.join(lock['packages'])}")
    engine = root / "engine"
    with (root / ".engine-install.lock").open("a") as guard:
        fcntl.flock(guard, fcntl.LOCK_EX)
        if engine.is_symlink():
            raise ValueError("Refusing a linked engine directory")
        if engine.exists() and not repair:
            if sha(engine / "manifest.json") == pin["manifest"]:
                validate(engine, target, lock["version"], pin, quick)
                return tag, target
            # Never replace an unknown or modified directory.
            verify(engine, previous=True)
        with tempfile.TemporaryDirectory(dir=root) as tmp:
            archive = Path(tmp) / f"riteui-engine-{target}.tar.gz"
            fetch(archive, tag)
            if sha(archive) != pin["archive"]:
                raise ValueError("Engine archive SHA-256 mismatch")
            candidate = Path(tmp) / "engine"
            candidate.mkdir()
            with tarfile.open(archive, "r:gz") as tar:
                for entry in tar:
                    if not entry.isfile() or not entry.name.startswith("engine/") or ".." in Path(entry.name).parts:
                        raise ValueError(f"Unsafe engine entry {entry.name}")
                    dest = Path(tmp) / entry.name
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    with tar.extractfile(entry) as source, dest.open("xb") as out:
                        shutil.copyfileobj(source, out)
                    dest.chmod(0o755 if entry.mode & 0o111 else 0o644)
            validate(candidate, target, lock["version"], pin)
            old = None
            if engine.exists():
                old = Path(tempfile.mkdtemp(prefix=".engine-backup-", dir=root))
                engine.rename(old)
            try:
                candidate.rename(engine)
            except BaseException:
                if old and not engine.exists():
                    old.rename(engine)
                raise
            if old:
                if repair:
                    print(f"rite: previous installation saved at {old}", file=sys.stderr)
                else:
                    shutil.rmtree(old)
    return tag, target


def package(engine, out):
    """Prepare an immutable release asset and a pin for review."""
    manifest = verify(engine)
    target = manifest["target"]
    out.mkdir(parents=True, exist_ok=True)
    archive = out / f"riteui-engine-{target}.tar.gz"
    with tarfile.open(archive, "x:gz", compresslevel=4, dereference=True) as tar:
        for name in sorted([*manifest["files"], "manifest.json"]):
            tar.add(engine / name, f"engine/{name}", recursive=False)
    return {target: {"archive": sha(archive), "manifest": sha(engine / "manifest.json")}}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pack", type=Path, help="directory containing a reviewed build")
    parser.add_argument("--out", type=Path, default=ROOT / "dist")
    opts = parser.parse_args()
    try:
        if opts.pack:
            print(json.dumps(package(opts.pack, opts.out), indent=2))
        else:
            print("Verified", *install())
    except (OSError, ValueError, KeyError, tarfile.TarError, subprocess.TimeoutExpired) as e:
        sys.exit(f"rite: {e}")
