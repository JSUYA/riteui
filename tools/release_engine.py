"""Prepare reviewed native builds locally. Publish only to the private SDK preview."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

from assemble import ROOT, sha, verify
from engine import LOCK, REPO, package, release, validate


def check_linux(directory, manifest, inventory):
    if inventory is None:
        raise ValueError("Supply the Linux REA inventory with --audit")
    report = json.loads(inventory.read_text())
    items = report["elfs"]
    expected = set()
    for name, digest in manifest["files"].items():
        with (directory / name).open("rb") as file:
            if file.read(4) == b"\x7fELF":
                expected.add(digest)
    machine = 183 if manifest["target"].startswith("aarch64") else 62
    shipped = "bin/libriteui.so.1" in manifest["files"]
    if (report["errors"] or manifest["files"]["bin/riteui-mcp"] not in expected
            or expected != {item["sha256"] for item in items}
            or any(item["legacy_dali"] or item["machine"] != machine or "libriteui.so.1" in item["needed"] and not shipped
                   for item in items)):
        raise ValueError("Missing or incompatible Linux REA evidence")


def prepare(builds, output, audit=None):
    previous = json.loads(LOCK.read_text())
    version = tomllib.loads((ROOT / "app/Cargo.toml").read_text())["package"]["version"]
    compiler = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    lock = {"version": version, "revision": previous["revision"] + 1 if version == previous["version"] else 1,
            "packages": {}}
    for directory in builds:
        manifest = verify(directory)
        target = manifest["target"]
        commit = manifest["commit"]
        if not re.fullmatch("[0-9a-f]{40}", commit) or lock.setdefault("commit", commit) != commit:
            raise ValueError("Build all targets from the same engine commit")
        if manifest["version"] != version or target in lock["packages"]:
            raise ValueError("Duplicate target or incorrect engine version")
        rust = (directory / "rust/rustc.txt").read_text().splitlines()
        if f"host: {target}" not in rust or f"release: {compiler}" not in rust:
            raise ValueError("Wrong engine toolchain")
        if "linux" in target:
            check_linux(directory, manifest, (audit or {}).get(target))
        pins = package(directory, output, include_ai=True)
        validate(directory, target, version, pins[target])
        lock["packages"].update(pins)
    if not lock["packages"] or previous["packages"].keys() - lock["packages"].keys():
        raise ValueError("A release must retain all supported targets")
    with (output / LOCK.name).open("x") as file:
        file.write(json.dumps(lock, indent=2, sort_keys=True) + "\n")
    return lock


def publish(output):
    # Keep writes separate from packaging so the exact archives can be tested before release.
    lock = json.loads((output / LOCK.name).read_text())
    current = json.loads(LOCK.read_text())
    expected = current["revision"] + 1 if current["version"] == lock["version"] else 1
    if (not lock["packages"] or current["packages"].keys() - lock["packages"].keys()
            or lock["version"] != tomllib.loads((ROOT / "app/Cargo.toml").read_text())["package"]["version"]
            or not re.fullmatch("[0-9a-f]{40}", lock["commit"]) or lock["revision"] != expected):
        raise ValueError("Stale or incomplete release")
    tag = release(lock)
    assets = {}
    for target, pin in lock["packages"].items():
        if not re.fullmatch(r"(aarch64|x86_64)-(apple-darwin|unknown-linux-gnu)", target):
            raise ValueError("Invalid package target")
        for kind, expected in [("engine", pin), ("mcp", pin["ai"])]:
            file = output / f"riteui-{kind}-{target}.tar.gz"
            if file.parent != output or file.is_symlink() or sha(file) != expected["archive"]:
                raise ValueError(f"Archive changed after preparation: {file.name}")
            assets[file.name] = file

    def gh(*args):
        return subprocess.check_output(["gh", *args], text=True).strip()

    if gh("repo", "view", REPO, "--json", "isPrivate", "--jq", ".isPrivate") != "true":
        raise ValueError("Rust preview releases require a private SDK repository")
    gh("release", "create", tag, "-R", REPO, "--draft", "--prerelease", "--title", tag,
       "--notes", f"Engine commit {lock['commit']}", *map(str, assets.values()))
    with tempfile.TemporaryDirectory() as tmp:
        gh("release", "download", tag, "-R", REPO, "--dir", tmp)
        if {p.name: sha(p) for p in Path(tmp).iterdir()} != {k: sha(p) for k, p in assets.items()}:
            raise ValueError("Remote assets differ. The release remains a draft")
    gh("release", "edit", tag, "-R", REPO, "--draft=false")
    with tempfile.NamedTemporaryFile(dir=LOCK.parent, delete=False) as tmp:
        tmp.write((json.dumps(lock, sort_keys=True, indent=2) + "\n").encode())
    Path(tmp.name).chmod(0o644)
    Path(tmp.name).replace(LOCK)
    return lock


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("builds", nargs="*", type=Path)
    parser.add_argument("--audit", action="append", type=Path, default=[])
    parser.add_argument("--publish", action="store_true", help="publish tested output and update the SDK lock")
    args = parser.parse_args()
    if args.publish == bool(args.builds) or (args.publish and args.audit):
        parser.error("pass candidate directories to prepare, or --publish to promote tested output")
    audits = {}
    for path in args.audit:
        items = json.loads(path.read_text())["elfs"]
        if not items:
            parser.error("empty REA inventory")
        arch = {183: "aarch64", 62: "x86_64"}[items[0]["machine"]]
        audits[arch + "-unknown-linux-gnu"] = path
    print(release(publish(args.output) if args.publish else prepare(args.builds, args.output, audits)))
