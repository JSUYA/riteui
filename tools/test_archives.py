"""Run the SDK archives after unpacking them outside the checkout."""
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import unittest

from assemble import ROOT, assemble, verify


class Archives(unittest.TestCase):
    def test_unlisted_files_and_mismatched_catalogs_are_rejected(self):
        import json
        with tempfile.TemporaryDirectory() as tmp:
            eng = Path(tmp)
            with self.assertRaisesRegex(ValueError, "Unknown SDK bundle"):
                assemble(eng, eng, "session")
            manifest = eng / "manifest.json"
            from assemble import sha
            manifest.write_text(json.dumps({"protocol":"2025-06-18",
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
            for kind in ("ai", "rust"):
                with self.subTest(kind=kind):
                    assemble(engine, temp, kind)
                    archive, = temp.glob(f"riteui-{kind}-*.tar.gz")
                    dest = temp / archive.name.removesuffix(".tar.gz")
                    with tarfile.open(archive) as tar:
                        tar.extractall(temp, filter="data")
                    for forbidden in ("src", "runtime", "vendor", ".git", "target",
                                      "session", "engine/lib", "engine/include"):
                        self.assertFalse((dest / forbidden).exists())
                    self.assertEqual((dest / "engine/rust").exists(), kind == "rust")
                    for topic in ("guide", "schema", "App"):
                        args = ["api", topic]
                        self.assertEqual(subprocess.check_output([dest / "rite", *args]),
                                         subprocess.check_output([ROOT / "rite", *args]))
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
                    else:
                        run("./rite", "new", "demo", "-d", "tizen")
                        self.assertIn('api-version="11.0"', (dest / "demo/tizen/tizen-manifest.xml").read_text())
                        dest = dest / "demo"
                        run("./rite", "check", "--steps", "steps.json", "--json")


if __name__ == "__main__":
    unittest.main()
