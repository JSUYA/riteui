"""Build the Tizen engines for the pinned release without local paths and record their checksums."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import tomllib

from assemble import ROOT, sha
from engine import LOCK, release
import shared
from tizen import ARCH_MAP, cross, find_tizen_sdk

ARCHES = ("arm", "arm64", "x86_64")


def build(arch, checkout, sdk, cache, out):
    target, triple = ARCH_MAP[arch][:2]
    cache = cache / arch
    channel = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    rootstrap, gcc, link, configs = cross(sdk, "11.0", arch, cache)
    # Cargo hides target flags from host macros and build scripts, so remap paths for every rustc call.
    names = {checkout: "/engine", cache: "/target", Path.home(): "/home/builder"}
    wrapper = cache / "rustc-remap"
    # rustc applies the last matching prefix, so the home directory goes first.
    remap = " ".join(f"'--remap-path-prefix={path}={name}'" for path, name in reversed(names.items()))
    # Cargo gives an app's own copy of a dependency the same crate ID. Extra metadata keeps both linkable.
    wrapper.write_text(f'#!/bin/sh\nexec "$@" -Cmetadata=riteui-tizen {remap}\n')
    wrapper.chmod(0o755)
    os.environ["RUSTC_WRAPPER"] = str(wrapper)
    os.environ["CFLAGS_" + target.replace("-", "_")] = " ".join(
        [f"--sysroot={rootstrap}", *(f"-ffile-prefix-map={path}={name}" for path, name in reversed(names.items()))])
    root, _ = shared.engine(checkout, "tizen", target, cache / "shared", configs=configs, links=link,
                            objcopy=gcc.with_name(f"{triple}-objcopy"), rust=channel)
    files = sorted(p for p in root.rglob("*") if p.is_file())
    for path in files:
        if os.fsencode(Path.home()) in path.read_bytes():
            raise ValueError(f"Local path still present in {path}")
    archive = out / f"riteui-tizen-{target}.tar.gz"
    with tarfile.open(archive, "x:gz", compresslevel=6) as tar:
        for path in files:
            info = tar.gettarinfo(path, str(path.relative_to(root)))
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            with path.open("rb") as source:
                tar.addfile(info, source)
    return target, sha(archive)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine", type=Path, help="clean riteui-engine checkout")
    parser.add_argument("out", type=Path, help="new directory for the release archives")
    parser.add_argument("--arch", action="append", choices=ARCHES, help="default: all")
    parser.add_argument("--sdk", help="Tizen SDK root")
    parser.add_argument("--target-dir", type=Path, default=ROOT / "target/tizen-release")
    args = parser.parse_args()
    checkout = args.engine.resolve()
    if subprocess.check_output(["git", "status", "--porcelain"], cwd=checkout):
        parser.error("Commit the engine changes first")
    args.out.mkdir(parents=True)
    pins = {}
    for arch in args.arch or ARCHES:
        (args.target_dir / arch).mkdir(parents=True, exist_ok=True)
        target, digest = build(arch, checkout, find_tizen_sdk(args.sdk), args.target_dir.resolve(), args.out)
        pins[target] = digest
    lock = json.loads(LOCK.read_text())
    lock["tizen"] = lock.get("tizen", {}) | pins
    LOCK.write_text(json.dumps(lock, indent=2, sort_keys=True) + "\n")
    print(f"Upload {args.out}/*.tar.gz to {release(lock)}, then commit engine.lock.json")
