"""Run the three archives after unpacking them outside the checkout."""
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest

from assemble import ROOT, assemble, verify


class Archives(unittest.TestCase):
    def test_unlisted_files_and_mismatched_catalogs_are_rejected(self):
        import json
        with tempfile.TemporaryDirectory() as tmp:
            eng = Path(tmp)
            manifest = eng / "manifest.json"
            from assemble import sha
            manifest.write_text(json.dumps({"abi":1, "protocol":"2025-06-18",
                "target":"aarch64-apple-darwin", "catalog":sha(ROOT / "app/agent-catalog.json"),
                "files":{"bin/riteui-mcp":"bad"}}))
            (eng / "source.rs").write_text("private")
            with self.assertRaisesRegex(ValueError, "Unexpected file"):
                verify(eng)
            (eng / "source.rs").unlink()
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                verify(eng)
            manifest.write_text(json.dumps({**json.loads(manifest.read_text()), "catalog":"other"}))
            with self.assertRaisesRegex(ValueError, "Incompatible"):
                verify(eng)

    def test_unpacked(self):
        engine = ROOT / "engine"
        with tempfile.TemporaryDirectory() as tmp:
            temp = Path(tmp)
            for kind in ("ai", "session", "rust"):
                with self.subTest(kind=kind):
                    assemble(engine, temp, kind)
                    archive, = temp.glob(f"riteui-{kind}-*.tar.gz")
                    dest = temp / archive.name.removesuffix(".tar.gz")
                    with tarfile.open(archive) as tar:
                        tar.extractall(temp, filter="data")
                    for forbidden in ("src", "runtime", "vendor", ".git", "target"):
                        self.assertFalse((dest / forbidden).exists())
                    self.assertEqual((dest / "engine/rust").exists(), kind == "rust")
                    self.assertEqual((dest / "engine/lib").exists(), kind == "session")
                    self.assertTrue((dest / ".claude/skills/riteui/SKILL.md").is_file())
                    self.assertEqual((dest / "LICENSE").read_bytes(), (ROOT / "LICENSE").read_bytes())
                    self.assertEqual((dest / "engine/licenses/RiteUI.txt").read_bytes(),
                                     (engine / "licenses/RiteUI.txt").read_bytes())
                    env = {**os.environ, "CARGO_NET_OFFLINE": "true"}
                    env.pop("CARGO_TARGET_DIR", None)
                    env.pop("LIBRARY_PATH", None)
                    def run(*args, **opts):
                        return subprocess.check_output(args, cwd=dest, env=env, text=True, timeout=240, **opts)
                    self.assertIn("Button", run("./rite", "api", "guide"))
                    if kind == "ai":
                        self.assertFalse(list(dest.rglob("*.rs")))
                        self.assertNotIn("new", run("./rite", "--help"))
                        msg = '{"createSurface":{"surfaceId":"main","components":[{"id":"root","component":"Text","text":"Hello"}]}}'
                        run("./rite", "screenshot", "--messages", "-", "--output", "hello.png", input=msg)
                        self.assertTrue((dest / "hello.png").is_file())
                    elif kind == "session":
                        env["DYLD_LIBRARY_PATH" if sys.platform == "darwin" else "LD_LIBRARY_PATH"] = str(dest / "engine/lib")
                        run("cargo", "test", "--manifest-path", "session/Cargo.toml", "--locked")
                        run("cargo", "build", "--manifest-path", "session/Cargo.toml", "--locked", "--example", "window")
                        env.pop("DYLD_LIBRARY_PATH" if sys.platform == "darwin" else "LD_LIBRARY_PATH")
                        steps = '{"steps":[{"click":"save"},{"expect":{"id":"status","name":"Saved"}}]}'
                        run("./rite", "screenshot", "--app", "session/target/debug/examples/window",
                            "--steps", "-", "--output", "after.png", input=steps)
                        self.assertTrue((dest / "after.png").read_bytes().startswith(b"\x89PNG"))
                    else:
                        run("./rite", "new", "demo")
                        dest = dest / "demo"
                        run("./rite", "check", "--steps", "steps.json", "--json")


if __name__ == "__main__":
    unittest.main()
