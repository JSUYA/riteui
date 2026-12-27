"""Exercise the offline installer at the same trust boundary as a network download."""
import io
import json
import os
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from engine import ROOT, host, install, package, sha


class Engine(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = root = Path(temp.name)
        (root / "app").mkdir()
        (root / "app/Cargo.toml").write_text('[package]\nversion="0.1.0"')
        src = root / "build"
        files = {}
        for name in ["bin/riteui-mcp", "rust/libriteui.rlib", "rust/rustc.txt", "include/riteui.h"]:
            file = src / name
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(name)
            files[name] = sha(file)
        (src / "manifest.json").write_text(json.dumps({
            "target": host(), "version": "0.1.0", "abi": 1, "protocol": "2025-06-18",
            "catalog": sha(ROOT / "app/agent-catalog.json"), "files": files}))
        self.lock = {"version": "0.1.0", "revision": 1, "packages": package(src, root)}
        self.pin = self.lock["packages"][host()]
        self.save()
        self.archive, = root.glob("*.tar.gz")
        ctx = patch.dict(os.environ, RITEUI_ENGINE_ARCHIVE=str(self.archive))
        ctx.start()
        self.addCleanup(ctx.stop)

    def save(self):
        (self.root / "engine.lock.json").write_text(json.dumps(self.lock))

    def test_first_install_and_reuse(self):
        self.assertEqual(install(self.root), ("engine-v0.1.0-r1", host()))
        self.archive.unlink()
        install(self.root)
        (self.root / "engine/bin/riteui-mcp").write_text("changed")
        with self.assertRaisesRegex(ValueError, "checksum"):
            install(self.root, quick=True)
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            install(self.root)

    def test_bad_pin_does_not_replace_previous_version(self):
        install(self.root)
        self.pin.update(archive="a" * 64, manifest="b" * 64)
        self.save()
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            install(self.root)
        self.assertEqual((self.root / "engine/bin/riteui-mcp").read_text(), "bin/riteui-mcp")

    def test_archive_paths_are_confined(self):
        with tarfile.open(self.archive, "w:gz") as tar:
            tar.addfile(tarfile.TarInfo("engine/../../outside"), io.BytesIO())
        self.pin["archive"] = sha(self.archive)
        self.save()
        with self.assertRaisesRegex(ValueError, "Unsafe"):
            install(self.root)
        self.assertFalse((self.root / "outside").exists())

    def test_unknown_target_or_mismatched_sdk(self):
        self.lock.update(packages={})
        self.save()
        with self.assertRaisesRegex(ValueError, "no verified build"):
            install(self.root)
        self.lock.update(version="9.0.0")
        self.save()
        with self.assertRaisesRegex(ValueError, "versions differ"):
            install(self.root)


if __name__ == "__main__":
    unittest.main()
