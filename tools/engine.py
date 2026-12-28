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

REPO = "JSUYA/riteui"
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


def download(path, tag):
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


def cache():
    base = os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache"
    return Path(base) / "riteui" / "archives"


def clean_cache():
    removed = 0
    for path in cache().glob("*.tar.gz"):
        if re.fullmatch(r"[a-f0-9]{64}\.tar\.gz", path.name) and path.is_file():
            path.unlink()
            removed += 1
    return removed


def fetch(path, tag, digest):
    if not re.fullmatch("[0-9a-f]{64}", digest):
        raise ValueError("Invalid archive pin")
    local = os.environ.get("RITEUI_ENGINE_ARCHIVE")
    cached = cache() / f"{digest}.tar.gz"
    if local:
        shutil.copyfile(local, path)
    elif cached.is_file() and not cached.is_symlink() and sha(cached) == digest:
        shutil.copyfile(cached, path)
    else:
        if os.getenv("CARGO_NET_OFFLINE") == "true":
            raise ValueError("Offline build: supply RITEUI_ENGINE_ARCHIVE or run ./rite setup online first")
        cache().mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=cache()) as tmp:
            candidate = Path(tmp) / path.name
            download(candidate, tag)
            if sha(candidate) != digest:
                raise ValueError("Engine archive SHA-256 mismatch")
            shutil.copyfile(candidate, path)
            candidate.replace(cached)
    if sha(path) != digest:
        raise ValueError("Engine archive SHA-256 mismatch")


def validate(engine, target, version, pin, quick=False, ai=False):
    if engine.is_symlink() or (engine / "manifest.json").is_symlink() or sha(engine / "manifest.json") != pin["manifest"]:
        raise ValueError("Engine manifest differs from engine.lock.json")
    manifest = json.loads((engine / "manifest.json").read_text()) if quick else verify(engine)
    if quick:
        compatible(manifest)
    if manifest["version"] != version or manifest["target"] != target:
        raise ValueError("Engine version or host mismatch")
    required = ["bin/riteui-mcp"]
    if ai:
        if any(n != "bin/riteui-mcp" and not n.startswith("licenses/") for n in manifest["files"]):
            raise ValueError("Unexpected AI payload")
    else:
        required.extend(["rust/libriteui.rlib", "rust/rustc.txt"])
        if "abi" in manifest:
            required.append("include/riteui.h")
    for name in required:
        if not (engine / name).is_file() or name not in manifest["files"]:
            raise ValueError(f"Missing required file {name}")
    if quick and ((engine / "bin").is_symlink() or (engine / "bin/riteui-mcp").is_symlink()
                  or sha(engine / "bin/riteui-mcp") != manifest["files"]["bin/riteui-mcp"]):
        raise ValueError("MCP host checksum mismatch")


def selection(root, ai=False):
    lock = json.loads((root / "engine.lock.json").read_text())
    tag, target = release(lock), host()
    if tomllib.loads((root / "app/Cargo.toml").read_text())["package"]["version"] != lock["version"]:
        raise ValueError("Engine lock and Rust SDK versions differ")
    pin = lock["packages"].get(target)
    if not pin:
        raise ValueError(f"{tag} has no verified build for {target}. Available: {', '.join(lock['packages'])}")
    if ai:
        if "ai" not in pin:
            raise ValueError(f"{tag} has no AI-only package. Run ./rite setup for the full engine")
        pin = pin["ai"]
    return lock, tag, target, pin, root / (".engine-ai" if ai else "engine")


def install(root=ROOT, quick=False, repair=False, ai=False):
    lock, tag, target, pin, engine = selection(root, ai)
    with (root / ".engine-install.lock").open("a") as guard:
        fcntl.flock(guard, fcntl.LOCK_EX)
        if engine.is_symlink():
            raise ValueError("Refusing a linked engine directory")
        backup = repair
        if engine.exists() and not repair:
            if sha(engine / "manifest.json") == pin["manifest"]:
                validate(engine, target, lock["version"], pin, quick, ai)
                return tag, target
            # Never replace an unknown or modified directory.
            previous = verify(engine, previous=True)
            backup = not ai and "abi" in previous
        with tempfile.TemporaryDirectory(dir=root) as tmp:
            prefix = "riteui-mcp" if ai else "riteui-engine"
            archive = Path(tmp) / f"{prefix}-{target}.tar.gz"
            fetch(archive, tag, pin["archive"])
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
            validate(candidate, target, lock["version"], pin, ai=ai)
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
                if backup:
                    print(f"rite: previous installation saved at {old}", file=sys.stderr)
                else:
                    shutil.rmtree(old)
    return tag, target


def pack_files(engine, archive, files, metadata):
    with tarfile.open(archive, "x:gz", compresslevel=4, dereference=True) as tar:
        for name in sorted(files):
            tar.add(engine / name, f"engine/{name}", recursive=False)
        tar.add(metadata, "engine/manifest.json", recursive=False)
    return {"archive": sha(archive), "manifest": sha(metadata)}


def package(engine, out, *, include_ai=False):
    """Prepare immutable release assets and pins for review."""
    manifest = verify(engine)
    if "abi" in manifest:
        raise ValueError("Cannot republish a legacy C ABI payload")
    target = manifest["target"]
    out.mkdir(parents=True, exist_ok=True)
    pin = pack_files(engine, out / f"riteui-engine-{target}.tar.gz", manifest["files"], engine / "manifest.json")
    if include_ai:
        with tempfile.TemporaryDirectory() as tmp:
            metadata = Path(tmp) / "manifest.json"
            manifest["files"] = {k: v for k, v in manifest["files"].items()
                                 if k.startswith(("bin/", "licenses/"))}
            metadata.write_text(json.dumps(manifest, sort_keys=True) + "\n")
            pin["ai"] = pack_files(engine, out / f"riteui-mcp-{target}.tar.gz", manifest["files"], metadata)
    return {target: pin}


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
