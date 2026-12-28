"""Test the installed MCP transport and CLI without Cargo or a source checkout."""
import argparse
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def test_host(host):
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        (root / "engine/bin").mkdir(parents=True)
        shutil.copy2(host, root / "engine/bin/riteui-mcp")
        shutil.copy2(ROOT / "rite", root / "rite")
        if sys.platform == "darwin":
            (root / "launchctl").symlink_to(shutil.which("launchctl"))
        env = dict(os.environ, PATH=str(root))
        assert not shutil.which("cargo", path=env["PATH"])

        def run(*args, stdin=""):
            proc = subprocess.run([sys.executable, "rite", *args], cwd=root, env=env, input=stdin,
                                  text=True, capture_output=True, timeout=30)
            assert not proc.returncode and "panicked at" not in proc.stderr, (proc.stderr, proc.stdout[:500])
            return json.loads(proc.stdout)

        def request(method):
            line = json.dumps({"id": 1, "method": method, "jsonrpc": "2.0"}) + "\n"
            return run("mcp", stdin=line)["result"]

        assert request("ping") == {}
        assert all(t["name"] != "reload" for t in request("tools/list")["tools"])
        document = {"createSurface": {"surfaceId": "main", "dataModel": {"label": "Ready"}, "components": [
            {"id": "root", "component": "Column", "children": ["name", "save"]},
            {"id": "name", "component": "Text", "text": {"@path": "/label"}},
            {"id": "save", "component": "Button", "text": "Save",
             "on_click": {"@call": "set", "args": {"path": "/label", "value": "Saved"}}}]}}
        (root / "screen").write_text(json.dumps(document) + "\n")
        steps = [{"expect": {"id": "name", "name": "Ready"}}, {"click": "save"},
                 {"expect": {"id": "name", "name": "Saved"}}]
        (root / "steps").write_text(json.dumps({"steps": steps}))
        args = ["--messages", "screen", "--steps", "steps", "--json"]
        report = run("check", *args, "--compact", "--release")
        assert report["ok"] and report["results"][2]["expectations"] == 2
        assert run("screenshot", *args, "--size", "400x300", "--output", "screen.png")["ok"]
        png = (root / "screen.png").read_bytes()
        assert png.startswith(b"\x89PNG\r\n\x1a\n") and struct.unpack(">II", png[16:24]) == (400, 300)
        print("MCP, mutation, checks and 400x300 capture passed without Cargo")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("host", type=Path, nargs="?", default=ROOT / "engine/bin/riteui-mcp")
    test_host(parser.parse_args().host)
