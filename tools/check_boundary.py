"""Keep engine source, private dependencies and build products out of SDK history."""
from pathlib import Path
import re
import subprocess
import tomllib

root = Path(__file__).resolve().parents[1]
allowed = {".agents", ".claude", ".github", ".gitignore", "LICENSE", "Cargo.toml", "Cargo.lock",
           "README.md", "README.ko.md", "app", "brand", "rite", "rust-toolchain.toml",
           "tools", "samples", "widgetset", "engine.lock.json", "docs"}
private = {"riteui-core", "riteui-runtime", "riteui-macros"}


def check_path(name, *, history=False):
    path = Path(name)
    known = path.parts[0] in allowed or (history and path.parts[0] == "session")
    if (not known or path.suffix in {".rlib", ".rmeta", ".so", ".dylib", ".a"}
            or name.startswith("app/macros/") or (name.startswith("app/src/") and name != "app/src/lib.rs")):
        raise SystemExit(f"Unreviewed SDK path: {name}")


def check_tables(table, path):
    for name, spec in table.items():
        if name in private or name == "native-compat":
            raise SystemExit(f"Private dependency or feature: {name} in {path}")
        if not isinstance(spec, dict):
            continue
        if isinstance(spec.get("package"), str) and spec["package"] in private:
            raise SystemExit(f"Private package alias: {name}")
        if "path" in spec and isinstance(spec["path"], str):
            if not (path.parent / spec["path"]).resolve(strict=True).is_relative_to(root):
                raise SystemExit(f"External dependency: {name}")
        check_tables(spec, path)


if subprocess.run(["git", "rev-parse", "--verify", "--quiet", "HEAD"], cwd=root,
                  stdout=subprocess.DEVNULL).returncode == 0:
    names = subprocess.check_output(["git", "log", "--format=", "--name-only", "-z", "HEAD"], cwd=root)
    for name in set(names.decode().split("\0")) - {""}:
        check_path(name, history=True)

tracked = subprocess.check_output(["git", "ls-files", "-z"], cwd=root).decode().split("\0")
for name in filter(None, tracked):
    check_path(name)
    path = root / name
    if path.is_symlink() and not path.resolve(strict=True).is_relative_to(root):
        raise SystemExit(f"External link: {name}")
    if path.suffix == ".rs" and re.search(r"\b(?:riteui_core|riteui_runtime|native\s*::)", path.read_text()):
        raise SystemExit(f"Direct engine access: {name}")
    if path.name == "Cargo.toml":
        manifest = tomllib.loads(path.read_text())
        if "package" in manifest and manifest["package"].get("publish") is not False:
            raise SystemExit(f"Unexpected publish permission in {name}")
        check_tables(manifest, path)
    if path.name == "Cargo.lock" and any(pkg["name"] in private for pkg in tomllib.loads(path.read_text())["package"]):
        raise SystemExit(f"Private crate in {name}")
print("SDK paths, dependencies, sample imports and history checked")
