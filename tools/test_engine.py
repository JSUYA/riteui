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
        ctx = patch.dict(os.environ, RITEUI_ENGINE_ARCHIVE=str(self.archive), XDG_CACHE_HOME=str(root / "cache"))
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

    def test_upgrade_after_catalog_change_and_rollback(self):
        install(self.root)
        catalog = self.root / "app/agent-catalog.json"
        catalog.write_text('{"components":["NewWidget"]}')
        path = self.root / "build/manifest.json"
        changed = {**json.loads(path.read_text()), "catalog": sha(catalog)}
        path.write_text(json.dumps(changed))
        first = self.lock
        with patch("assemble.ROOT", self.root):
            self.lock = dict(first, revision=2, packages=package(path.parent, self.root / "next"))
            self.save()
            with patch.dict(os.environ, RITEUI_ENGINE_ARCHIVE=str(next((self.root / "next").glob("*.gz")))):
                self.assertEqual(install(self.root)[0], "engine-v0.1.0-r2")
                self.assertEqual(json.loads((self.root / "engine/manifest.json").read_text()), changed)
        self.lock = first
        self.save()
        self.assertEqual(install(self.root)[0], "engine-v0.1.0-r1")

    def test_repair_preserves_unknown_files_and_never_follows_links(self):
        install(self.root)
        engine = self.root / "engine"
        (engine / "notes").write_text("mine")
        (engine / "manifest.json").unlink()
        with self.assertRaises((ValueError, OSError)):
            install(self.root)
        original = self.archive.read_bytes()
        self.archive.write_bytes(b"broken")
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            install(self.root, repair=True)
        self.assertEqual((engine / "notes").read_text(), "mine")
        self.archive.write_bytes(original)
        install(self.root, repair=True)
        self.assertEqual(next(self.root.glob(".engine-backup-*/notes")).read_text(), "mine")
        self.assertFalse((engine / "notes").exists())
        engine.rename(self.root / "other")
        engine.symlink_to("other")
        with self.assertRaisesRegex(ValueError, "linked"):
            install(self.root, repair=True)

    def test_interrupted_swap_restores_previous_directory(self):
        install(self.root)
        original = Path.rename
        def interrupt(path, dest):
            if dest == self.root / "engine" and path.name == "engine":
                raise KeyboardInterrupt()
            return original(path, dest)
        with patch.object(Path, "rename", interrupt), self.assertRaises(KeyboardInterrupt):
            install(self.root, repair=True)
        self.assertEqual(sha(self.root / "engine/manifest.json"), self.pin["manifest"])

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
