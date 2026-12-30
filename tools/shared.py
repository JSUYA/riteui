"""Bind apps to a specific shared Rust engine. Keep host metadata out of packages."""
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


def validate(root, platform, target, compiler, *, dev=False):
    info = json.loads((root / "shared.json").read_text())
    if info["format"] != ("dev-v1" if dev else 1):
        expected = "a Linux --dev export for hot reload" if dev else "a production export without --dev"
        raise ValueError(f"Incompatible engine in {root}: use {expected} or an engine checkout")
    if (info["platform"], info["target"], info["compiler"]) != (platform, target, compiler):
        raise ValueError(f"Incompatible engine in {root}: expected {platform} {target}, matching rustc and host")
    names = info["engine"], info["std"]
    if not (re.fullmatch(r"libriteui-[0-9a-f]{32}\.so", names[0])
            and re.fullmatch(r"libstd-[0-9a-f]+\.so", names[1])):
        raise ValueError("Invalid shared engine library names")
    files = info["files"]
    paths = {str(p.relative_to(root)) for folder in ("rust", "lib")
             for p in (root / folder).rglob("*") if p.is_file()}
    if (paths != set(files) or "rust/libriteui.so" not in paths
            or {p for p in paths if p.startswith("lib/")} != {"lib/" + name for name in names}):
        raise ValueError("Incomplete or unexpected shared engine files")
    for name in paths:
        with (root / name).open("rb") as f:
            if hashlib.file_digest(f, "sha256").hexdigest() != files[name]:
                raise ValueError(f"Shared engine checksum mismatch: {name}")
    return tuple(root / "lib" / name for name in names)


def app_features(features, no_default):
    return (["--no-default-features"] if no_default else []) + (["--features", features] if features else [])


def selected_features(manifest, target, flags):
    """Keep the full engine for existing apps. Match Cargo's production target for sets."""
    dep = tomllib.loads(manifest.read_text()).get("dependencies", {}).get("riteui")
    if not isinstance(dep, dict) or (dep.get("default-features", True) and not dep.get("workspace")):
        return None

    def cargo(*args):
        return subprocess.check_output(["cargo", "+stable", *args, "--manifest-path", manifest, *flags],
                                       cwd=manifest.parent, text=True)

    # Metadata identifies widget libraries but unifies features across the whole workspace.
    graph = json.loads(cargo("metadata", "--format-version=1", "--filter-platform", target))
    sets = set()
    for pkg in graph["packages"]:
        if (pkg["metadata"] or {}).get("riteui", {}).get("widgetset"):
            label = f"{pkg['name']} v{pkg['version']}"
            if pkg["source"] is None:
                label += f" ({Path(pkg['manifest_path']).parent})"
            sets.add(label)
    if not sets:
        return None

    # cargo tree resolves the selected package with the target's normal edges. Keep the
    # source in each package label so distinct SDK copies cannot masquerade as one.
    tree = cargo("tree", "--target", target, "--edges", "normal", "--prefix", "none",
                 "--color", "never", "--format", "{p}\t{f}")
    packages = dict(line.removesuffix(" (*)").rsplit("\t", 1) for line in tree.splitlines())
    if sets.isdisjoint(packages):
        return None
    sdk = [features for name, features in packages.items() if name.startswith("riteui v")]
    if len(sdk) != 1:
        raise ValueError("Widget sets and the app must use the same RiteUI dependency")
    features = set(sdk[0].split(","))
    if "full" in features:
        return None
    return (features - {"", "window", "gles", "default"}) | {"accessibility"}


def toolchain(root):
    """A prebuilt engine only links with the compiler that built it, which may no longer be stable."""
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


def engine(override, platform, target, cache, *, configs=(), links=(), objcopy="objcopy", dev=False,
           selected=None, rust=None):
    override = override or os.getenv("RITEUI_ENGINE_DIR")
    source = Path(override or ROOT.parent / "riteui-engine").resolve()
    if platform == "tizen" and not override and not source.is_dir():
        source = released(target, cache)
    if (source / "shared.json").is_file():
        root = source
    else:
        if source.name == "app":
            source = source.parent
        tool = source / "tools/build_shared.py"
        if not tool.is_file():
            raise ValueError("Use --engine with a shared SDK export or updated riteui-engine checkout")
        cmd = [sys.executable, tool, "--platform", platform, "--target", target,
               "--target-dir", cache, "--objcopy", objcopy]
        if dev:
            cmd.append("--dev")
        if rust:
            cmd += ["--toolchain", rust]
        if selected is not None:
            cmd.append("--features=" + ",".join(sorted(selected)))
        cmd.extend("--config=" + value for value in configs)
        cmd.extend("--link=" + value for value in links)
        root = Path(subprocess.check_output(cmd, text=True).strip())
    channel = toolchain(root) if platform == "tizen" else "stable"
    compiler = subprocess.check_output(["rustc", "+" + channel, "-vV"], text=True)
    libs = validate(root, platform, target, compiler, dev=dev)
    available = json.loads((root / "shared.json").read_text()).get("features")
    if available is not None and (selected is None or not selected.issubset(available)):
        raise ValueError("Shared engine lacks required features. Use the engine checkout or a matching export.")
    if dev:
        print(f"rite: shared dev SDK {root}", file=sys.stderr)
    else:
        print(f"rite: shared SDK {root}\nrite: platform libraries {root / 'lib'}", flush=True)
    return root, libs


def link_flags(mode):
    if mode == "static":
        return []
    if mode not in ("shared", "platform"):
        raise ValueError(f"Unknown link mode: {mode}")
    flags = ["-Cprefer-dynamic"]
    if mode == "shared":
        flags.append("-Clink-arg=-Wl,--enable-new-dtags,-rpath,$ORIGIN/../lib")
    return flags


def check_binary(binary, mode, libs):
    dyn = subprocess.check_output(["readelf", "-d", binary], text=True, env=dict(os.environ, LC_ALL="C"))
    needed = set(re.findall(r"NEEDED.*?\[(.*?)\]", dyn))
    actual = {n for n in needed if n.startswith(("libriteui", "libstd-"))}
    if actual != {lib.name for lib in libs}:
        raise ValueError(f"Unexpected shared runtime dependencies for {binary}: {sorted(actual)}")
    paths = re.findall(r"(?:RUNPATH|RPATH).*?\[(.*?)\]", dyn)
    if mode != "static" and paths != (["$ORIGIN/../lib"] if mode == "shared" else []):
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
    env.pop("RITEUI_SHARED_SDK", None)
    libs = ()
    flags = app_features(features, no_default)
    if mode == "static":
        if override:
            raise ValueError("Static Linux builds use the pinned desktop SDK. Omit --engine.")
        toolchain = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    else:
        selected = selected_features(manifest, target, flags) if mode == "shared" else None
        root, libs = engine(override, "linux", target, cache / "shared", selected=selected)
        env["RITEUI_SHARED_SDK"] = str(root)
        toolchain = "stable"
    cmd = ["cargo", "+" + toolchain, "rustc", "--release", "--bin", name,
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
