"""Verify the three Linux --features agent sample packages against one export."""
import argparse
from contextlib import ExitStack
import hashlib
import json
import os
import select
from pathlib import Path
import subprocess

from shared import check_binary, validate


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").digest()


def verify(packages, export):
    compiler = subprocess.check_output(["rustc", "+stable", "-vV"], text=True)
    target = compiler.split("host: ")[1].splitlines()[0]
    libs = validate(export, "linux", target, compiler)
    for mode in ("shared", "platform"):
        inodes = set()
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
                proc.stdin.write(b'{"jsonrpc":"2.0","id":1,"method":"ping"}\n')
                proc.stdin.flush()
                if not select.select([proc.stdout], [], [], 8)[0] or json.loads(proc.stdout.readline()).get("result") != {}:
                    raise ValueError(f"Failed to start {binary}")
                maps = Path(f"/proc/{proc.pid}/maps").read_text().splitlines()
                rows = [line.split(maxsplit=5) for line in maps if "r-xp" in line]
                if not all(any(row[-1] == str(folder / lib.name) for row in rows) for lib in libs):
                    raise ValueError(f"Missing runtime mappings for {binary}")
                row, = [row for row in rows if row[-1] == str(folder / libs[0].name)]
                inodes.add(tuple(row[3:5]))
            if len(inodes) != (1 if mode == "platform" else 3):
                raise ValueError(f"Wrong engine mapping count: {inodes}")
            print(mode, sorted(inodes))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("packages", type=Path)
    parser.add_argument("export", type=Path)
    args = parser.parse_args()
    verify(args.packages.resolve(), args.export.resolve())
