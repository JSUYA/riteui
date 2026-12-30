"""Check Linux sample processes or measure a directory of Tizen TPKs against one export."""
import argparse
from contextlib import ExitStack
import hashlib
import json
import os
import select
from pathlib import Path
import shutil
import subprocess
from tempfile import NamedTemporaryFile
from zipfile import ZipFile

from shared import ROOT, check_binary, toolchain, validate


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").digest()


def measure_tpks(packages, mode, libs):
    """Count unpacked payloads once per install, and compressed downloads separately."""
    expected = {f"lib/{lib.name}": lib for lib in libs} if mode == "shared" else {}
    apps = {}
    for path in sorted(packages.glob("*.tpk")):
        with ZipFile(path) as archive:
            files = [entry.filename for entry in archive.infolist() if not entry.is_dir()]
            bundled = {name for name in files if name.startswith("lib/")}
            if (len(files) != len(set(files)) or bundled != expected.keys()
                    or any(name.startswith("rust/") or name.endswith((".rlib", ".rmeta")) for name in files)):
                raise ValueError(f"Unexpected runtime payload in {path}")
            for name, lib in expected.items():
                with archive.open(name) as stream:
                    if hashlib.file_digest(stream, "sha256").digest() != digest(lib):
                        raise ValueError(f"Wrong bundled runtime in {path}: {name}")
            binaries = [name for name in files if name.startswith("bin/")]
            if len(binaries) != 1 or binaries[0] in apps:
                raise ValueError(f"Expected one distinct sample executable per TPK: {path}")
            name = binaries[0]
            with archive.open(name) as stream, NamedTemporaryFile() as binary:
                shutil.copyfileobj(stream, binary)
                binary.flush()
                check_binary(binary.name, mode, libs)
            apps[name] = dict(executable=archive.getinfo(name).file_size, tpk=path.stat().st_size,
                              unpacked=sum(entry.file_size for entry in archive.infolist()))
    if not apps:
        raise ValueError(f"No TPKs in {packages}")
    runtime = {lib.name: lib.stat().st_size for lib in libs}
    copies = len(apps) if mode == "shared" else 1
    pair = sum(runtime.values())
    return dict(unit="bytes", mode=mode, apps=apps, runtime=runtime, runtime_copies=copies,
                executables_and_runtime=sum(app["executable"] for app in apps.values()) + copies * pair,
                unpacked_with_platform=sum(app["unpacked"] for app in apps.values()) + (0 if expected else pair))


def exercise(proc, app):
    def request(number, method, **fields):
        message = dict(jsonrpc="2.0", id=number, method=method, **fields)
        proc.stdin.write((json.dumps(message) + "\n").encode())
        proc.stdin.flush()
        if not select.select([proc.stdout], [], [], 20)[0]:
            raise ValueError(f"Timed out waiting for {app} to answer {method}")
        response = json.loads(proc.stdout.readline() or b"{}")
        if response.get("id") != number or "result" not in response:
            raise ValueError(f"Invalid response to {method} from {app}")
        return response["result"]

    if request(1, "ping") != {}:
        raise ValueError(f"Failed to ping {app}")
    steps = json.loads((ROOT / "samples" / app / "steps.json").read_text())["steps"]
    result = request(2, "tools/call", params=dict(name="act", arguments=dict(steps=steps)))
    data = result.get("structuredContent", {})
    if result.get("isError") or data.get("completed") != len(steps):
        raise ValueError(f"{app} failed at step {data.get('failedStep')} of {len(steps)}")


def verify(packages, export):
    compiler = subprocess.check_output(["rustc", "+stable", "-vV"], text=True)
    target = compiler.split("host: ")[1].splitlines()[0]
    libs = validate(export, "linux", target, compiler)
    for mode in ("shared", "platform"):
        inodes = {lib.name: set() for lib in libs}
        with ExitStack() as stack:
            for app in ("ui_gallery", "iot-home", "open-cinema"):
                root = packages / mode / app
                binary = root / "bin" / app
                check_binary(binary, mode, libs)
                folder = root / "lib" if mode == "shared" else export / "lib"
                env = os.environ.copy()
                env.pop("LD_LIBRARY_PATH", None)
                if mode == "platform":
                    if (root / "lib").exists():
                        raise ValueError(f"Unexpected bundled runtime: {root}")
                    env["LD_LIBRARY_PATH"] = str(folder)
                elif any(digest(folder / lib.name) != digest(lib) for lib in libs):
                    raise ValueError(f"Wrong bundled runtime: {root}")
                proc = stack.enter_context(subprocess.Popen(
                    [binary, "--headless"], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE))
                stack.callback(proc.kill)
                exercise(proc, app)
                maps = Path(f"/proc/{proc.pid}/maps").read_text().splitlines()
                rows = [line.split(maxsplit=5) for line in maps if "r-xp" in line]
                for name, keys in inodes.items():
                    matches = {tuple(row[3:5]) for row in rows if row[-1] == str(folder / name)}
                    if len(matches) != 1:
                        raise ValueError(f"Missing or ambiguous mapping of {name} for {binary}")
                    keys.update(matches)
            if any(len(keys) != (1 if mode == "platform" else 3) for keys in inodes.values()):
                raise ValueError(f"Wrong runtime mapping count: {inodes}")
            print(mode, inodes)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("packages", type=Path)
    parser.add_argument("export", type=Path)
    parser.add_argument("--tizen", choices=("shared", "platform"), help="inspect a directory of sample TPKs")
    args = parser.parse_args()
    if args.tizen:
        target = json.loads((args.export / "shared.json").read_text())["target"]
        compiler = subprocess.check_output(["rustc", "+" + toolchain(args.export), "-vV"], text=True)
        libs = validate(args.export, "tizen", target, compiler)
        print(json.dumps(measure_tpks(args.packages, args.tizen, libs), indent=2))
    else:
        verify(args.packages.resolve(), args.export.resolve())
