"""Build apps on libriteui.so.1, the one engine for all of them."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[1]


FORMAT = 2
ENGINE = "libriteui.so.1"


def validate(root, platform, target, compiler, *, dev=False):
    info = json.loads((root / "shared.json").read_text())
    if info["format"] != FORMAT:
        raise ValueError(f"Incompatible engine in {root}: this SDK needs export format {FORMAT}, not {info['format']}")
    if info["dev"] != dev:
        expected = "a Linux --dev export for hot reload" if dev else "a production export without --dev"
        raise ValueError(f"Incompatible engine in {root}: use {expected} or an engine checkout")
    if (info["platform"], info["target"], info["compiler"]) != (platform, target, compiler):
        raise ValueError(f"Incompatible engine in {root}: expected {platform} {target}, matching rustc and host")
    files = info["files"]
    paths = {str(p.relative_to(root)) for folder in ("rust", "lib")
             for p in (root / folder).rglob("*") if p.is_file()}
    if (info["engine"] != ENGINE or paths != set(files) or "rust/libriteui.rlib" not in paths
            or {p for p in paths if p.startswith("lib/")} != {"lib/" + ENGINE}):
        raise ValueError("Incomplete or unexpected shared engine files")
    for name in paths:
        with (root / name).open("rb") as f:
            if hashlib.file_digest(f, "sha256").hexdigest() != files[name]:
                raise ValueError(f"Shared engine checksum mismatch: {name}")
    return (root / "lib" / ENGINE,)


def app_features(features, no_default):
    return (["--no-default-features"] if no_default else []) + (["--features", features] if features else [])


def toolchain(root):
    """The framework only fits the compiler that built it, which may no longer be stable."""
    compiler = json.loads((root / "shared.json").read_text())["compiler"]
    if subprocess.check_output(["rustc", "+stable", "-vV"], text=True) == compiler:
        return "stable"
    return re.search(r"^release: (\S+)$", compiler, re.M)[1]


def released(target, cache):
    """Unpack the Tizen engine that engine.lock.json pins from the public SDK release."""
    from engine import LOCK, fetch, release
    lock = json.loads(LOCK.read_text())
    tag, digest = release(lock), lock.get("tizen", {}).get(target)
    if not digest:
        raise ValueError(f"{tag} has no Tizen engine for {target}. Use --engine with a shared SDK export")
    root = cache / "released" / digest
    if not root.is_dir():
        root.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=root.parent) as tmp:
            archive = Path(tmp) / f"riteui-tizen-{target}.tar.gz"
            fetch(archive, tag, digest)
            with tarfile.open(archive) as tar:
                tar.extractall(Path(tmp) / "engine", filter="data")
            (Path(tmp) / "engine").rename(root)
    return root


def engine(override, platform, target, cache, *, configs=(), dev=False, rust=None, api=None, sdk=None):
    override = override or os.getenv("RITEUI_ENGINE_DIR")
    source = Path(override or ROOT.parent / "riteui-engine").resolve()
    if platform == "tizen" and not override and not source.is_dir():
        source = released(target, cache)
    if (source / "shared.json").is_file():
        root = source
    else:
        if source.name == "app":
            source = source.parent
        tool = source / "tools/build_sdk.py"
        if not tool.is_file():
            raise ValueError("Use --engine with a shared SDK export or updated riteui-engine checkout")
        cmd = [sys.executable, tool, "--platform", platform, "--target", target, "--target-dir", cache]
        if dev:
            cmd.append("--dev")
        for name, value in [("toolchain", rust), ("api", api), ("sdk", sdk)]:
            if value:
                cmd += ["--" + name, value]
        cmd.extend("--config=" + value for value in configs)
        root = Path(subprocess.check_output(cmd, text=True).strip())
    channel = toolchain(root) if platform == "tizen" else "stable"
    compiler = subprocess.check_output(["rustc", "+" + channel, "-vV"], text=True)
    libs = validate(root, platform, target, compiler, dev=dev)
    if dev:
        print(f"rite: shared dev SDK {root}", file=sys.stderr)
    else:
        print(f"rite: shared SDK {root}\nrite: platform library {libs[0]}", flush=True)
    return root, libs


def link_flags(mode):
    if mode not in ("shared", "platform"):
        raise ValueError(f"Unknown link mode: {mode}")
    return ["-Clink-arg=-Wl,--enable-new-dtags,-rpath,$ORIGIN/../lib"] if mode == "shared" else []


def check_binary(binary, mode, libs):
    dyn = subprocess.check_output(["readelf", "-d", binary], text=True, env=dict(os.environ, LC_ALL="C"))
    needed = set(re.findall(r"NEEDED.*?\[(.*?)\]", dyn))
    actual = {n for n in needed if n.startswith(("libriteui", "libstd-"))}
    if actual != {lib.name for lib in libs}:
        raise ValueError(f"Unexpected shared runtime dependencies for {binary}: {sorted(actual)}")
    paths = re.findall(r"(?:RUNPATH|RPATH).*?\[(.*?)\]", dyn)
    if paths != (["$ORIGIN/../lib"] if mode == "shared" else []):
        raise ValueError(f"Unexpected runtime search paths for {binary}: {paths}")
    return needed


def bundle_runtime(package, libs):
    folder = package / "lib"
    folder.mkdir()
    for lib in libs:
        shutil.copy2(lib, folder)
    return folder


def linux_target():
    target = subprocess.check_output(["rustc", "+stable", "-vV"], text=True).split("host: ")[1].splitlines()[0]
    if not target.endswith("-linux-gnu"):
        raise ValueError("Linux packages require a native glibc Linux host")
    return target


def build_linux(app, mode, override, target_dir, features, no_default=False):
    app = app.resolve()
    manifest = app / "Cargo.toml"
    name = tomllib.loads(manifest.read_text())["package"]["name"]
    if not re.fullmatch(r"[a-zA-Z0-9_-]+", name):
        raise ValueError("Invalid application name")
    target = linux_target()
    cache = (target_dir or ROOT / "target/linux").resolve()
    env = os.environ.copy()
    flags = app_features(features, no_default)
    root, libs = engine(override, "linux", target, cache / "shared")
    env["RITEUI_SHARED_SDK"] = str(root)
    cmd = ["cargo", "+stable", "rustc", "--release", "--bin", name,
           "--manifest-path", manifest, "--target", target, "--target-dir", cache]
    subprocess.run([*cmd, *flags, "--", *link_flags(mode)], cwd=app, check=True, env=env)
    binary = cache / target / "release" / name
    check_binary(binary, mode, libs)
    dest = cache / "packages" / mode / name
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        package = Path(tmp) / name
        (package / "bin").mkdir(parents=True)
        shutil.copy2(binary, package / "bin")
        if mode == "shared":
            bundle_runtime(package, libs)
        if (app / "assets").is_dir():
            shutil.copytree(app / "assets", package / "bin/assets")
        if dest.exists():
            if not (dest / "bin" / name).is_file() or dest.is_symlink():
                raise ValueError(f"Refusing to replace unrelated directory {dest}")
            dest.rename(Path(tmp) / ".previous")
        package.rename(dest)
    print(f"rite: {dest / 'bin' / name}")
